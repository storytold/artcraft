use serde::Serialize;

use crate::requests::api::mesh::meshy_v7p1_common::MeshyV7p1Options;

#[derive(Clone, Debug, Serialize)]
pub struct MeshyV7p1TextToMeshRequest {
  pub prompt: String,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub mode: Option<MeshyV7p1Mode>,
  #[serde(flatten)]
  pub options: MeshyV7p1Options,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MeshyV7p1Mode {
  Preview,
  Full,
}
