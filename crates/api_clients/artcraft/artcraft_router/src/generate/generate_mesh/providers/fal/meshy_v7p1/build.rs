use enums::common::generation::common_mesh_output_type::CommonMeshOutputType;
use enums::common::generation::common_polygon_type::CommonPolygonType;
use fal_client::requests::api::mesh::image::meshy_v7p1_image_to_mesh::api::MeshyV7p1ImageToMeshRequest;
use fal_client::requests::api::mesh::meshy_v7p1_common::{MeshyV7p1Options, MeshyV7p1Topology};
use fal_client::requests::api::mesh::text::meshy_v7p1_text_to_mesh::api::{MeshyV7p1Mode, MeshyV7p1TextToMeshRequest};

use crate::errors::artcraft_router_error::ArtcraftRouterError;
use crate::generate::generate_mesh::generate_mesh_request_builder::GenerateMeshRequestBuilder;
use crate::generate::generate_mesh::mesh_generation_draft_or_request::MeshGenerationDraftOrRequest;
use crate::generate::generate_mesh::mesh_generation_request::MeshGenerationRequest;
use crate::generate::generate_mesh::providers::fal::resolve::{plan_face_count, plan_primary_image_url};
use crate::generate::generate_mesh::providers::reject_unsupported::{reject_unsupported_image_ref, reject_unsupported_option};

use super::request::FalMeshyV7p1RequestState;

pub fn build_fal_meshy_v7p1(
  mut builder: GenerateMeshRequestBuilder,
) -> Result<MeshGenerationDraftOrRequest, ArtcraftRouterError> {
  let strategy = builder.request_mismatch_mitigation_strategy;
  validate_meshy_v7p1_options(&builder)?;

  let image_url = plan_primary_image_url(builder.reference_images.take(), builder.front_image.take(), strategy)?;
  let geometry_only = builder.mesh_output_type == Some(CommonMeshOutputType::Geometry)
    || builder.enable_texture == Some(false);
  if geometry_only && builder.enable_pbr == Some(true) {
    reject_unsupported_option("enable_pbr", builder.enable_pbr.as_ref(), strategy)?;
  }
  let options = MeshyV7p1Options {
    topology: builder.polygon_type.map(|topology| match topology {
      CommonPolygonType::Triangle => MeshyV7p1Topology::Triangle,
      CommonPolygonType::Quad => MeshyV7p1Topology::Quad,
    }),
    target_polycount: plan_face_count(builder.face_count, strategy)?.map(|count| count.clamp(100, 300_000)),
    enable_pbr: if geometry_only { None } else { builder.enable_pbr },
  };

  let state = match image_url {
    Some(image_url) => {
      reject_unsupported_option("prompt", builder.prompt.as_ref(), strategy)?;
      FalMeshyV7p1RequestState::Image(MeshyV7p1ImageToMeshRequest {
        image_url,
        should_texture: geometry_only.then_some(false),
        options,
      })
    }
    None => {
      let prompt = builder.prompt.take().ok_or_else(|| {
        ArtcraftRouterError::InvalidInput("Meshy 7.1 requires an input image or a prompt".to_string())
      })?;
      FalMeshyV7p1RequestState::Text(MeshyV7p1TextToMeshRequest {
        prompt,
        mode: geometry_only.then_some(MeshyV7p1Mode::Preview),
        options,
      })
    }
  };
  Ok(MeshGenerationDraftOrRequest::Request(MeshGenerationRequest::FalMeshyV7p1(state)))
}

pub(crate) fn validate_meshy_v7p1_options(builder: &GenerateMeshRequestBuilder) -> Result<(), ArtcraftRouterError> {
  let strategy = builder.request_mismatch_mitigation_strategy;
  reject_unsupported_option("texture_quality", builder.texture_quality.as_ref(), strategy)?;
  reject_unsupported_option("geometry_quality", builder.geometry_quality.as_ref(), strategy)?;
  reject_unsupported_option("input_mesh", builder.input_mesh.as_ref(), strategy)?;
  reject_unsupported_image_ref("back_image", builder.back_image.as_ref(), strategy)?;
  reject_unsupported_image_ref("left_image", builder.left_image.as_ref(), strategy)?;
  reject_unsupported_image_ref("right_image", builder.right_image.as_ref(), strategy)?;
  if builder.mesh_output_type == Some(CommonMeshOutputType::LowPoly) {
    reject_unsupported_option("mesh_output_type", builder.mesh_output_type.as_ref(), strategy)?;
  }
  if let Some(count) = builder.face_count.filter(|count| !(100..=300_000).contains(count)) {
    reject_unsupported_option("face_count", Some(&count), strategy)?;
  }
  Ok(())
}

#[cfg(test)]
mod tests {
  use fal_client::requests::traits::fal_request_cost_calculator_trait::FalRequestCostCalculator;
  use serde_json::json;

  use super::*;
  use crate::api::image_list_ref::ImageListRef;
  use crate::api::router_mesh_model::RouterMeshModel;
  use crate::api::router_provider::RouterProvider;
  use crate::client::request_mismatch_mitigation_strategy::RequestMismatchMitigationStrategy;
  use crate::errors::client_error::ClientError;

