use std::collections::BTreeMap;
use std::time::Duration;

use log::{info, warn};
use reqwest::header::SET_COOKIE;
use reqwest::{Client, Method, RequestBuilder, Response};
use serde::de::DeserializeOwned;
use serde::Deserialize;
use url::Url;

use crate::utils::api_host::ApiHost;
use crate::utils::storyteller_client_builder::storyteller_client_builder;

/// Rejection bodies are small JSON objects; anything larger is not one of ours.
const MAX_REJECTION_BODY_BYTES: usize = 16 * 1024;

/// Native transport for the session bridge. No request/response bodies, cookies,
/// or challenge credentials are logged, even at debug level. Never follows redirects.
#[derive(Clone)]
pub struct LoginChallengeClient {
  client: Client,
  api_host: ApiHost,
}

#[derive(Debug)]
pub struct LoginChallengeClientError {
  pub status: Option<u16>,
  pub message: &'static str,
  /// The server's explanation for a non-2xx response, when it sent one.
  pub maybe_rejection: Option<LoginRejection>,
}

/// The error fields of a rejected login or signup response, such as
/// `{"error_type":"UsernameTaken","error_fields":{"username":"username is taken"}}`.
/// Only these fields are parsed, so no credential can end up in this struct.
#[derive(Debug, Default, Deserialize)]
pub struct LoginRejection {
  pub error_type: Option<String>,
  pub error_message: Option<String>,
  #[serde(default)]
  pub error_fields: BTreeMap<String, String>,
}

impl LoginChallengeClient {
  pub fn new(api_host: &ApiHost) -> Result<Self, LoginChallengeClientError> {
    let mut builder = storyteller_client_builder(api_host);
    if matches!(api_host, ApiHost::Localhost { .. }) {
      builder = builder.no_proxy();
    }
    let client = builder
      .timeout(Duration::from_secs(15))
      .redirect(reqwest::redirect::Policy::none())
      .build()
      .map_err(|_| LoginChallengeClientError::invalid("Unable to initialize login client"))?;
    Ok(Self {
      client,
      api_host: api_host.clone(),
    })
  }

  pub fn api_origin(&self) -> String {
    self.api_host.to_api_hostname_and_scheme()
  }

  pub fn api_url(&self) -> Url {
    Url::parse(&format!("{}/", self.api_origin())).expect("ApiHost must produce a valid origin")
  }

  pub fn allows_verification_url(&self, value: &str) -> bool {
    let Ok(url) = Url::parse(value) else {
      return false;
    };
    let origin_allowed = match self.api_host {
      ApiHost::Localhost { .. } => ["http://localhost:4200", "http://127.0.0.1:4200", "http://localhost:4201", "http://127.0.0.1:4201"]
        .contains(&url.origin().ascii_serialization().as_str()),
      ApiHost::Storyteller => ["https://app.getartcraft.com", "https://getartcraft.com", "https://www.getartcraft.com"]
        .contains(&url.origin().ascii_serialization().as_str()),
      ApiHost::FakeYou => false,
    };
    origin_allowed
      && url.username().is_empty()
      && url.password().is_none()
      && url.path() == "/login/desktop"
      && url.query().is_none()
      && url
        .fragment()
        .and_then(|f| f.strip_prefix("approval_token="))
        .map(|s| {
          s.len() == 43
            && s
              .bytes()
              .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
        })
        .unwrap_or(false)
  }

  pub(crate) fn request(&self, method: Method, path: &str) -> RequestBuilder {
    self
      .client
      .request(method, format!("{}{path}", self.api_origin()))
      .header("Accept", "application/json")
  }

  pub(crate) async fn send<T: DeserializeOwned>(
    &self,
    request: RequestBuilder,
    path: &str,
  ) -> Result<(T, Option<String>), LoginChallengeClientError> {
    let origin = self.api_origin();
    info!("Website login request: origin={} path={}", origin, path);
    let response = request.send().await.map_err(|_| {
      warn!(
        "Website login network failure: origin={} path={}",
        origin, path
      );
      LoginChallengeClientError::invalid("Unable to reach the login server")
    })?;
    let status = response.status();
    if !status.is_success() {
      warn!(
        "Website login HTTP failure: origin={} path={} status={}",
        origin,
        path,
        status.as_u16()
      );
      return Err(LoginChallengeClientError {
        status: Some(status.as_u16()),
        message: "Login server rejected the request",
        maybe_rejection: read_rejection(response).await,
      });
    }
    let session_cookie = response
      .headers()
      .get_all(SET_COOKIE)
      .iter()
      .filter_map(|v| v.to_str().ok())
      .find(|v| {
        cookie::Cookie::parse(*v)
          .map(|c| c.name() == "session")
          .unwrap_or(false)
      })
      .map(str::to_owned);
    let body = response.json().await.map_err(|_| {
      warn!(
        "Website login invalid response: origin={} path={}",
        origin, path
      );
      LoginChallengeClientError::invalid("Invalid response from login server")
    })?;
    Ok((body, session_cookie))
  }
}

impl LoginChallengeClientError {
  pub fn invalid(message: &'static str) -> Self {
    Self {
      status: None,
      message,
      maybe_rejection: None,
    }
  }
}

impl std::fmt::Display for LoginChallengeClientError {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    match self.status {
      Some(status) => write!(f, "{} (HTTP {})", self.message, status),
      None => write!(f, "{}", self.message),
    }
  }
}

