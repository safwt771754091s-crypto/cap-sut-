use reqwest::{Client, Url};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    net::IpAddr,
    time::{Duration, SystemTime, UNIX_EPOCH},
};


#[derive(Debug, Clone, Deserialize)]
pub struct TextToImageRequest {
    pub prompt: String,
    pub negative_prompt: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub seed: Option<u64>,
}

#[derive(Debug)]
pub enum RuntimeError {
    Unavailable(&'static str),
    ModelNotConfigured,
    ModelNotInstalled,
    Rejected,
    InvalidInput(&'static str),
    NotFound,
    NotReady,
    InvalidJobId,
}

impl TextToImageRequest {
    pub fn validate(&self) -> Result<(), RuntimeError> {
        let prompt = self.prompt.trim();
        if prompt.is_empty() {
            return Err(RuntimeError::InvalidInput("A non-empty image prompt is required."));
        }
        if prompt.len() > 4000 {
            return Err(RuntimeError::InvalidInput("The image prompt must be 4000 bytes or fewer."));
        }
        if self.negative_prompt.as_deref().unwrap_or("").len() > 1500 {
            return Err(RuntimeError::InvalidInput("The negative prompt must be 1500 bytes or fewer."));
        }
        for dimension in [self.width.unwrap_or(512), self.height.unwrap_or(512)] {
            if !(256..=1024).contains(&dimension) || dimension % 64 != 0 {
                return Err(RuntimeError::InvalidInput("Image width and height must be multiples of 64 between 256 and 1024."));
            }
        }
        Ok(())
    }
}


#[derive(Debug, Clone, Serialize)]
pub struct AiImageOutput {
    pub index: usize,
    pub filename: String,
    pub subfolder: String,
    pub image_type: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct AiJobStatus {
    pub job_id: String,
    pub status: String,
    pub images: Vec<AiImageOutput>,
}


#[derive(Debug, Clone, Serialize)]
pub struct AiModelCatalog {
    pub runtime: &'static str,
    pub runtime_status: &'static str,
    pub installed_checkpoints: Vec<String>,
    pub selected_checkpoint: Option<String>,
    pub license_review_approved: bool,
    pub generation_enabled: bool,
}

#[derive(Clone)]
pub struct AiRuntime {
    mode: RuntimeMode,
}

#[derive(Clone)]
enum RuntimeMode {
    Disabled,
    ComfyUi { base_url: Url, client: Client },
}

#[derive(Debug, Serialize)]
pub struct RuntimeHealth {
    pub ok: bool,
    pub runtime: &'static str,
    pub status: &'static str,
    pub available: bool,
    pub message: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<Value>,
}

impl AiRuntime {
    pub fn from_env() -> Result<Self, String> {
        let mode = std::env::var("CAPSUT_AI_RUNTIME")
            .unwrap_or_else(|_| "disabled".to_string())
            .trim()
            .to_ascii_lowercase();

        match mode.as_str() {
            "disabled" | "" => Ok(Self { mode: RuntimeMode::Disabled }),
            "comfyui" => {
                let raw = std::env::var("COMFYUI_BASE_URL")
                    .unwrap_or_else(|_| "http://127.0.0.1:8188".to_string());
                let base_url = validate_private_runtime_url(&raw)?;
                let client = Client::builder()
                    .connect_timeout(Duration::from_secs(2))
                    .timeout(Duration::from_secs(4))
                    .redirect(reqwest::redirect::Policy::none())
                    .build()
                    .map_err(|error| format!("cannot initialize local runtime client: {error}"))?;
                Ok(Self { mode: RuntimeMode::ComfyUi { base_url, client } })
            }
            _ => Err("CAPSUT_AI_RUNTIME must be either disabled or comfyui".into()),
        }
    }



    pub async fn model_catalog(&self) -> Result<AiModelCatalog, RuntimeError> {
        let approved = model_license_approved();
        let configured = std::env::var("CAPSUT_COMFYUI_CHECKPOINT")
            .ok()
            .filter(|name| !name.trim().is_empty() && !name.contains('/') && !name.contains('\\'));
        match &self.mode {
            RuntimeMode::Disabled => Ok(AiModelCatalog {
                runtime: "none",
                runtime_status: "disabled",
                installed_checkpoints: Vec::new(),
                selected_checkpoint: configured,
                license_review_approved: approved,
                generation_enabled: false,
            }),
            RuntimeMode::ComfyUi { base_url, client } => {
                let node_info_url = base_url.join("object_info/CheckpointLoaderSimple")
                    .map_err(|_| RuntimeError::Unavailable("The configured ComfyUI endpoint is invalid."))?;
                let node_info = client.get(node_info_url).send().await
                    .map_err(|_| RuntimeError::Unavailable("ComfyUI is not reachable."))?
                    .error_for_status()
                    .map_err(|_| RuntimeError::Unavailable("ComfyUI could not provide its installed checkpoint list."))?
                    .json::<Value>().await
                    .map_err(|_| RuntimeError::Unavailable("ComfyUI returned invalid node metadata."))?;
                let installed = node_info.pointer("/CheckpointLoaderSimple/input/required/ckpt_name/0")
                    .and_then(Value::as_array)
                    .ok_or(RuntimeError::Unavailable("ComfyUI does not expose the standard checkpoint loader node."))?;
                let installed_checkpoints = installed.iter().filter_map(Value::as_str)
                    .map(str::to_string).collect::<Vec<_>>();
                let selected_checkpoint = configured.filter(|name| installed_checkpoints.iter().any(|item| item == name));
                let generation_enabled = approved && selected_checkpoint.is_some();
                Ok(AiModelCatalog {
                    runtime: "comfyui",
                    runtime_status: "online",
                    installed_checkpoints,
                    selected_checkpoint,
                    license_review_approved: approved,
                    generation_enabled,
                })
            }
        }
    }

    pub async fn submit_text_to_image(&self, request: &TextToImageRequest) -> Result<String, RuntimeError> {
        request.validate()?;
        if !model_license_approved() {
            return Err(RuntimeError::ModelNotConfigured);
        }
        let (base_url, client) = match &self.mode {
            RuntimeMode::Disabled => return Err(RuntimeError::Unavailable("AI generation is disabled; no runtime is connected.")),
            RuntimeMode::ComfyUi { base_url, client } => (base_url, client),
        };

        let checkpoint = std::env::var("CAPSUT_COMFYUI_CHECKPOINT")
            .map_err(|_| RuntimeError::ModelNotConfigured)?;
        if checkpoint.trim().is_empty() || checkpoint.contains('/') || checkpoint.contains('\\') {
            return Err(RuntimeError::ModelNotConfigured);
        }

        let node_info_url = base_url.join("object_info/CheckpointLoaderSimple")
            .map_err(|_| RuntimeError::Unavailable("The configured ComfyUI endpoint is invalid."))?;
        let node_info = client.get(node_info_url).send().await
            .map_err(|_| RuntimeError::Unavailable("ComfyUI is not reachable."))?
            .error_for_status()
            .map_err(|_| RuntimeError::Unavailable("ComfyUI could not provide its installed checkpoint list."))?
            .json::<Value>().await
            .map_err(|_| RuntimeError::Unavailable("ComfyUI returned invalid node metadata."))?;

        let installed = node_info
            .pointer("/CheckpointLoaderSimple/input/required/ckpt_name/0")
            .and_then(Value::as_array)
            .ok_or(RuntimeError::Unavailable("ComfyUI does not expose the standard checkpoint loader node."))?;
        let checkpoint_installed = installed.iter().filter_map(Value::as_str).any(|name| name == checkpoint);
        if !checkpoint_installed {
            return Err(RuntimeError::ModelNotInstalled);
        }

        let seed = request.seed.unwrap_or_else(|| {
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
        });
        let workflow = build_text_to_image_workflow(
            &request.prompt,
            request.negative_prompt.as_deref().unwrap_or(""),
            request.width.unwrap_or(512),
            request.height.unwrap_or(512),
            seed,
            &checkpoint,
        );
        let submit_url = base_url.join("prompt")
            .map_err(|_| RuntimeError::Unavailable("The configured ComfyUI endpoint is invalid."))?;
        let response = client.post(submit_url).json(&json!({ "prompt": workflow })).send().await
            .map_err(|_| RuntimeError::Unavailable("ComfyUI could not accept the generation job."))?;
        if !response.status().is_success() {
            return Err(RuntimeError::Rejected);
        }
        let payload = response.json::<Value>().await
            .map_err(|_| RuntimeError::Unavailable("ComfyUI returned an invalid job response."))?;
        payload.get("prompt_id").and_then(Value::as_str)
            .map(str::to_string)
            .ok_or(RuntimeError::Rejected)
    }


    pub async fn job_status(&self, job_id: &str) -> Result<AiJobStatus, RuntimeError> {
        if !valid_prompt_id(job_id) {
            return Err(RuntimeError::InvalidJobId);
        }
        let (base_url, client) = match &self.mode {
            RuntimeMode::Disabled => return Err(RuntimeError::Unavailable("AI generation is disabled; no runtime is connected.")),
            RuntimeMode::ComfyUi { base_url, client } => (base_url, client),
        };

        let history_url = base_url.join(&format!("history/{job_id}"))
            .map_err(|_| RuntimeError::Unavailable("The configured ComfyUI endpoint is invalid."))?;
        let history = client.get(history_url).send().await
            .map_err(|_| RuntimeError::Unavailable("ComfyUI is not reachable."))?
            .error_for_status()
            .map_err(|_| RuntimeError::Unavailable("ComfyUI could not return job history."))?
            .json::<Value>().await
            .map_err(|_| RuntimeError::Unavailable("ComfyUI returned invalid job history."))?;

        if let Some(entry) = history.get(job_id) {
            let status_text = entry.pointer("/status/status_str").and_then(Value::as_str).unwrap_or("running");
            let completed = entry.pointer("/status/completed").and_then(Value::as_bool).unwrap_or(false);
            let status = match status_text {
                "success" => "completed",
                "error" => "failed",
                _ if completed => "completed",
                _ => "running",
            };
            let images = extract_image_outputs(entry.get("outputs"));
            return Ok(AiJobStatus { job_id: job_id.to_string(), status: status.to_string(), images });
        }

        let queue_url = base_url.join("queue")
            .map_err(|_| RuntimeError::Unavailable("The configured ComfyUI endpoint is invalid."))?;
        let queue = client.get(queue_url).send().await
            .map_err(|_| RuntimeError::Unavailable("ComfyUI is not reachable."))?
            .error_for_status()
            .map_err(|_| RuntimeError::Unavailable("ComfyUI could not return queue status."))?
            .json::<Value>().await
            .map_err(|_| RuntimeError::Unavailable("ComfyUI returned invalid queue status."))?;
        if queue_contains_job(queue.get("queue_running"), job_id) {
            return Ok(AiJobStatus { job_id: job_id.to_string(), status: "running".into(), images: Vec::new() });
        }
        if queue_contains_job(queue.get("queue_pending"), job_id) {
            return Ok(AiJobStatus { job_id: job_id.to_string(), status: "queued".into(), images: Vec::new() });
        }
        Err(RuntimeError::NotFound)
    }

    pub async fn download_image(&self, job_id: &str, image_index: usize) -> Result<(Vec<u8>, String), RuntimeError> {
        let status = self.job_status(job_id).await?;
        if status.status != "completed" {
            return Err(RuntimeError::NotReady);
        }
        let image = status.images.get(image_index).ok_or(RuntimeError::NotFound)?;
        if image.image_type != "output" || !image.subfolder.is_empty()
            || image.filename.is_empty()
            || !image.filename.chars().all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-'))
        {
            return Err(RuntimeError::NotFound);
        }

        let (base_url, client) = match &self.mode {
            RuntimeMode::Disabled => return Err(RuntimeError::Unavailable("AI generation is disabled; no runtime is connected.")),
            RuntimeMode::ComfyUi { base_url, client } => (base_url, client),
        };
        let mut image_url = base_url.join("view")
            .map_err(|_| RuntimeError::Unavailable("The configured ComfyUI endpoint is invalid."))?;
        image_url.query_pairs_mut()
            .append_pair("filename", &image.filename)
            .append_pair("subfolder", "")
            .append_pair("type", "output");
        let response = client.get(image_url).send().await
            .map_err(|_| RuntimeError::Unavailable("ComfyUI image download failed."))?
            .error_for_status()
            .map_err(|_| RuntimeError::NotFound)?;
        let mime_type = response.headers().get(reqwest::header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .unwrap_or("")
            .split(';').next().unwrap_or("")
            .to_string();
        if !matches!(mime_type.as_str(), "image/png" | "image/jpeg" | "image/webp") {
            return Err(RuntimeError::Rejected);
        }
        if response.content_length().is_some_and(|length| length > 20 * 1024 * 1024) {
            return Err(RuntimeError::Rejected);
        }
        let bytes = response.bytes().await
            .map_err(|_| RuntimeError::Unavailable("ComfyUI image download failed."))?;
        if bytes.len() > 20 * 1024 * 1024 {
            return Err(RuntimeError::Rejected);
        }
        Ok((bytes.to_vec(), mime_type))
    }

    pub async fn health(&self) -> RuntimeHealth {
        match &self.mode {
            RuntimeMode::Disabled => RuntimeHealth {
                ok: true,
                runtime: "none",
                status: "disabled",
                available: false,
                message: "AI generation is disabled; no runtime has been connected.",
                details: None,
            },
            RuntimeMode::ComfyUi { base_url, client } => {
                let endpoint = match base_url.join("system_stats") {
                    Ok(value) => value,
                    Err(_) => return unavailable("invalid_config", "The local ComfyUI endpoint is invalid."),
                };

                match client.get(endpoint).send().await {
                    Ok(response) if response.status().is_success() => RuntimeHealth {
                        ok: true,
                        runtime: "comfyui",
                        status: "online",
                        available: true,
                        message: "ComfyUI is reachable on the configured private network.",
                        details: None,
                    },
                    Ok(response) => unavailable("unavailable", if response.status().is_server_error() {
                        "ComfyUI returned a server error."
                    } else {
                        "ComfyUI health endpoint did not return a successful status."
                    }),
                    Err(_) => unavailable("offline", "ComfyUI is not reachable. No paid fallback will be used."),
                }
            }
        }
    }
}



fn model_license_approved() -> bool {
    license_approval_from_value(std::env::var("CAPSUT_MODEL_LICENSE_APPROVED").ok().as_deref())
}

fn license_approval_from_value(value: Option<&str>) -> bool {
    value.is_some_and(|value| value.trim().eq_ignore_ascii_case("true"))
}

fn valid_prompt_id(value: &str) -> bool {
    value.len() == 36
        && value.chars().all(|ch| ch.is_ascii_hexdigit() || ch == '-')
}

fn queue_contains_job(queue: Option<&Value>, job_id: &str) -> bool {
    queue.and_then(Value::as_array).is_some_and(|items| {
        items.iter().any(|item| item.as_array()
            .and_then(|parts| parts.get(1))
            .and_then(Value::as_str) == Some(job_id))
    })
}

fn extract_image_outputs(outputs: Option<&Value>) -> Vec<AiImageOutput> {
    let mut images = Vec::new();
    if let Some(outputs) = outputs.and_then(Value::as_object) {
        for output in outputs.values() {
            if let Some(items) = output.get("images").and_then(Value::as_array) {
                for item in items {
                    let filename = item.get("filename").and_then(Value::as_str).unwrap_or("");
                    let subfolder = item.get("subfolder").and_then(Value::as_str).unwrap_or("");
                    let image_type = item.get("type").and_then(Value::as_str).unwrap_or("");
                    if !filename.is_empty() && image_type == "output" {
                        images.push(AiImageOutput {
                            index: images.len(),
                            filename: filename.to_string(),
                            subfolder: subfolder.to_string(),
                            image_type: image_type.to_string(),
                        });
                    }
                }
            }
        }
    }
    images
}

fn build_text_to_image_workflow(
    prompt: &str,
    negative_prompt: &str,
    width: u32,
    height: u32,
    seed: u64,
    checkpoint: &str,
) -> Value {
    json!({
        "3": {
            "class_type": "KSampler",
            "inputs": {
                "seed": seed,
                "steps": 20,
                "cfg": 7.0,
                "sampler_name": "euler",
                "scheduler": "normal",
                "denoise": 1.0,
                "model": ["4", 0],
                "positive": ["6", 0],
                "negative": ["7", 0],
                "latent_image": ["5", 0]
            }
        },
        "4": {
            "class_type": "CheckpointLoaderSimple",
            "inputs": { "ckpt_name": checkpoint }
        },
        "5": {
            "class_type": "EmptyLatentImage",
            "inputs": { "width": width, "height": height, "batch_size": 1 }
        },
        "6": {
            "class_type": "CLIPTextEncode",
            "inputs": { "text": prompt, "clip": ["4", 1] }
        },
        "7": {
            "class_type": "CLIPTextEncode",
            "inputs": { "text": negative_prompt, "clip": ["4", 1] }
        },
        "8": {
            "class_type": "VAEDecode",
            "inputs": { "samples": ["3", 0], "vae": ["4", 2] }
        },
        "9": {
            "class_type": "SaveImage",
            "inputs": { "filename_prefix": "capsut", "images": ["8", 0] }
        }
    })
}

fn unavailable(status: &'static str, message: &'static str) -> RuntimeHealth {
    RuntimeHealth {
        ok: false,
        runtime: "comfyui",
        status,
        available: false,
        message,
        details: None,
    }
}

fn validate_private_runtime_url(raw: &str) -> Result<Url, String> {
    let url = Url::parse(raw).map_err(|_| "COMFYUI_BASE_URL must be a valid URL".to_string())?;
    if url.scheme() != "http" {
        return Err("ComfyUI must use HTTP on a private local network; public HTTPS endpoints are not accepted".into());
    }
    if !url.username().is_empty() || url.password().is_some() || url.query().is_some() || url.fragment().is_some() {
        return Err("COMFYUI_BASE_URL must not contain credentials, query parameters, or fragments".into());
    }
    if url.path() != "/" && !url.path().is_empty() {
        return Err("COMFYUI_BASE_URL must be an origin only, without a path".into());
    }

    let host = url.host_str().ok_or_else(|| "COMFYUI_BASE_URL must include a host".to_string())?;
    let allowed = if host.eq_ignore_ascii_case("localhost") {
        true
    } else if let Ok(address) = host.parse::<IpAddr>() {
        is_private_runtime_ip(address)
    } else {
        false
    };

    if !allowed {
        return Err("ComfyUI host must be localhost or a private-network IP address".into());
    }
    Ok(url)
}

fn is_private_runtime_ip(address: IpAddr) -> bool {
    match address {
        IpAddr::V4(ip) => ip.is_loopback() || ip.is_private(),
        IpAddr::V6(ip) => {
            ip.is_loopback()
                || (ip.segments()[0] & 0xfe00) == 0xfc00
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{build_text_to_image_workflow, extract_image_outputs, is_private_runtime_ip, license_approval_from_value, queue_contains_job, valid_prompt_id, validate_private_runtime_url, RuntimeError, TextToImageRequest};
    use std::net::IpAddr;



    #[test]
    fn model_license_requires_explicit_true_approval() {
        assert!(!license_approval_from_value(None));
        assert!(!license_approval_from_value(Some("")));
        assert!(!license_approval_from_value(Some("false")));
        assert!(!license_approval_from_value(Some("yes")));
        assert!(license_approval_from_value(Some("true")));
        assert!(license_approval_from_value(Some(" TRUE ")));
    }

    #[test]
    fn validates_comfyui_prompt_ids() {
        assert!(valid_prompt_id("123e4567-e89b-12d3-a456-426614174000"));
        assert!(!valid_prompt_id("../history/123"));
        assert!(!valid_prompt_id("not-a-uuid"));
    }

    #[test]
    fn locates_jobs_in_comfyui_queue_tuples() {
        let queue = serde_json::json!({
            "queue_pending": [[1, "123e4567-e89b-12d3-a456-426614174000", {}, [], {}]]
        });
        assert!(queue_contains_job(
            queue.get("queue_pending"),
            "123e4567-e89b-12d3-a456-426614174000"
        ));
        assert!(!queue_contains_job(queue.get("queue_running"), "123e4567-e89b-12d3-a456-426614174000"));
    }

    #[test]
    fn extracts_only_comfyui_output_images() {
        let outputs = serde_json::json!({
            "9": {
                "images": [
                    {"filename": "capsut_00001.png", "subfolder": "", "type": "output"},
                    {"filename": "preview.png", "subfolder": "", "type": "temp"}
                ]
            }
        });
        let images = extract_image_outputs(Some(&outputs));
        assert_eq!(images.len(), 1);
        assert_eq!(images[0].filename, "capsut_00001.png");
        assert_eq!(images[0].index, 0);
    }

    #[test]
    fn validates_text_to_image_prompt_and_dimensions() {
        let valid = TextToImageRequest {
            prompt: "A quiet mountain village at sunrise".into(),
            negative_prompt: None,
            width: Some(768),
            height: Some(512),
            seed: Some(42),
        };
        assert!(valid.validate().is_ok());
        let empty = TextToImageRequest { prompt: " ".into(), ..valid.clone() };
        assert!(matches!(empty.validate(), Err(RuntimeError::InvalidInput(_))));
        let invalid_dimensions = TextToImageRequest { width: Some(513), ..valid.clone() };
        assert!(matches!(invalid_dimensions.validate(), Err(RuntimeError::InvalidInput(_))));
        let oversized = TextToImageRequest { prompt: "x".repeat(4001), ..valid };
        assert!(matches!(oversized.validate(), Err(RuntimeError::InvalidInput(_))));
    }

    #[test]
    fn builds_only_the_server_owned_standard_image_workflow() {
        let workflow = build_text_to_image_workflow("blue house", "blur", 512, 512, 7, "approved.safetensors");
        assert_eq!(workflow["4"]["class_type"], "CheckpointLoaderSimple");
        assert_eq!(workflow["4"]["inputs"]["ckpt_name"], "approved.safetensors");
        assert_eq!(workflow["6"]["inputs"]["text"], "blue house");
        assert_eq!(workflow["7"]["inputs"]["text"], "blur");
        assert_eq!(workflow["5"]["inputs"]["width"], 512);
        assert_eq!(workflow["9"]["class_type"], "SaveImage");
        assert_eq!(workflow.as_object().unwrap().len(), 7);
    }

    #[test]
    fn accepts_local_and_private_runtime_addresses() {
        assert!(validate_private_runtime_url("http://127.0.0.1:8188").is_ok());
        assert!(validate_private_runtime_url("http://localhost:8188/").is_ok());
        assert!(validate_private_runtime_url("http://192.168.1.20:8188").is_ok());
        assert!(validate_private_runtime_url("http://10.0.0.8:8188").is_ok());
    }

    #[test]
    fn rejects_public_and_metadata_addresses() {
        assert!(validate_private_runtime_url("http://example.com:8188").is_err());
        assert!(validate_private_runtime_url("http://8.8.8.8:8188").is_err());
        assert!(validate_private_runtime_url("http://169.254.169.254").is_err());
        assert!(!is_private_runtime_ip("169.254.169.254".parse::<IpAddr>().unwrap()));
    }

    #[test]
    fn rejects_urls_with_credentials_paths_or_query_strings() {
        assert!(validate_private_runtime_url("http://user:pass@127.0.0.1:8188").is_err());
        assert!(validate_private_runtime_url("http://127.0.0.1:8188/admin").is_err());
        assert!(validate_private_runtime_url("http://127.0.0.1:8188?next=example.com").is_err());
        assert!(validate_private_runtime_url("https://127.0.0.1:8188").is_err());
    }
}
