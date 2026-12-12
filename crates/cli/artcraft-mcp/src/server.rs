use std::sync::OnceLock;

use log::{debug, error, info, warn};
use serde_json::{json, Value};

use crate::auth::load_credentials;
use crate::client::ArtCraftClient;
use crate::tools;
use crate::types::*;

const DEFAULT_PROTOCOL_VERSION: &str = "2025-03-26";
const SUPPORTED_PROTOCOL_VERSIONS: &[&str] = &["2024-11-05", "2025-03-26"];
const SERVER_NAME: &str = "artcraft-mcp";

static TOOLS_LIST_JSON: OnceLock<Value> = OnceLock::new();

pub struct McpServer {
  client: ArtCraftClient,
  initialized: bool,
}

/// One accepted frame is bounded at 16 MiB, but a batch fans out into one
/// full response per member — `tools/list` clones the whole catalog each
/// time — so member count needs its own cap or a single frame can balloon
/// into gigabytes of retained responses.
const MAX_BATCH_MEMBERS: usize = 64;

impl McpServer {
  pub fn new() -> Self {
    let credentials = load_credentials();
    let client = ArtCraftClient::new(credentials);

    Self { client, initialized: false }
  }

  pub async fn handle_request(&mut self, json_line: &str) -> Option<Value> {
    // Protocol 2025-03-26 clients may send JSON-RPC batches: an array of
    // requests and notifications, answered by one correlated array that
    // omits notification results.
    let parsed: Value = match serde_json::from_str(json_line) {
      Ok(v) => v,
      Err(e) => {
        error!("Failed to parse JSON-RPC message: {}", e);
        return serde_json::to_value(JsonRpcResponse::error(None, -32700, format!("Parse error: {}", e))).ok();
      },
    };

    match parsed {
      Value::Array(batch) => {
        if batch.is_empty() {
          return serde_json::to_value(JsonRpcResponse::error(None, -32600, "Invalid Request: empty batch".to_string())).ok();
        }
        if batch.len() > MAX_BATCH_MEMBERS {
          return serde_json::to_value(JsonRpcResponse::error(None, -32600, format!("Invalid Request: batch exceeds {} members", MAX_BATCH_MEMBERS))).ok();
        }
        let mut responses = Vec::new();
        for member in batch {
          if let Some(resp) = self.dispatch(member).await {
            match serde_json::to_value(resp) {
              Ok(v) => responses.push(v),
              Err(e) => error!("Failed to serialize batch member response: {}", e),
            }
          }
        }
        // A batch of pure notifications yields no response at all.
        if responses.is_empty() { None } else { Some(Value::Array(responses)) }
      },
      single => self.dispatch(single).await.and_then(|r| serde_json::to_value(r).ok()),
    }
  }

  async fn dispatch(&mut self, message: Value) -> Option<JsonRpcResponse> {
    // Batch members must be objects; serde would otherwise accept positional
    // array encodings of a request.
    if !message.is_object() {
      return Some(JsonRpcResponse::error(None, -32600, "Invalid Request: expected an object".to_string()));
    }
    // Presence of the "id" member decides request-vs-notification: an
    // explicit "id": null is a request (and gets a response with a null id),
    // while an absent member is a notification. serde collapses both to
    // `id: None`, so presence must be checked on the raw object first.
    let has_id_key = message.get("id").is_some();
    let request: JsonRpcRequest = match serde_json::from_value(message) {
      Ok(req) => req,
      Err(e) => {
        error!("Failed to parse JSON-RPC request: {}", e);
        return Some(JsonRpcResponse::error(None, -32600, format!("Invalid Request: {}", e)));
      },
    };

    // JSON-RPC 2.0 requires the "2.0" marker and a string, number, or null
    // id; anything else is an Invalid Request, reported with a null id.
    let id_valid = request.id.as_ref().is_none_or(|id| id.is_string() || id.is_number() || id.is_null());
    if request.jsonrpc != "2.0" || !id_valid {
      return Some(JsonRpcResponse::error(None, -32600, "Invalid Request: expected jsonrpc \"2.0\" and a string, number, or null id".to_string()));
    }

    debug!("Received method: {}", request.method);

    // Notifications (requests without an id) get no response, per JSON-RPC 2.0.
    let is_notification = !has_id_key;

    let response = match request.method.as_str() {
      "initialize" => Some(self.handle_initialize(request)),
      "ping" => Some(JsonRpcResponse::success(request.id, json!({}))),
      "notifications/initialized" => {
        self.initialized = true;
        info!("MCP client initialized");
        None
      },
      "tools/list" => Some(self.handle_tools_list(request)),
      "tools/call" => Some(self.handle_tool_call(request).await),
      _ => {
        if is_notification {
          debug!("Ignoring unknown notification: {}", request.method);
          None
        } else {
          Some(JsonRpcResponse::error(request.id, -32601, format!("Method not found: {}", request.method)))
        }
      },
    };
    // A notification still executes its method; only the response is omitted.
    if is_notification { None } else { response }
  }

