use fal_client::creds::fal_api_key::FalApiKey;
use fal_client::error::fal_error_plus::FalErrorPlus;
use fal_client::requests::core_api::fal_request::FalRequest;
use serde_json::Value;

pub(crate) struct FalSubmission {
  pub request_id: Option<String>,
  pub gateway_request_id: Option<String>,
  pub status_url: Option<String>,
  pub response_url: Option<String>,
}

/// A unified Fal client. The caller picks the dispatch mode:
///
///   - `Some(webhook_url)` → endpoints will use Fal's webhook flow.
///   - `None` → endpoints will use the queue/polling flow (where available).
///
/// Some endpoints are webhook-only (their fal_client wrapper lives under the
/// `requests_old::webhook::*` namespace and has no `api::` queue variant). Those
/// will return `ClientError::WebhookUrlRequired` when constructed with `None`.
pub struct RouterFalClient {
  pub(crate) api_key: FalApiKey,
  pub(crate) webhook_url: Option<String>,
}

impl RouterFalClient {
  /// Build a client for webhook dispatch.
  pub fn new_with_webhook(api_key: FalApiKey, webhook_url: String) -> Self {
    Self { api_key, webhook_url: Some(webhook_url) }
  }

  /// Build a client for queue/polling dispatch (no webhook URL).
  pub fn new_polling_only(api_key: FalApiKey) -> Self {
    Self { api_key, webhook_url: None }
  }

  pub fn new_polling_only_from_raw_key(api_key: &str) -> Self {
    Self::new_polling_only(FalApiKey::from_str(api_key))
  }

  pub(crate) async fn submit(
    &self,
    endpoint: &'static str,
    payload: &Value,
  ) -> Result<FalSubmission, FalErrorPlus> {
    let request = FalRequest::<_, Value>::new(endpoint, payload)
      .with_api_key(self.api_key.0.clone());
    if let Some(webhook_url) = &self.webhook_url {
      let response = request.queue_webhook(webhook_url.as_str()).await?;
      Ok(FalSubmission {
        request_id: response.request_id,
        gateway_request_id: response.gateway_request_id,
        status_url: None,
        response_url: None,
      })
    } else {
      let response = request.queue_request().await?;
      Ok(FalSubmission {
        request_id: Some(response.request_id),
        gateway_request_id: None,
        status_url: Some(response.status_url),
        response_url: Some(response.response_url),
      })
    }
  }
}
