use std::path::PathBuf;

use anyhow::{anyhow, bail, Result};
use log::{error, info};
use tokio::io::{self, AsyncBufReadExt, AsyncWriteExt, BufReader};

mod auth;
mod client;
mod server;
mod tools;
mod types;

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
  env_logger::init();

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
  let mut line = String::new();

  loop {
    line.clear();
    match reader.read_line(&mut line).await {
      Ok(0) => {
        info!("Stdin closed, shutting down");
        break;
      },
      Ok(_) => {
        let json_line = line.trim();
        if json_line.is_empty() {
          continue;
        }

        if let Some(resp) = mcp_server.handle_request(json_line).await {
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
      },
      Err(e) => {
        error!("Error reading stdin: {}", e);
        break;
      },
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

  #[test]
  fn rejects_unrecognized_args() {
    assert!(parse_automation_roots(&args(&["--verbose", "--automation-read-root=/r", "--automation-write-root=/w"])).is_err());
  }
}
