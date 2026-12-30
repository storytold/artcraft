use enums::common::generation::common_mesh_model::CommonMeshModel;

use crate::errors::artcraft_router_error::ArtcraftRouterError;
use crate::generate::generate_mesh::generate_mesh_request_builder::GenerateMeshRequestBuilder;
use crate::generate::generate_mesh::mesh_generation_draft_or_request::MeshGenerationDraftOrRequest;
use crate::generate::generate_mesh::mesh_generation_request::MeshGenerationRequest;
use crate::generate::generate_mesh::providers::artcraft::build_common::build_artcraft_omni_mesh_request;
use crate::generate::generate_mesh::providers::fal::meshy_v7p1::build::validate_meshy_v7p1_options;

use super::request::ArtcraftMeshyV7p1RequestState;

pub fn build_artcraft_meshy_v7p1(builder: GenerateMeshRequestBuilder) -> Result<MeshGenerationDraftOrRequest, ArtcraftRouterError> {
  validate_meshy_v7p1_options(&builder)?;
  let request = build_artcraft_omni_mesh_request(builder, CommonMeshModel::MeshyV7p1)?;
  let state = ArtcraftMeshyV7p1RequestState { request };
  Ok(MeshGenerationDraftOrRequest::Request(MeshGenerationRequest::ArtcraftMeshyV7p1(state)))
}

#[cfg(test)]
mod tests {
  use enums::common::generation::common_mesh_quality::CommonMeshQuality;

  use crate::api::router_mesh_model::RouterMeshModel;
  use crate::api::router_provider::RouterProvider;
  use crate::client::request_mismatch_mitigation_strategy::RequestMismatchMitigationStrategy;
  use crate::errors::client_error::ClientError;

  use super::*;

  #[test]
  fn builds_hosted_meshy_v7p1_requests() {
    let builder = GenerateMeshRequestBuilder {
      model: RouterMeshModel::MeshyV7p1,
      provider: RouterProvider::Artcraft,
      prompt: Some("A ceramic vase".to_string()),
      ..Default::default()
    };
    let MeshGenerationDraftOrRequest::Request(MeshGenerationRequest::ArtcraftMeshyV7p1(state)) =
      builder.build2().unwrap() else {
        panic!("expected an Artcraft Meshy 7.1 request");
      };
    assert_eq!(state.request.model, Some(CommonMeshModel::MeshyV7p1));
    assert_eq!(state.request.prompt.as_deref(), Some("A ceramic vase"));
  }

  #[test]
  fn strict_requests_reject_unsupported_options_before_forwarding() {
    let builder = GenerateMeshRequestBuilder {
      prompt: Some("A ceramic vase".to_string()),
      texture_quality: Some(CommonMeshQuality::Detailed),
      request_mismatch_mitigation_strategy: RequestMismatchMitigationStrategy::ErrorOut,
      ..Default::default()
    };
    assert!(matches!(build_artcraft_meshy_v7p1(builder), Err(ArtcraftRouterError::Client(
      ClientError::ModelDoesNotSupportOption { field: "texture_quality", .. }
    ))));
  }
}
