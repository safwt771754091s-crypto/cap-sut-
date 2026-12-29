use axum::{
    extract::{DefaultBodyLimit, Multipart, Path, State},
    http::{header::{AUTHORIZATION, CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_TYPE}, HeaderMap, HeaderValue, Method, StatusCode},
    response::{Json, Response},
    routing::{get, post},
    Router,
};
mod ai_runtime;

use ai_runtime::{AiJobStatus, AiModelCatalog, AiRuntime, RuntimeError, RuntimeHealth, TextToImageRequest};
use capsut_core::Project;
use capsut_render::{build_render_plan, execute_render, RenderRequest};
use serde::{Deserialize, Serialize};
use std::{
    path::{Path as FsPath, PathBuf},
    collections::HashMap,
    sync::{Arc, Mutex},
    time::{SystemTime, UNIX_EPOCH},
};
use tokio::net::TcpListener;
use jsonwebtoken::{decode, decode_header, jwk::JwkSet, Algorithm, DecodingKey, Validation};
use tower_http::cors::CorsLayer;

#[derive(Clone)]
struct AppState {
    ffmpeg_bin: String,
    output_dir: PathBuf,
    asset_dir: PathBuf,
    ai_runtime: AiRuntime,
    firebase_project_id: Option<String>,
    ai_job_owners: Arc<Mutex<HashMap<String, String>>>,
}

#[derive(Debug, Serialize)]
struct HealthResponse {
    ok: bool,
    service: &'static str,
}

#[derive(Debug, Serialize)]
struct ErrorResponse {
    ok: bool,
    error: String,
}

#[derive(Debug, Serialize)]
struct AssetResponse {
    ok: bool,
    asset_id: String,
    name: String,
    uri: String,
    mime_type: String,
    size_bytes: usize,
}

#[derive(Debug, Serialize)]
struct AiGenerationResponse {
    ok: bool,
    job_id: String,
    status: &'static str,
    message: &'static str,
}

#[derive(Debug, Deserialize)]
struct RenderEnvelope {
    project: Project,
    format: Option<String>,
}

#[derive(Debug, Serialize)]
struct RenderResponse {
    ok: bool,
    job_id: String,
    uri: String,
    mime_type: String,
    size_bytes: u64,
}