impl std::error::Error for LoginChallengeClientError {}

async fn read_rejection(mut response: Response) -> Option<LoginRejection> {
  if response.content_length().is_some_and(|len| len > MAX_REJECTION_BODY_BYTES as u64) {
    return None;
  }
  let mut body = Vec::new();
  while let Some(chunk) = response.chunk().await.ok()? {
    if chunk.len() > MAX_REJECTION_BODY_BYTES.saturating_sub(body.len()) {
      return None;
    }
    body.extend_from_slice(&chunk);
  }
  serde_json::from_slice(&body).ok()
}

#[cfg(test)]
mod tests {
  use std::io::{Read, Write};
  use std::net::{TcpListener, TcpStream};
  use std::sync::mpsc;
  use std::thread;
  use std::time::Duration;

  use super::*;

  #[tokio::test]
  async fn oversized_chunked_rejection_stops_reading_before_stream_ends() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = u32::from(listener.local_addr().unwrap().port());
    let (done_tx, done_rx) = mpsc::channel();

    let server = thread::spawn(move || {
      let (mut stream, _) = listener.accept().unwrap();
      stream.set_nodelay(true).unwrap();
      stream.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
      read_http_request(&mut stream);

      stream
        .write_all(b"HTTP/1.1 400 Bad Request\r\nContent-Type: application/json\r\nTransfer-Encoding: chunked\r\n\r\n")
        .unwrap();
      write_chunk(&mut stream, &[b'a'; 8192]).unwrap();
      write_chunk(&mut stream, &[b'a'; MAX_REJECTION_BODY_BYTES - 8192 + 1]).unwrap();
      stream.flush().unwrap();

      let stopped_before_eof = done_rx.recv_timeout(Duration::from_secs(2)).is_ok();
      if !stopped_before_eof {
        let _ = stream.write_all(b"0\r\n\r\n");
        let _ = stream.flush();
      }
      stopped_before_eof
    });

    let client = LoginChallengeClient::new(&ApiHost::Localhost { port }).unwrap();
    let error = client.create().await.err().expect("HTTP 400 must fail");
    let _ = done_tx.send(());

    let stopped_before_eof = server.join().unwrap();
    assert!(
      stopped_before_eof,
      "read_rejection buffered until stream EOF instead of stopping at MAX_REJECTION_BODY_BYTES"
    );
    assert_eq!(error.status, Some(400));
    assert!(error.maybe_rejection.is_none());
  }

  #[tokio::test]
  async fn chunked_rejection_at_size_limit_parses_across_chunks() {
    let prefix = r#"{"error_type":"UsernameTaken","error_message":""#;
    let suffix = r#""}"#;
    let message = "x".repeat(MAX_REJECTION_BODY_BYTES - prefix.len() - suffix.len());
    let payload = format!("{prefix}{message}{suffix}");
    assert_eq!(payload.len(), MAX_REJECTION_BODY_BYTES);

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = u32::from(listener.local_addr().unwrap().port());
    let payload_bytes = payload.into_bytes();

    let server = thread::spawn(move || {
      let (mut stream, _) = listener.accept().unwrap();
      stream.set_nodelay(true).unwrap();
      stream.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
      read_http_request(&mut stream);

      stream
        .write_all(b"HTTP/1.1 400 Bad Request\r\nContent-Type: application/json\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n")
        .unwrap();
      let split = 4096;
      write_chunk(&mut stream, &payload_bytes[..split]).unwrap();
      write_chunk(&mut stream, &payload_bytes[split..]).unwrap();
      stream.write_all(b"0\r\n\r\n").unwrap();
      stream.flush().unwrap();
    });

    let client = LoginChallengeClient::new(&ApiHost::Localhost { port }).unwrap();
    let error = client.create().await.err().expect("HTTP 400 must fail");
    server.join().unwrap();

    assert_eq!(error.status, Some(400));
    let rejection = error
      .maybe_rejection
      .expect("chunked rejection at MAX_REJECTION_BODY_BYTES must parse");
    assert_eq!(rejection.error_type.as_deref(), Some("UsernameTaken"));
    assert_eq!(rejection.error_message.as_deref(), Some(message.as_str()));
  }

  fn read_http_request(stream: &mut TcpStream) {
    let mut data = Vec::new();
    let mut buffer = [0_u8; 1024];
    loop {
      let count = stream.read(&mut buffer).unwrap();
      assert!(count > 0, "client closed connection before sending HTTP request");
      data.extend_from_slice(&buffer[..count]);
      if let Some(end) = data.windows(4).position(|window| window == b"\r\n\r\n") {
        let headers = String::from_utf8_lossy(&data[..end]).to_ascii_lowercase();
        let content_length = headers
          .lines()
          .find_map(|line| line.strip_prefix("content-length:"))
          .and_then(|value| value.trim().parse::<usize>().ok())
          .unwrap_or(0);
        if data.len() >= end + 4 + content_length {
          break;
        }
      }
    }
  }

  fn write_chunk(stream: &mut TcpStream, bytes: &[u8]) -> std::io::Result<()> {
    write!(stream, "{:x}\r\n", bytes.len())?;
    stream.write_all(bytes)?;
    stream.write_all(b"\r\n")
  }
}
