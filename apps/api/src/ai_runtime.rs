use reqwest::{Client, Url};
use serde::Serialize;
use serde_json::Value;
use std::{
    net::IpAddr,
    time::Duration,
};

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
                    Ok(response) if response.status().is_success() => {
                        match response.json::<Value>().await {
                            Ok(details) => RuntimeHealth {
                                ok: true,
                                runtime: "comfyui",
                                status: "online",
                                available: true,
                                message: "ComfyUI is reachable on the configured private network.",
                                details: Some(details),
                            },
                            Err(_) => unavailable("invalid_response", "ComfyUI responded, but its health response was not valid JSON."),
                        }
                    }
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
    use super::{is_private_runtime_ip, validate_private_runtime_url};
    use std::net::IpAddr;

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
