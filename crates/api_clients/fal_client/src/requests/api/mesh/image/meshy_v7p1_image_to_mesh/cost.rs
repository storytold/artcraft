use crate::requests::traits::fal_request_cost_calculator_trait::FalRequestCostCalculator;

use crate::requests::api::mesh::meshy_v7p1_common::cost_in_cents;
use super::api::MeshyV7p1ImageToMeshRequest;

impl FalRequestCostCalculator for MeshyV7p1ImageToMeshRequest {
  fn calculate_cost_in_cents(&self) -> u64 {
    cost_in_cents(self.should_texture.unwrap_or(true))
  }
}
