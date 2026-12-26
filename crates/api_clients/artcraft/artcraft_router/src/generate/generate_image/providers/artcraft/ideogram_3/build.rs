use enums::common::generation::common_image_model::CommonImageModel as CommonImageModelEnum;

use crate::errors::artcraft_router_error::ArtcraftRouterError;
use crate::generate::generate_image::generate_image_request_builder::GenerateImageRequestBuilder;
use crate::generate::generate_image::image_generation_draft_or_request::ImageGenerationDraftOrRequest;
use crate::generate::generate_image::image_generation_request::ImageGenerationRequest;
use crate::generate::generate_image::providers::artcraft::build_common::build_artcraft_omni_image_request;
use crate::generate::generate_image::providers::artcraft::ideogram_3::request::ArtcraftIdeogram3RequestState;

pub fn build_artcraft_ideogram_3(builder: GenerateImageRequestBuilder) -> Result<ImageGenerationDraftOrRequest, ArtcraftRouterError> {
  let request = build_artcraft_omni_image_request(builder, CommonImageModelEnum::Ideogram3)?;
  Ok(ImageGenerationDraftOrRequest::Request(ImageGenerationRequest::ArtcraftIdeogram3(ArtcraftIdeogram3RequestState { request })))
}

#[cfg(test)]
mod tests {
  use super::*;

  use artcraft_api_defs::omni_gen::cost_and_generate_requests::omni_gen_image_cost_and_generate_request::OmniGenImageCostAndGenerateRequest;
  use enums::common::generation::common_aspect_ratio::CommonAspectRatio as CommonAspectRatioEnum;
  use enums::common::generation::common_quality::CommonQuality as CommonQualityEnum;
  use enums::common::generation::common_resolution::CommonResolution as CommonResolutionEnum;

  use crate::api::router_aspect_ratio::RouterAspectRatio;
  use crate::api::router_image_model::RouterImageModel;
  use crate::api::router_provider::RouterProvider;
  use crate::api::router_quality::RouterQuality;
  use crate::api::router_resolution::RouterResolution;
  use crate::errors::client_error::ClientError;
  use crate::generate::generate_image::providers::artcraft::ideogram_3::cost::ArtcraftIdeogram3CostState;
  use crate::client::request_mismatch_mitigation_strategy::RequestMismatchMitigationStrategy;

  #[test]
  fn request_is_built_for_ideogram_3() {
    let request = unwrap_request(GenerateImageRequestBuilder { prompt: Some("a poster that says OPEN".to_string()), aspect_ratio: Some(RouterAspectRatio::WideSixteenByNine), resolution: Some(RouterResolution::TwoK), quality: Some(RouterQuality::Medium), image_batch_count: Some(2), ..base_builder() }.build2());

    assert_eq!(request.model, Some(RouterImageModel::Ideogram3));
    assert_eq!(request.prompt.as_deref(), Some("a poster that says OPEN"));
    assert_eq!(request.aspect_ratio, Some(CommonAspectRatioEnum::WideSixteenByNine));
    assert_eq!(request.image_batch_count, Some(2));
  }

  #[test]
  fn batch_count_is_validated() {
    assert!(matches!(GenerateImageRequestBuilder { image_batch_count: Some(0), ..base_builder() }.build2(), Err(ArtcraftRouterError::Client(ClientError::UserRequestedZeroGenerations))));
    let request = unwrap_request(GenerateImageRequestBuilder { image_batch_count: Some(5), request_mismatch_mitigation_strategy: RequestMismatchMitigationStrategy::PayLessDowngrade, ..base_builder() }.build2());
    assert_eq!(request.image_batch_count, Some(4));
  }

  #[test]
  fn cost_is_per_image_and_does_not_move_with_the_aspect_ratio() {
    let state = ArtcraftIdeogram3CostState { quality: Some(CommonQualityEnum::Low), num_images: 3 };
    assert_eq!(state.estimate_cost().cost_in_usd_cents, Some(9));

    let square = ArtcraftIdeogram3CostState { quality: Some(CommonQualityEnum::High), num_images: 1 };
    assert_eq!(square.estimate_cost().cost_in_usd_cents, Some(9));
  }

  #[test]
  fn an_unset_or_automatic_quality_prices_as_balanced() {
    for quality in [None, Some(CommonQualityEnum::Auto), Some(CommonQualityEnum::Medium)] {
      let state = ArtcraftIdeogram3CostState { quality, num_images: 1 };
      assert_eq!(state.estimate_cost().cost_in_usd_cents, Some(6));
    }
  }

  fn base_builder() -> GenerateImageRequestBuilder {
    GenerateImageRequestBuilder { model: RouterImageModel::Ideogram3, provider: RouterProvider::Artcraft, prompt: Some("a cat in space".to_string()), image_inputs: None, resolution: None, aspect_ratio: None, quality: None, image_batch_count: None, horizontal_angle: None, vertical_angle: None, zoom: None, request_mismatch_mitigation_strategy: RequestMismatchMitigationStrategy::ErrorOut, generation_mode_mismatch_strategy: None, idempotency_token: None }
  }

  fn unwrap_request(result: Result<ImageGenerationDraftOrRequest, ArtcraftRouterError>) -> OmniGenImageCostAndGenerateRequest {
    let ImageGenerationDraftOrRequest::Request(ImageGenerationRequest::ArtcraftIdeogram3(state)) = result.expect("build should succeed") else {
      panic!("expected Artcraft Ideogram 3 request")
    };
    state.request
  }
}
