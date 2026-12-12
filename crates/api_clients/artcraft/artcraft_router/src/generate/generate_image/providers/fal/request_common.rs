use std::sync::Arc;

use artcraft_api_defs::omni_gen::cost_and_generate_requests::omni_gen_image_cost_and_generate_request::OmniGenImageCostAndGenerateRequest;
use serde_json::Value;

use crate::api::router_provider::RouterProvider;
use crate::client::router_client::RouterClient;
use crate::errors::artcraft_router_error::ArtcraftRouterError;
use crate::generate::generate_image::generate_image_response::{FalImageResponsePayload, GenerateImageResponse};
use crate::generate::generate_image::image_generation_cost_estimate::ImageGenerationCostEstimate;
use crate::generate::generate_image::providers::artcraft::request_common::send_artcraft_omni_image_request;

#[derive(Clone, Debug)]
pub struct FalImageRequest {
  pub(crate) cost_cents: u64,
  pub(crate) request: Request,
}

#[derive(Clone, Debug)]
pub(crate) enum Request {
  Artcraft(OmniGenImageCostAndGenerateRequest),
  Fal { endpoint: &'static str, payload: Value },
}

impl FalImageRequest {
  pub fn provider(&self) -> RouterProvider {
    match self.request {
      Request::Artcraft(_) => RouterProvider::Artcraft,
      Request::Fal { .. } => RouterProvider::Fal,
    }
  }

  pub fn estimate_cost(&self) -> ImageGenerationCostEstimate {
    ImageGenerationCostEstimate { cost_in_credits: Some(self.cost_cents), cost_in_usd_cents: Some(self.cost_cents), is_free: false, is_unlimited: false, is_rate_limited: false, has_watermark: false, failures_are_refunded: None }
  }

  pub async fn send(&self, client: &RouterClient) -> Result<GenerateImageResponse, ArtcraftRouterError> {
    match &self.request {
      Request::Artcraft(request) => send_artcraft_omni_image_request(request, client.get_artcraft_client_ref()?).await,
      Request::Fal { endpoint, payload } => {
        let response = client.get_fal_client_ref()?.submit(endpoint, payload).await?;
        Ok(GenerateImageResponse::Fal(FalImageResponsePayload { request_id: response.request_id, gateway_request_id: response.gateway_request_id, maybe_status_url: response.status_url, maybe_response_url: response.response_url, maybe_outbound_request: Some(Arc::new(payload.clone())) }))
      },
    }
  }
}