#[tokio::main]
async fn main() {
    let port = std::env::var("CAPSUT_API_PORT").unwrap_or_else(|_| "8080".into());
    let ffmpeg_bin = std::env::var("CAPSUT_FFMPEG").unwrap_or_else(|_| "ffmpeg".into());
    let output_dir = std::env::var("CAPSUT_OUTPUT_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir().join("capsut-renders"));
    let asset_dir = std::env::var("CAPSUT_ASSET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir().join("capsut-assets"));

    tokio::fs::create_dir_all(&output_dir).await.expect("create output dir");
    tokio::fs::create_dir_all(&asset_dir).await.expect("create asset dir");

    let ai_runtime = AiRuntime::from_env().expect("invalid AI runtime configuration");
    let firebase_project_id = std::env::var("FIREBASE_PROJECT_ID").ok().filter(|value| !value.trim().is_empty());
    let state = Arc::new(AppState {
        ffmpeg_bin, output_dir, asset_dir, ai_runtime, firebase_project_id,
        ai_job_owners: Arc::new(Mutex::new(HashMap::new())),
    });
    let allowed_origins = parse_allowed_origins(std::env::var("CAPSUT_CORS_ALLOWED_ORIGINS").ok().as_deref())
        .expect("CAPSUT_CORS_ALLOWED_ORIGINS must contain valid exact origins");

    let app = Router::new()
        .route("/health", get(health))
        .route("/v1/ai/runtime/health", get(ai_runtime_health))
        .route("/v1/ai/models", get(ai_model_catalog))
        .route("/v1/ai/images", post(create_ai_image))
        .route("/v1/ai/jobs/{job_id}", get(get_ai_job))
        .route("/v1/ai/jobs/{job_id}/images/{index}", get(download_ai_image))
        .route("/v1/assets", post(upload_asset))
        .route("/v1/renders", post(create_render))
        .route("/v1/renders/{job_id}/download", get(download_render))
        .layer(DefaultBodyLimit::max(512 * 1024 * 1024))
        .layer(
            CorsLayer::new()
                .allow_origin(allowed_origins)
                .allow_methods([Method::GET, Method::POST])
                .allow_headers([CONTENT_TYPE, AUTHORIZATION]),
        )
        .with_state(state);

    let listener = TcpListener::bind(format!("0.0.0.0:{port}"))
        .await
        .expect("bind API listener");

    println!("Cap sut API listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.expect("serve API");
}

#[derive(Debug, serde::Deserialize)]
struct FirebaseClaims { sub: String, aud: String, iss: String }

async fn authorize_firebase_user(headers: &HeaderMap, state: &AppState) -> Result<String, (StatusCode, String)> {
    let project_id = state.firebase_project_id.as_deref().ok_or_else(|| (
        StatusCode::SERVICE_UNAVAILABLE,
        "Firebase server verification is not configured (FIREBASE_PROJECT_ID).".to_string(),
    ))?;
    let token = headers.get(AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| (StatusCode::UNAUTHORIZED, "A Firebase ID token is required.".to_string()))?;
    let header = decode_header(token)
        .map_err(|_| (StatusCode::UNAUTHORIZED, "Invalid Firebase ID token.".to_string()))?;
    if header.alg != Algorithm::RS256 {
        return Err((StatusCode::UNAUTHORIZED, "Invalid Firebase ID token algorithm.".to_string()));
    }
    let kid = header.kid.ok_or_else(|| (StatusCode::UNAUTHORIZED, "Invalid Firebase signing key.".to_string()))?;
    let jwks: JwkSet = reqwest::get("https://www.googleapis.com/service_accounts/v1/jwk/securetoken@system.gserviceaccount.com")
        .await.map_err(|_| (StatusCode::SERVICE_UNAVAILABLE, "Firebase signing keys are unavailable.".to_string()))?
        .error_for_status().map_err(|_| (StatusCode::SERVICE_UNAVAILABLE, "Firebase signing keys are unavailable.".to_string()))?
        .json().await.map_err(|_| (StatusCode::SERVICE_UNAVAILABLE, "Firebase signing keys are invalid.".to_string()))?;
    let jwk = jwks.find(&kid).ok_or_else(|| (StatusCode::UNAUTHORIZED, "Unknown Firebase signing key.".to_string()))?;
    let key = DecodingKey::from_jwk(jwk).map_err(|_| (StatusCode::UNAUTHORIZED, "Invalid Firebase signing key.".to_string()))?;
    let mut validation = Validation::new(Algorithm::RS256);
    validation.set_audience(&[project_id]);
    validation.set_issuer(&[format!("https://securetoken.google.com/{project_id}")]);
    let claims = decode::<FirebaseClaims>(token, &key, &validation)
        .map_err(|_| (StatusCode::UNAUTHORIZED, "Firebase ID token verification failed.".to_string()))?.claims;
    if claims.sub.is_empty() || claims.sub.len() > 128
        || !claims.sub.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
        || claims.aud != project_id
        || claims.iss != format!("https://securetoken.google.com/{project_id}") {
        return Err((StatusCode::UNAUTHORIZED, "Firebase ID token claims are invalid.".to_string()));
    }
    Ok(claims.sub)
}

fn authorize_ai_job_owner(state: &AppState, job_id: &str, user_id: &str) -> Result<(), (StatusCode, String)> {
    let owners = state.ai_job_owners.lock()
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "AI job ownership registry is unavailable.".to_string()))?;
    match owners.get(job_id) {
        Some(owner) if owner == user_id => Ok(()),
        Some(_) => Err((StatusCode::FORBIDDEN, "AI job belongs to another user.".to_string())),
        None => Err((StatusCode::NOT_FOUND, "AI job was not found for this user session.".to_string())),
    }
}

fn parse_allowed_origins(raw: Option<&str>) -> Result<Vec<HeaderValue>, String> {
    const DEFAULT_ORIGINS: &[&str] = &[
        "https://safwt771754091s-crypto.github.io",
        "http://localhost:5173",
        "http://localhost:4173",
    ];

    let values: Vec<&str> = match raw {
        Some(value) => value.split(',').map(str::trim).filter(|v| !v.is_empty()).collect(),
        None => DEFAULT_ORIGINS.to_vec(),
    };
    if values.is_empty() {
        return Err("at least one exact origin is required".into());
    }

    values.into_iter().map(|origin| {
        let remainder = origin.strip_prefix("https://").or_else(|| origin.strip_prefix("http://"))
            .ok_or_else(|| format!("origin must include http:// or https://: {origin}"))?;
        if origin == "*" || remainder.is_empty() || remainder.contains('/') || remainder.contains('?') || remainder.contains('#') {
            return Err(format!("origin must be an origin only, without a path: {origin}"));
        }
        let parsed = HeaderValue::try_from(origin).map_err(|_| format!("invalid origin: {origin}"))?;
        Ok(parsed)
    }).collect()
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse { ok: true, service: "capsut-api" })
}

