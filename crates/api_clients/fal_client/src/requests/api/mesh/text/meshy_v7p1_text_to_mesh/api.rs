use serde_json::Value;

use crate::error::fal_error_plus::FalErrorPlus;
use crate::requests::traits::fal_endpoint_trait::FalEndpoint;

pub use super::raw_request::{MeshyV7p1Mode, MeshyV7p1TextToMeshRequest};

impl FalEndpoint for MeshyV7p1TextToMeshRequest {
  const ENDPOINT: &str = "fal-ai/meshy/v7.1/text-to-3d";
  type RawRequest = Self;
  type RawResponse = Value;

  fn to_raw_request(&self) -> Result<Self::RawRequest, FalErrorPlus> {
    Ok(self.clone())
  }
}
