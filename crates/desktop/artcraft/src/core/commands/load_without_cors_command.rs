use futures::TryFutureExt;
use log::{error, info};
use reqwest::Client;
use tauri::ipc::Response;
use url::Url;

/// Domains whose assets may be loaded without CORS. Scheme must be https.
/// Extend this list when a new CDN or media host is added to the backend.
const ALLOWED_HOSTS: &[&str] = &[
  "cdn-2.fakeyou.com",
  "cdn.artcraft.ai",
  "cdn.storyteller.ai",
  "videos.openai.com",
  "upload.storyteller.ai",
  "api.storyteller.ai",
];

fn is_allowed(url: &str) -> bool {
  let Ok(parsed) = Url::parse(url) else { return false };
  if parsed.scheme() != "https" { return false }
  let Some(host) = parsed.host_str() else { return false };
  ALLOWED_HOSTS.iter().any(|&allowed| host == allowed || host.ends_with(&format!(".{allowed}")))
}

/// Request a URL and load it without worrying about CORS.
#[tauri::command]
pub async fn load_without_cors_command(url: String) -> Result<Response, String> {

  info!("load_without_cors_command for URL: {}", url);

  if !is_allowed(&url) {
    error!("load_without_cors_command: rejected URL not in allowlist");
    return Err(format!("URL not permitted: scheme must be https and host must be an allowed CDN"));
  }

  // TODO(bt,2025-07-22): Should we cache clients so we don't need to SSL handshake every time?
  let client = Client::builder()
      .gzip(true)
      .build()
      .map_err(|e| {
        error!("Failed to create HTTP client: {:?}", e);
        format!("Failed to create HTTP client: {:?}", e)
      })?;

  let response = client.get(url.clone())
      .send()
      .await
      .map_err(|e| {
        error!("Failed to send HTTP request: {:?}", e);
        format!("Failed to send HTTP request: {:?}", e)
      })?;

  if response.status() != 200 {
    return Err(format!("Failed to fetch URL: {}. Status: {}", url, response.status()));
  }

  let bytes = response.bytes()
      .await
      .map_err(|e| {
        error!("Failed to read response bytes: {:?}", e);
        format!("Failed to read response bytes: {:?}", e)
      })?;

  Ok(Response::new(bytes.to_vec()))
}