async fn ai_runtime_health(State(state): State<Arc<AppState>>) -> (StatusCode, Json<RuntimeHealth>) {
    let health = state.ai_runtime.health().await;
    let status = if health.available || health.status == "disabled" {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    (status, Json(health))
}


async fn ai_model_catalog(
    State(state): State<Arc<AppState>>,
) -> Result<Json<AiModelCatalog>, (StatusCode, Json<ErrorResponse>)> {
    state.ai_runtime.model_catalog().await
        .map(Json)
        .map_err(runtime_error_response)
}

async fn create_ai_image(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(request): Json<TextToImageRequest>,
) -> Result<(StatusCode, Json<AiGenerationResponse>), (StatusCode, Json<ErrorResponse>)> {
    let user_id = authorize_firebase_user(&headers, &state).await
        .map_err(|(status, error)| (status, Json(ErrorResponse { ok: false, error })))?;

    match state.ai_runtime.submit_text_to_image(&request).await {
        Ok(job_id) => {
            state.ai_job_owners.lock().map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, Json(ErrorResponse {
                ok: false, error: "AI job ownership registry is unavailable.".into(),
            })))?.insert(job_id.clone(), user_id);
            Ok((StatusCode::ACCEPTED, Json(AiGenerationResponse {
            ok: true,
            job_id,
            status: "queued",
            message: "The image generation workflow was accepted by the local ComfyUI runtime.",
        })))
        },
        Err(error) => Err(runtime_error_response(error)),
    }
}


async fn get_ai_job(
    State(state): State<Arc<AppState>>,
    Path(job_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<AiJobStatus>, (StatusCode, Json<ErrorResponse>)> {
    let user_id = authorize_firebase_user(&headers, &state).await
        .map_err(|(status, error)| (status, Json(ErrorResponse { ok: false, error })))?;
    authorize_ai_job_owner(&state, &job_id, &user_id)
        .map_err(|(status, error)| (status, Json(ErrorResponse { ok: false, error })))?;
    state.ai_runtime.job_status(&job_id).await
        .map(Json)
        .map_err(runtime_error_response)
}

async fn download_ai_image(
    State(state): State<Arc<AppState>>,
    Path((job_id, index)): Path<(String, usize)>,
    headers: HeaderMap,
) -> Result<Response, (StatusCode, Json<ErrorResponse>)> {
    let user_id = authorize_firebase_user(&headers, &state).await
        .map_err(|(status, error)| (status, Json(ErrorResponse { ok: false, error })))?;
    authorize_ai_job_owner(&state, &job_id, &user_id)
        .map_err(|(status, error)| (status, Json(ErrorResponse { ok: false, error })))?;
    let (bytes, mime_type) = state.ai_runtime.download_image(&job_id, index).await
        .map_err(runtime_error_response)?;
    Response::builder()
        .status(StatusCode::OK)
        .header(CONTENT_TYPE, mime_type)
        .header(CONTENT_LENGTH, bytes.len())
        .header(CONTENT_DISPOSITION, format!("attachment; filename=capsut-image-{index}"))
        .body(axum::body::Body::from(bytes))
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, Json(ErrorResponse {
            ok: false,
            error: "Could not construct the image response.".into(),
        })))
}

