use serde::Serialize;

use crate::requests::api::mesh::meshy_v7p1_common::MeshyV7p1Options;

#[derive(Clone, Debug, Serialize)]
pub struct MeshyV7p1ImageToMeshRequest {
  pub image_url: String,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub should_texture: Option<bool>,
  #[serde(flatten)]
  pub options: MeshyV7p1Options,
}
