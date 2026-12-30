use enums::common::generation::common_mesh_output_type::CommonMeshOutputType;
use fal_client::requests::api::mesh::meshy_v7p1_common::cost_in_cents;

use crate::generate::generate_mesh::mesh_generation_cost_estimate::MeshGenerationCostEstimate;

use super::request::ArtcraftMeshyV7p1RequestState;

impl ArtcraftMeshyV7p1RequestState {
  pub fn estimate_cost(&self) -> MeshGenerationCostEstimate {
    let textured = self.request.mesh_output_type != Some(CommonMeshOutputType::Geometry)
      && self.request.enable_texture != Some(false);
    let cents = cost_in_cents(textured);
    MeshGenerationCostEstimate {
      cost_in_credits: Some(cents),
      cost_in_usd_cents: Some(cents),
      is_free: false,
      is_unlimited: false,
      is_rate_limited: false,
      has_watermark: false,
      failures_are_refunded: None,
    }
  }
}