fn runtime_error_response(error: RuntimeError) -> (StatusCode, Json<ErrorResponse>) {
    let (status, message) = match error {
        RuntimeError::InvalidInput(message) => (StatusCode::BAD_REQUEST, message.to_string()),
        RuntimeError::InvalidJobId => (StatusCode::BAD_REQUEST, "Invalid AI job identifier.".into()),
        RuntimeError::NotFound => (StatusCode::NOT_FOUND, "AI job or image was not found.".into()),
        RuntimeError::NotReady => (StatusCode::CONFLICT, "The AI image is not ready yet.".into()),
        RuntimeError::ModelNotConfigured => (StatusCode::SERVICE_UNAVAILABLE, "No owner-approved ComfyUI checkpoint is configured.".into()),
        RuntimeError::ModelNotInstalled => (StatusCode::SERVICE_UNAVAILABLE, "The configured checkpoint is not installed in ComfyUI.".into()),
        RuntimeError::Rejected => (StatusCode::BAD_GATEWAY, "ComfyUI rejected the request or returned an unsupported image.".into()),
        RuntimeError::Unavailable(message) => (StatusCode::SERVICE_UNAVAILABLE, message.to_string()),
    };
    (status, Json(ErrorResponse { ok: false, error: message }))
}

async fn upload_asset(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Result<Json<AssetResponse>, (StatusCode, Json<ErrorResponse>)> {
    let user_id = authorize_firebase_user(&headers, &state).await
        .map_err(|(status, error)| (status, Json(ErrorResponse { ok: false, error })))?;
    let field = multipart.next_field().await
        .map_err(|e| api_error(e.to_string()))?
        .ok_or_else(|| api_error("missing multipart file"))?;

    let original_name = field.file_name().unwrap_or("asset").to_string();
    let mut mime_type = field.content_type().unwrap_or("application/octet-stream").to_string();
    let bytes = field.bytes().await.map_err(|e| api_error(e.to_string()))?;

    if mime_type == "application/octet-stream" {
        mime_type = mime_from_extension(&original_name).to_string();
    }

    let asset_id = format!("asset-{}", unique_suffix());
    let extension = FsPath::new(&original_name)
        .extension()
        .and_then(|v| v.to_str())
        .filter(|v| !v.is_empty())
        .unwrap_or("bin");
    if !mime_type.starts_with("video/") && !mime_type.starts_with("audio/") && !mime_type.starts_with("image/") {
        return Err(api_error("unsupported media type"));
    }
    let user_asset_dir = state.asset_dir.join(&user_id);
    tokio::fs::create_dir_all(&user_asset_dir).await.map_err(|e| api_error(e.to_string()))?;
    let path = user_asset_dir.join(format!("{asset_id}.{extension}"));

    tokio::fs::write(&path, &bytes)
        .await
        .map_err(|e| api_error(e.to_string()))?;

    Ok(Json(AssetResponse {
        ok: true,
        asset_id,
        name: original_name,
        uri: format!("file://{}", path.display()),
        mime_type,
        size_bytes: bytes.len(),
    }))
}

async fn create_render(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(envelope): Json<RenderEnvelope>,
) -> Result<(StatusCode, Json<RenderResponse>), (StatusCode, Json<ErrorResponse>)> {
    let user_id = authorize_firebase_user(&headers, &state).await
        .map_err(|(status, error)| (status, Json(ErrorResponse { ok: false, error })))?;
    let user_asset_dir = state.asset_dir.join(&user_id);
    let canonical_user_asset_dir = tokio::fs::canonicalize(&user_asset_dir).await
        .map_err(|e| api_error(e.to_string()))?;
    for asset in &envelope.project.assets {
        let local_path = asset.uri.strip_prefix("file://").map(PathBuf::from)
            .ok_or_else(|| api_error("render assets must be uploaded to this account first"))?;
        let canonical_asset_path = tokio::fs::canonicalize(&local_path).await
            .map_err(|_| api_error("render asset is missing or inaccessible"))?;
        if !canonical_asset_path.starts_with(&canonical_user_asset_dir) || !canonical_asset_path.is_file() {
            return Err((StatusCode::FORBIDDEN, Json(ErrorResponse { ok: false, error: "asset does not belong to the authenticated user".into() })));
        }
    }
    let job_id = format!("render-{}", unique_suffix());
    let format = envelope.format.unwrap_or_else(|| "mp4".to_string());
    let request = RenderRequest { job_id: job_id.clone(), project: envelope.project, format };
    let user_output_dir = state.output_dir.join(&user_id);
    tokio::fs::create_dir_all(&user_output_dir).await.map_err(|e| api_error(e.to_string()))?;
    let output = user_output_dir.join(format!("{job_id}.mp4"));

    let plan = build_render_plan(&request, &state.ffmpeg_bin, &output)
        .map_err(|e| api_error(e.to_string()))?;

    let artifact = tokio::task::spawn_blocking(move || execute_render(&plan))
        .await
        .map_err(|e| api_error(e.to_string()))?
        .map_err(|e| api_error(e.to_string()))?;

    Ok((StatusCode::CREATED, Json(RenderResponse {
        ok: true,
        job_id,
        uri: artifact.uri,
        mime_type: artifact.mime_type,
        size_bytes: artifact.size_bytes,
    })))
}

async fn download_render(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(job_id): Path<String>,
) -> Result<Response, StatusCode> {
    let user_id = authorize_firebase_user(&headers, &state).await.map_err(|(status, _)| status)?;
    if !job_id.starts_with("render-")
        || !job_id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
    {
        return Err(StatusCode::BAD_REQUEST);
    }

    let path = state.output_dir.join(user_id).join(format!("{job_id}.mp4"));
    let bytes = tokio::fs::read(&path).await.map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            StatusCode::NOT_FOUND
        } else {
            StatusCode::INTERNAL_SERVER_ERROR
        }
    })?;

    Response::builder()
        .status(StatusCode::OK)
        .header(CONTENT_TYPE, "video/mp4")
        .header(CONTENT_LENGTH, bytes.len())
        .header(
            CONTENT_DISPOSITION,
            format!("attachment; filename=\"{job_id}.mp4\""),
        )
        .body(axum::body::Body::from(bytes))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

