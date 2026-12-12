use std::path::PathBuf;

use anyhow::{anyhow, bail, Result};
use log::{error, info};
use tokio::io::{self, AsyncBufRead, AsyncBufReadExt, AsyncWriteExt, BufReader};

mod auth;
mod client;
mod server;
mod tools;
mod types;

use types::JsonRpcResponse;

/// Largest accepted single stdio frame. Lines beyond this are consumed and
/// rejected so a runaway peer cannot grow memory without bound; the largest
/// legitimate request is a tools/call argument object of a few KB.
const MAX_FRAME_BYTES: usize = 16 * 1024 * 1024;

enum FrameRead {
  Eof,
  Line,
  Oversized,
}

/// Read one newline-terminated frame into `buf`, appending at most
/// `MAX_FRAME_BYTES`. An oversized frame is still consumed through its
/// newline so the stream stays framed, then reported as `Oversized`.
async fn read_frame<R: AsyncBufRead + Unpin>(reader: &mut R, buf: &mut Vec<u8>) -> io::Result<FrameRead> {
  let mut oversized = false;
  loop {
    let available = reader.fill_buf().await?;
    if available.is_empty() {
      return Ok(if oversized {
        FrameRead::Oversized
      } else if buf.is_empty() {
        FrameRead::Eof
      } else {
        FrameRead::Line
      });
    }
    let (chunk, done) = match available.iter().position(|b| *b == b'\n') {
      Some(pos) => (&available[..=pos], true),
      None => (available, false),
    };
    let n = chunk.len();
    if oversized || buf.len() + n > MAX_FRAME_BYTES {
      oversized = true;
    } else {
      buf.extend_from_slice(chunk);
    }
    reader.consume(n);
    if done {
      return Ok(if oversized { FrameRead::Oversized } else { FrameRead::Line });
    }
  }
}

/// Parse the mandatory automation roots. Per the app-agents rules, an agent
/// entry point MUST refuse to start without `--automation-read-root` and
/// `--automation-write-root`; every tool-facing file access stays inside them.
fn parse_automation_roots(args: &[String]) -> Result<(PathBuf, PathBuf)> {
  let mut read_root: Option<PathBuf> = None;
  let mut write_root: Option<PathBuf> = None;
  let mut i = 0;
  while i < args.len() {
    let arg = &args[i];
    if arg == "--automation-read-root" {
      i += 1;
      let value = args.get(i).ok_or_else(|| anyhow!("--automation-read-root requires a directory path"))?;
      read_root = Some(PathBuf::from(value));
    } else if let Some(value) = arg.strip_prefix("--automation-read-root=") {
      read_root = Some(PathBuf::from(value));
    } else if arg == "--automation-write-root" {
      i += 1;
      let value = args.get(i).ok_or_else(|| anyhow!("--automation-write-root requires a directory path"))?;
      write_root = Some(PathBuf::from(value));
    } else if let Some(value) = arg.strip_prefix("--automation-write-root=") {
      write_root = Some(PathBuf::from(value));
    } else {
      bail!("unrecognized argument: '{}' (expected --automation-read-root <dir> and --automation-write-root <dir>)", arg);
    }
    i += 1;
  }
  match (read_root, write_root) {
    (Some(read), Some(write)) => Ok((read, write)),
    _ => bail!("artcraft-mcp requires --automation-read-root <dir> and --automation-write-root <dir>; tool-facing file access is confined to those roots"),
  }
}