  fn handle_initialize(&self, request: JsonRpcRequest) -> JsonRpcResponse {
    // Negotiate the protocol version: echo the client's version when we
    // support it; otherwise return our preferred version so the client can
    // decide whether to continue (per the MCP spec).
    let client_version = request.params.as_ref().and_then(|p| p.get("protocolVersion")).and_then(|v| v.as_str());

    let protocol_version = match client_version {
      Some(v) if SUPPORTED_PROTOCOL_VERSIONS.contains(&v) => v,
      Some(v) => {
        warn!("Client requested unsupported protocol version '{}'; responding with '{}'", v, DEFAULT_PROTOCOL_VERSION);
        DEFAULT_PROTOCOL_VERSION
      },
      None => DEFAULT_PROTOCOL_VERSION,
    };

    let result = InitializeResult { protocol_version: protocol_version.to_string(), capabilities: ServerCapabilities { tools: ToolCapabilities { list_changed: false } }, server_info: ServerInfo { name: SERVER_NAME.to_string(), version: env!("CARGO_PKG_VERSION").to_string() } };

    match serde_json::to_value(result) {
      Ok(value) => JsonRpcResponse::success(request.id, value),
      Err(e) => JsonRpcResponse::error(request.id, -32603, format!("Failed to serialize initialize result: {}", e)),
    }
  }

  fn handle_tools_list(&self, request: JsonRpcRequest) -> JsonRpcResponse {
    let result = TOOLS_LIST_JSON.get_or_init(|| {
      let tools = tools::get_all_tools();
      serde_json::to_value(ToolsListResult { tools }).unwrap_or_else(|_| serde_json::json!({ "tools": [] }))
    });

    JsonRpcResponse::success(request.id, result.clone())
  }