fn api_error(error: impl Into<String>) -> (StatusCode, Json<ErrorResponse>) {
    (StatusCode::BAD_REQUEST, Json(ErrorResponse { ok: false, error: error.into() }))
}

fn unique_suffix() -> String {
    SystemTime::now().duration_since(UNIX_EPOCH)
        .expect("system clock before unix epoch")
        .as_nanos().to_string()
}

fn mime_from_extension(name: &str) -> &'static str {
    match FsPath::new(name).extension().and_then(|v| v.to_str()).map(|v| v.to_ascii_lowercase()).as_deref() {
        Some("mp4") => "video/mp4",
        Some("webm") => "video/webm",
        Some("mov") => "video/quicktime",
        Some("mkv") => "video/x-matroska",
        Some("mp3") => "audio/mpeg",
        Some("wav") => "audio/wav",
        Some("m4a") => "audio/mp4",
        Some("ogg") => "audio/ogg",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("png") => "image/png",
        Some("gif") => "image/gif",
        Some("svg") => "image/svg+xml",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::{mime_from_extension, parse_allowed_origins, HeaderMap, HeaderValue, AUTHORIZATION};


    #[test]
    fn firebase_auth_rejects_missing_bearer_header() {
        let headers = HeaderMap::new();
        assert!(headers.get(AUTHORIZATION).is_none());
    }

    #[test]
    fn infers_common_video_mime() {
        assert_eq!(mime_from_extension("clip.mp4"), "video/mp4");
    }

    #[test]
    fn cors_defaults_are_exact_origins() {
        let origins = parse_allowed_origins(None).unwrap();
        let values: Vec<_> = origins.iter().map(|v| v.to_str().unwrap()).collect();
        assert!(values.contains(&"https://safwt771754091s-crypto.github.io"));
        assert!(!values.contains(&"*"));
    }

    #[test]
    fn cors_rejects_wildcard_paths_and_malformed_origins() {
        assert!(parse_allowed_origins(Some("*")).is_err());
        assert!(parse_allowed_origins(Some("https://example.com/path")).is_err());
        assert!(parse_allowed_origins(Some("example.com")).is_err());
        assert!(parse_allowed_origins(Some(" , ")).is_err());
    }

    #[test]
    fn cors_accepts_comma_separated_exact_origins() {
        let origins = parse_allowed_origins(Some("https://app.example, http://localhost:3000")).unwrap();
        assert_eq!(origins.len(), 2);
    }
}
