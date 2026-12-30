use fal_client::requests::traits::fal_request_cost_calculator_trait::FalRequestCostCalculator;

use crate::generate::generate_mesh::mesh_generation_cost_estimate::MeshGenerationCostEstimate;
use crate::generate::generate_mesh::providers::fal::hunyuan3d_3::cost::fal_mesh_cost_estimate;

use super::request::FalMeshyV7p1RequestState;

impl FalMeshyV7p1RequestState {
  pub fn estimate_cost(&self) -> MeshGenerationCostEstimate {
    let cents = match self {
      Self::Text(request) => request.calculate_cost_in_cents(),
      Self::Image(request) => request.calculate_cost_in_cents(),
    };
    fal_mesh_cost_estimate(cents)
  }
}