  async fn handle_tool_call(&self, request: JsonRpcRequest) -> JsonRpcResponse {
    let params = match request.params {
      Some(p) => p,
      None => {
        return JsonRpcResponse::error(request.id, -32602, "Missing params".to_string());
      },
    };

    let tool_request: ToolCallRequest = match serde_json::from_value(params) {
      Ok(req) => req,
      Err(e) => {
        return JsonRpcResponse::error(request.id, -32602, format!("Invalid params: {}", e));
      },
    };

    info!("Tool call: {}", tool_request.name);

    // An unknown tool name is an invalid-params error at the protocol level;
    // isError tool results are reserved for tools that exist but fail.
    if !tools::get_all_tools().iter().any(|t| t.name == tool_request.name) {
      return JsonRpcResponse::error(request.id, -32602, format!("Unknown tool: {}", tool_request.name));
    }

    let result = tools::execute_tool(&tool_request.name, tool_request.arguments, &self.client).await;

    match result {
      Ok(content) => {
        let tool_result = ToolCallResult { content, is_error: Some(false) };
        match serde_json::to_value(tool_result) {
          Ok(value) => JsonRpcResponse::success(request.id, value),
          Err(e) => JsonRpcResponse::error(request.id, -32603, format!("Failed to serialize tool result: {}", e)),
        }
      },
      Err(e) => {
        warn!("Tool {} failed: {}", tool_request.name, e);
        let tool_result = ToolCallResult { content: vec![ToolContent { content_type: "text".to_string(), text: format!("Error: {}", e) }], is_error: Some(true) };
        match serde_json::to_value(tool_result) {
          Ok(value) => JsonRpcResponse::success(request.id, value),
          Err(e2) => JsonRpcResponse::error(request.id, -32603, format!("Failed to serialize tool error: {}", e2)),
        }
      },
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[tokio::test]
  async fn single_request_still_works() {
    let mut server = McpServer::new();
    let resp = server.handle_request(r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#).await.unwrap();
    assert_eq!(resp["id"], 1);
    assert!(resp["result"]["tools"].is_array());
  }

  #[tokio::test]
  async fn batch_requests_return_correlated_responses() {
    let mut server = McpServer::new();
    let batch = r#"[{"jsonrpc":"2.0","id":1,"method":"tools/list"},{"jsonrpc":"2.0","id":2,"method":"tools/list"}]"#;
    let resp = server.handle_request(batch).await.unwrap();
    let arr = resp.as_array().expect("batch responses must be an array");
    assert_eq!(arr.len(), 2);
    assert_eq!(arr[0]["id"], 1);
    assert_eq!(arr[1]["id"], 2);
  }

  #[tokio::test]
  async fn batch_notifications_produce_no_results() {
    let mut server = McpServer::new();
    // Only notifications -> no response at all.
    let batch = r#"[{"jsonrpc":"2.0","method":"notifications/initialized"}]"#;
    assert!(server.handle_request(batch).await.is_none());
    // Mixed batch -> only the request gets a response.
    let batch = r#"[{"jsonrpc":"2.0","method":"notifications/initialized"},{"jsonrpc":"2.0","id":7,"method":"tools/list"}]"#;
    let resp = server.handle_request(batch).await.unwrap();
    let arr = resp.as_array().unwrap();
    assert_eq!(arr.len(), 1);
    assert_eq!(arr[0]["id"], 7);
    // A known method without an id is a notification too — still no response.
    let batch = r#"[{"jsonrpc":"2.0","method":"tools/list"},{"jsonrpc":"2.0","id":7,"method":"tools/list"}]"#;
    let resp = server.handle_request(batch).await.unwrap();
    let arr = resp.as_array().unwrap();
    assert_eq!(arr.len(), 1);
    assert_eq!(arr[0]["id"], 7);
  }

  #[tokio::test]
  async fn non_object_batch_member_is_invalid_request() {
    let mut server = McpServer::new();
    // serde would otherwise accept the positional array as a request.
    let batch = r#"[["2.0",7,"tools/list",null]]"#;
    let resp = server.handle_request(batch).await.unwrap();
    let arr = resp.as_array().unwrap();
    assert_eq!(arr[0]["error"]["code"], -32600);
  }

  #[tokio::test]
  async fn empty_batch_is_invalid_request() {
    let mut server = McpServer::new();
    let resp = server.handle_request("[]").await.unwrap();
    assert_eq!(resp["error"]["code"], -32600);
  }

  #[tokio::test]
  async fn oversized_batch_is_rejected_before_dispatch() {
    let mut server = McpServer::new();
    // Notifications-only batches count too: dispatching a flood of them is
    // work a single 16 MiB frame should not be able to request.
    let members = std::iter::repeat_n(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#, MAX_BATCH_MEMBERS + 1).collect::<Vec<_>>().join(",");
    let resp = server.handle_request(&format!("[{}]", members)).await.unwrap();
    assert_eq!(resp["error"]["code"], -32600);
  }

  #[tokio::test]
  async fn malformed_line_is_parse_error() {
    let mut server = McpServer::new();
    let resp = server.handle_request("{not json").await.unwrap();
    assert_eq!(resp["error"]["code"], -32700);
  }
}
