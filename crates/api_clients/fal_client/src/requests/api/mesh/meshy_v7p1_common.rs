use serde::Serialize;

const BASE_COST_IN_CENTS: u64 = 80;
const TEXTURE_COST_IN_CENTS: u64 = 40;

#[derive(Clone, Debug, Default, Serialize)]
pub struct MeshyV7p1Options {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub topology: Option<MeshyV7p1Topology>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub target_polycount: Option<u32>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub enable_pbr: Option<bool>,
}

#[derive(Copy, Clone, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MeshyV7p1Topology {
  Triangle,
  Quad,
}

pub fn cost_in_cents(textured: bool) -> u64 {
  BASE_COST_IN_CENTS + if textured { TEXTURE_COST_IN_CENTS } else { 0 }
}
