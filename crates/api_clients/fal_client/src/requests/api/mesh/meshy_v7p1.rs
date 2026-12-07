use serde::{Deserialize, Serialize};

use crate::error::fal_error_plus::FalErrorPlus;
use crate::requests::traits::fal_endpoint_trait::FalEndpoint;
use crate::requests::traits::fal_request_cost_calculator_trait::FalRequestCostCalculator;

const BASE_COST_IN_CENTS: u64 = 80;
const TEXTURE_COST_IN_CENTS: u64 = 40;

#[derive(Clone, Debug, Serialize)]
pub struct MeshyV7p1TextToMeshRequest {
  pub prompt: String,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub mode: Option<MeshyV7p1Mode>,
  #[serde(flatten)]
  pub options: MeshyV7p1Options,
}

#[derive(Clone, Debug, Serialize)]
pub struct MeshyV7p1ImageToMeshRequest {
  pub image_url: String,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub should_texture: Option<bool>,
  #[serde(flatten)]
  pub options: MeshyV7p1Options,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct MeshyV7p1Options {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub topology: Option<MeshyV7p1Topology>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub target_polycount: Option<u32>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub enable_pbr: Option<bool>,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MeshyV7p1Mode {
  Preview,
  Full,
}

#[derive(Copy, Clone, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MeshyV7p1Topology {
  Triangle,
  Quad,
}

#[derive(Deserialize)]
pub struct MeshyV7p1Output {}

impl FalEndpoint for MeshyV7p1TextToMeshRequest {
  const ENDPOINT: &str = "fal-ai/meshy/v7.1/text-to-3d";
  type RawRequest = Self;
  type RawResponse = MeshyV7p1Output;

  fn to_raw_request(&self) -> Result<Self::RawRequest, FalErrorPlus> {
    Ok(self.clone())
  }
}

impl FalEndpoint for MeshyV7p1ImageToMeshRequest {
  const ENDPOINT: &str = "fal-ai/meshy/v7.1/image-to-3d";
  type RawRequest = Self;
  type RawResponse = MeshyV7p1Output;

  fn to_raw_request(&self) -> Result<Self::RawRequest, FalErrorPlus> {
    Ok(self.clone())
  }
}

impl FalRequestCostCalculator for MeshyV7p1TextToMeshRequest {
  fn calculate_cost_in_cents(&self) -> u64 {
    cost_in_cents(self.mode != Some(MeshyV7p1Mode::Preview))
  }
}

impl FalRequestCostCalculator for MeshyV7p1ImageToMeshRequest {
  fn calculate_cost_in_cents(&self) -> u64 {
    cost_in_cents(self.should_texture.unwrap_or(true))
  }
}

fn cost_in_cents(textured: bool) -> u64 {
  BASE_COST_IN_CENTS + if textured { TEXTURE_COST_IN_CENTS } else { 0 }
}
