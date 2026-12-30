use crate::requests::traits::fal_request_cost_calculator_trait::FalRequestCostCalculator;

use crate::requests::api::mesh::meshy_v7p1_common::cost_in_cents;
use super::api::{MeshyV7p1Mode, MeshyV7p1TextToMeshRequest};

impl FalRequestCostCalculator for MeshyV7p1TextToMeshRequest {
  fn calculate_cost_in_cents(&self) -> u64 {
    cost_in_cents(self.mode != Some(MeshyV7p1Mode::Preview))
  }
}
