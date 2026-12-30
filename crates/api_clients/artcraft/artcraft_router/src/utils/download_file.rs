use std::time::Duration;

use crate::errors::artcraft_router_error::ArtcraftRouterError;
use crate::errors::download_error::DownloadError;

/// Largest body a download may return, counted while it arrives and after
/// content decoding. The backend's copy of this helper
/// (storytold/artcraft-services) has the same cap.
const MAX_DOWNLOAD_BYTES: usize = 1 << 30;

/// Deadline for the whole transfer, from connecting to the end of the body.
/// The backend's copy of this helper has the same deadline.
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(600);

/// Download a file from a URL, returning its bytes.
///
/// Fails rather than buffer more than `MAX_DOWNLOAD_BYTES` or wait longer
/// than `DOWNLOAD_TIMEOUT`.
pub async fn download_file(url: &str) -> Result<Vec<u8>, ArtcraftRouterError> {
  download_within_limits(url, MAX_DOWNLOAD_BYTES, DOWNLOAD_TIMEOUT).await
}

async fn download_within_limits(
  url: &str,
  max_bytes: usize,
  timeout: Duration,
) -> Result<Vec<u8>, ArtcraftRouterError> {
  let client = reqwest::Client::builder()
    .timeout(timeout)
    .build()
    .map_err(|err| DownloadError::ReqwestDownload {
      url: url.to_string(),
      maybe_status: err.status(),
      error: err,
    })?;

  let mut response = client.get(url)
    .send()
    .await
    .map_err(|err| DownloadError::ReqwestDownload {
      url: url.to_string(),
      maybe_status: err.status(),
      error: err,
    })?;

  let status = response.status();
  if !status.is_success() {
    return Err(DownloadError::BadStatus {
      url: url.to_string(),
      status_code: status.as_u16(),
    }.into());
  }

  // Read chunk by chunk, so an oversized body is refused instead of buffered.
  let mut bytes = Vec::new();
  loop {
    let maybe_chunk = response.chunk()
      .await
      .map_err(|err| DownloadError::ReqwestDownload {
        url: url.to_string(),
        maybe_status: err.status(),
        error: err,
      })?;

    let Some(chunk) = maybe_chunk else {
      return Ok(bytes);
    };

    if bytes.len() + chunk.len() > max_bytes {
      return Err(DownloadError::TooLarge {
        url: url.to_string(),
        max_bytes,
      }.into());
    }

    bytes.extend_from_slice(&chunk);
  }
}

#[cfg(test)]
mod tests {
  use std::io::{Read, Write};
  use std::net::TcpListener;
  use std::thread;

  use super::*;

  /// The test server sends `CHUNK` as `CHUNK_COUNT` separate HTTP chunks, so
  /// the body only reaches the cap once its chunks are added up.
  const CHUNK: &[u8] = b"sixteen byte row";
  const CHUNK_COUNT: usize = 4;

  #[tokio::test]
  async fn a_body_at_the_cap_downloads_whole_and_one_byte_more_is_refused() {
    let body = CHUNK.repeat(CHUNK_COUNT);

    let at_cap = download_within_limits(&serve_body_once(), body.len(), DOWNLOAD_TIMEOUT).await;
    assert_eq!(at_cap.expect("a body at the cap should download"), body);

    let over_cap = download_within_limits(&serve_body_once(), body.len() - 1, DOWNLOAD_TIMEOUT).await;
    assert!(
      matches!(over_cap, Err(ArtcraftRouterError::Download(DownloadError::TooLarge { .. }))),
      "a body one byte over the cap should be refused, got {:?}",
      over_cap,
    );
  }

  /// Serve one request on localhost and return its URL. The response body is
  /// `CHUNK`, `CHUNK_COUNT` times.
  fn serve_body_once() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind localhost");
    let url = format!("http://{}/file.bin", listener.local_addr().expect("local address"));

    thread::spawn(move || {
      let (mut socket, _) = listener.accept().expect("accept");

      // Answer only once the whole request head has arrived.
      let mut request = Vec::new();
      let mut buffer = [0u8; 1024];
      while !request.windows(4).any(|window| window == b"\r\n\r\n") {
        let read = socket.read(&mut buffer).expect("read request");
        assert!(read > 0, "connection closed before the request head finished");
        request.extend_from_slice(&buffer[..read]);
      }

      let mut response = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n".to_vec();
      for _ in 0..CHUNK_COUNT {
        response.extend_from_slice(format!("{:x}\r\n", CHUNK.len()).as_bytes());
        response.extend_from_slice(CHUNK);
        response.extend_from_slice(b"\r\n");
      }
      response.extend_from_slice(b"0\r\n\r\n");

      // The client hangs up once it refuses the body, so this write may fail.
      let _ = socket.write_all(&response);
    });

    url
  }
}