#[tokio::main]
async fn main() {
  // Default to warn so credential-permission warnings (README) reach the
  // user when RUST_LOG is unset; explicit RUST_LOG still wins.
  env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();

  let argv: Vec<String> = std::env::args().skip(1).collect();
  let (read_root, write_root) = match parse_automation_roots(&argv) {
    Ok(roots) => roots,
    Err(e) => {
      error!("{}", e);
      std::process::exit(2);
    },
  };
  if let Err(e) = tools::safety::set_automation_roots(&read_root, &write_root) {
    error!("Failed to configure automation roots: {}", e);
    std::process::exit(2);
  }
  info!("ArtCraft MCP Server starting (read root: {}, write root: {})", read_root.display(), write_root.display());

  let mut mcp_server = server::McpServer::new();

  let stdin = io::stdin();
  let mut reader = BufReader::new(stdin);
  let mut stdout = io::stdout();
  let mut frame: Vec<u8> = Vec::new();

  loop {
    frame.clear();
    let read = match read_frame(&mut reader, &mut frame).await {
      Ok(r) => r,
      Err(e) => {
        error!("Failed to read stdin: {}", e);
        break;
      },
    };
    let response: Option<serde_json::Value> = match read {
      FrameRead::Eof => {
        info!("Stdin closed, shutting down");
        break;
      },
      FrameRead::Oversized => serde_json::to_value(JsonRpcResponse::error(None, -32600, format!("Invalid Request: frame exceeds the {} byte limit", MAX_FRAME_BYTES))).ok(),
      FrameRead::Line => match std::str::from_utf8(&frame) {
        Ok(s) => {
          let json_line = s.trim();
          if json_line.is_empty() {
            continue;
          }
          mcp_server.handle_request(json_line).await
        },
        Err(_) => serde_json::to_value(JsonRpcResponse::error(None, -32700, "Parse error: frame is not valid UTF-8".to_string())).ok(),
      },
    };
    if let Some(resp) = response {
      let json_response = match serde_json::to_string(&resp) {
        Ok(s) => s,
        Err(e) => {
          error!("Failed to serialize response: {}", e);
          continue;
        },
      };
      if let Err(e) = stdout.write_all(json_response.as_bytes()).await {
        error!("Failed to write response: {}", e);
        break;
      }
      if let Err(e) = stdout.write_all(b"\n").await {
        error!("Failed to write response: {}", e);
        break;
      }
      if let Err(e) = stdout.flush().await {
        error!("Failed to flush response: {}", e);
        break;
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
  }

  #[test]
  fn requires_both_roots() {
    assert!(parse_automation_roots(&args(&[])).is_err());
    assert!(parse_automation_roots(&args(&["--automation-read-root", "/tmp/r"])).is_err());
    assert!(parse_automation_roots(&args(&["--automation-write-root", "/tmp/w"])).is_err());
  }

  #[test]
  fn accepts_split_and_equals_forms() {
    let (read, write) = parse_automation_roots(&args(&["--automation-read-root", "/tmp/r", "--automation-write-root=/tmp/w"])).unwrap();
    assert_eq!(read, PathBuf::from("/tmp/r"));
    assert_eq!(write, PathBuf::from("/tmp/w"));
  }

  #[test]
  fn missing_flag_value_is_an_error() {
    assert!(parse_automation_roots(&args(&["--automation-read-root"])).is_err());
  }

  mod frame_tests {
    use super::*;

    #[tokio::test]
    async fn read_frame_delivers_a_line() {
      let mut src: &[u8] = b"{\"a\":1}\nrest";
      let mut buf = Vec::new();
      assert!(matches!(read_frame(&mut src, &mut buf).await.unwrap(), FrameRead::Line));
      assert_eq!(buf, b"{\"a\":1}\n");
    }

    #[tokio::test]
    async fn read_frame_signals_eof() {
      let mut src: &[u8] = b"";
      let mut buf = Vec::new();
      assert!(matches!(read_frame(&mut src, &mut buf).await.unwrap(), FrameRead::Eof));
    }

    #[tokio::test]
    async fn read_frame_discards_oversized_lines() {
      let mut payload = vec![b'x'; MAX_FRAME_BYTES + 10];
      payload.push(b'\n');
      payload.extend_from_slice(b"{\"b\":2}\n");
      let mut src: &[u8] = &payload;
      let mut buf = Vec::new();
      assert!(matches!(read_frame(&mut src, &mut buf).await.unwrap(), FrameRead::Oversized));
      buf.clear();
      // The oversized frame was fully consumed; the next line still frames correctly.
      assert!(matches!(read_frame(&mut src, &mut buf).await.unwrap(), FrameRead::Line));
      assert_eq!(buf, b"{\"b\":2}\n");
    }
  }

  #[test]
  fn rejects_unrecognized_args() {
    assert!(parse_automation_roots(&args(&["--verbose", "--automation-read-root=/r", "--automation-write-root=/w"])).is_err());
  }
}