  #[test]
  fn unversioned_meshy_uses_v7p1_text_preview_for_geometry() {
    let common = serde_json::from_str::<enums::common::generation::common_mesh_model::CommonMeshModel>(r#""meshy""#)
      .expect("parse Meshy shorthand");
    let model = serde_json::from_value(serde_json::to_value(common).unwrap()).unwrap();
    let builder = GenerateMeshRequestBuilder {
      model,
      prompt: Some("A ceramic vase".to_string()),
      mesh_output_type: Some(CommonMeshOutputType::Geometry),
      enable_pbr: Some(true),
      ..fal_meshy_builder()
    };
    let MeshGenerationDraftOrRequest::Request(MeshGenerationRequest::FalMeshyV7p1(
      FalMeshyV7p1RequestState::Text(request),
    )) = builder.build2().unwrap() else {
      panic!("expected a Meshy 7.1 text request");
    };
    assert_eq!(serde_json::to_value(&request).unwrap(), json!({
      "prompt": "A ceramic vase",
      "mode": "preview",
    }));
    assert!(request.calculate_cost_in_cents() < MeshyV7p1TextToMeshRequest {
      mode: None,
      ..request
    }.calculate_cost_in_cents());
  }

  #[test]
  fn v7p1_with_an_image_routes_to_image_endpoint() {
    let builder = GenerateMeshRequestBuilder {
      reference_images: Some(ImageListRef::Urls(vec!["https://example.com/vase.png".to_string()])),
      enable_texture: Some(false),
      polygon_type: Some(CommonPolygonType::Quad),
      face_count: Some(5_000),
      ..fal_meshy_builder()
    };
    let MeshGenerationDraftOrRequest::Request(MeshGenerationRequest::FalMeshyV7p1(
      FalMeshyV7p1RequestState::Image(request),
    )) = builder.build2().unwrap() else {
      panic!("expected a Meshy 7.1 image request");
    };
    assert_eq!(serde_json::to_value(request).unwrap(), json!({
      "image_url": "https://example.com/vase.png",
      "should_texture": false,
      "topology": "quad",
      "target_polycount": 5000,
    }));
  }

  #[test]
  fn out_of_range_face_counts_follow_mitigation_strategy() {
    for (count, bound) in [(99, 100), (u64::MAX, 300_000)] {
      let builder = GenerateMeshRequestBuilder {
        prompt: Some("A ceramic vase".to_string()),
        face_count: Some(count),
        request_mismatch_mitigation_strategy: RequestMismatchMitigationStrategy::PayLessDowngrade,
        ..fal_meshy_builder()
      };
      let MeshGenerationDraftOrRequest::Request(MeshGenerationRequest::FalMeshyV7p1(
        FalMeshyV7p1RequestState::Text(request),
      )) = builder.clone().build2().unwrap() else {
        panic!("expected a Meshy 7.1 text request");
      };
      assert_eq!(serde_json::to_value(request).unwrap()["target_polycount"], bound);
      let strict = GenerateMeshRequestBuilder {
        request_mismatch_mitigation_strategy: RequestMismatchMitigationStrategy::ErrorOut,
        ..builder
      };
      assert!(matches!(strict.build2(), Err(ArtcraftRouterError::Client(
        ClientError::ModelDoesNotSupportOption { field: "face_count", .. }
      ))));
    }
  }

  #[test]
  fn strict_low_poly_requires_existing_v6_model() {
    let builder = GenerateMeshRequestBuilder {
      mesh_output_type: Some(CommonMeshOutputType::LowPoly),
      prompt: Some("A ceramic vase".to_string()),
      request_mismatch_mitigation_strategy: RequestMismatchMitigationStrategy::ErrorOut,
      ..fal_meshy_builder()
    };
    assert!(matches!(builder.clone().build2(), Err(ArtcraftRouterError::Client(
      ClientError::ModelDoesNotSupportOption { field: "mesh_output_type", .. }
    ))));
    let v6 = GenerateMeshRequestBuilder { model: RouterMeshModel::MeshyV6, ..builder };
    assert!(matches!(v6.build2(), Ok(MeshGenerationDraftOrRequest::Request(
      MeshGenerationRequest::FalMeshyV6Text(_)
    ))));
  }

  #[test]
  fn strict_geometry_requests_reject_pbr_without_textures() {
    for (mesh_output_type, enable_texture) in [
      (Some(CommonMeshOutputType::Geometry), None),
      (None, Some(false)),
    ] {
      let builder = GenerateMeshRequestBuilder {
        prompt: Some("A ceramic vase".to_string()),
        mesh_output_type,
        enable_texture,
        enable_pbr: Some(true),
        request_mismatch_mitigation_strategy: RequestMismatchMitigationStrategy::ErrorOut,
        ..fal_meshy_builder()
      };
      assert!(matches!(builder.build2(), Err(ArtcraftRouterError::Client(
        ClientError::ModelDoesNotSupportOption { field: "enable_pbr", .. }
      ))));
    }
  }

  #[test]
  fn textured_requests_keep_pbr() {
    let builder = GenerateMeshRequestBuilder {
      prompt: Some("A ceramic vase".to_string()),
      enable_pbr: Some(true),
      request_mismatch_mitigation_strategy: RequestMismatchMitigationStrategy::ErrorOut,
      ..fal_meshy_builder()
    };
    let MeshGenerationDraftOrRequest::Request(MeshGenerationRequest::FalMeshyV7p1(
      FalMeshyV7p1RequestState::Text(request),
    )) = builder.build2().unwrap() else {
      panic!("expected a Meshy 7.1 text request");
    };
    assert_eq!(request.options.enable_pbr, Some(true));
  }

  fn fal_meshy_builder() -> GenerateMeshRequestBuilder {
    GenerateMeshRequestBuilder {
      model: RouterMeshModel::MeshyV7p1,
      provider: RouterProvider::Fal,
      ..Default::default()
    }
  }
}
