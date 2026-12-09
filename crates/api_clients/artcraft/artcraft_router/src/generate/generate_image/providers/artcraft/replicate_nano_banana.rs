use artcraft_api_defs::omni_gen::cost_and_generate_requests::omni_gen_image_cost_and_generate_request::OmniGenImageCostAndGenerateRequest;
use enums::common::generation::common_image_model::CommonImageModel;

use crate::api::image_list_ref::ImageListRef;
use crate::api::router_aspect_ratio::RouterAspectRatio;
use crate::api::router_image_model::RouterImageModel;
use crate::api::router_resolution::RouterResolution;
use crate::client::router_artcraft_client::RouterArtcraftClient;
use crate::errors::artcraft_router_error::ArtcraftRouterError;
use crate::errors::client_error::ClientError;
use crate::generate::generate_image::generate_image_request_builder::GenerateImageRequestBuilder;
use crate::generate::generate_image::generate_image_response::GenerateImageResponse;
use crate::generate::generate_image::image_generation_cost_estimate::ImageGenerationCostEstimate;
use crate::generate::generate_image::image_generation_draft_or_request::ImageGenerationDraftOrRequest;
use crate::generate::generate_image::image_generation_request::ImageGenerationRequest;
use crate::generate::generate_image::providers::artcraft::build_common::build_artcraft_omni_image_request;
use crate::generate::generate_image::providers::artcraft::request_common::send_artcraft_omni_image_request;

pub const MAX_REFERENCE_IMAGES: usize = 14;
const NANO_BANANA_3_GROSS_MARGIN_PERCENT: u64 = 5;

#[derive(Clone, Debug)]
pub struct ArtcraftReplicateNanoBananaRequest {
  request: OmniGenImageCostAndGenerateRequest,
  settings: ReplicateNanoBananaSettings,
}

#[derive(Clone, Debug)]
pub struct ReplicateNanoBananaSettings {
  pub resolution: &'static str,
  pub aspect_ratio: &'static str,
  model: RouterImageModel,
  supplier_hundredths_of_cent: u64,
}

pub fn build_artcraft_replicate_nano_banana(
  builder: GenerateImageRequestBuilder,
) -> Result<ImageGenerationDraftOrRequest, ArtcraftRouterError> {
  let model = match builder.model {
    RouterImageModel::NanoBanana2p1 => CommonImageModel::NanoBanana2p1,
    RouterImageModel::NanoBanana3 => CommonImageModel::NanoBanana3,
    model => return Err(ArtcraftRouterError::UnsupportedModel(format!("{model:?}"))),
  };
  if matches!(&builder.image_inputs, Some(ImageListRef::Urls(urls)) if !urls.is_empty()) {
    return Err(ClientError::ArtcraftOnlySupportsMediaTokens.into());
  }
  let settings = ReplicateNanoBananaSettings::from_builder(&builder)?;
  let request = build_artcraft_omni_image_request(builder, model)?;
  Ok(ImageGenerationDraftOrRequest::Request(
    ImageGenerationRequest::ArtcraftReplicateNanoBanana(ArtcraftReplicateNanoBananaRequest { request, settings }),
  ))
}

impl ArtcraftReplicateNanoBananaRequest {
  pub fn estimate_cost(&self) -> ImageGenerationCostEstimate {
    let credits = self.settings.retail_credits();
    ImageGenerationCostEstimate {
      cost_in_credits: Some(credits),
      cost_in_usd_cents: Some(credits),
      is_free: false,
      is_unlimited: false,
      is_rate_limited: false,
      has_watermark: false,
      failures_are_refunded: Some(true),
    }
  }

  pub async fn send(&self, client: &RouterArtcraftClient) -> Result<GenerateImageResponse, ArtcraftRouterError> {
    send_artcraft_omni_image_request(&self.request, client).await
  }
}

impl ReplicateNanoBananaSettings {
  pub fn from_builder(builder: &GenerateImageRequestBuilder) -> Result<Self, ArtcraftRouterError> {
    if builder.image_batch_count.unwrap_or(1) != 1 {
      return Err(invalid("These Nano Banana models produce one image per request"));
    }
    let input_count = match &builder.image_inputs {
      Some(ImageListRef::MediaFileTokens(tokens)) => tokens.len(),
      Some(ImageListRef::Urls(urls)) => urls.len(),
      None => 0,
    };
    if input_count > MAX_REFERENCE_IMAGES {
      return Err(invalid("These Nano Banana models accept up to 14 reference images"));
    }
    // Both Replicate models charge the same rates in hundredths of a US cent.
    let (resolution, supplier_hundredths_of_cent) = match builder.resolution {
      None | Some(RouterResolution::OneK) => ("1K", 336),
      Some(RouterResolution::TwoK) => ("2K", 504),
      Some(RouterResolution::FourK) => ("4K", 1134),
      _ => return Err(invalid("These Nano Banana models support 1K, 2K, and 4K")),
    };
    let aspect_ratio = match builder.aspect_ratio {
      None | Some(RouterAspectRatio::Auto) if input_count > 0 => "match_input_image",
      None | Some(RouterAspectRatio::Auto | RouterAspectRatio::Square | RouterAspectRatio::SquareHd) => "1:1",
      Some(RouterAspectRatio::WideThreeByTwo) => "3:2",
      Some(RouterAspectRatio::TallTwoByThree) => "2:3",
      Some(RouterAspectRatio::WideFourByThree) => "4:3",
      Some(RouterAspectRatio::TallThreeByFour) => "3:4",
      Some(RouterAspectRatio::WideFiveByFour) => "5:4",
      Some(RouterAspectRatio::TallFourByFive) => "4:5",
      Some(RouterAspectRatio::Wide | RouterAspectRatio::WideSixteenByNine) => "16:9",
      Some(RouterAspectRatio::Tall | RouterAspectRatio::TallNineBySixteen) => "9:16",
      Some(RouterAspectRatio::WideTwentyOneByNine) => "21:9",
      _ => return Err(invalid("Unsupported aspect ratio for this Nano Banana model")),
    };
    Ok(Self { resolution, aspect_ratio, model: builder.model, supplier_hundredths_of_cent })
  }

  pub fn retail_credits(&self) -> u64 {
    match self.model {
      RouterImageModel::NanoBanana3 => self.supplier_hundredths_of_cent.div_ceil(100 - NANO_BANANA_3_GROSS_MARGIN_PERCENT),
      _ => (self.supplier_hundredths_of_cent * 115).div_ceil(10_000),
    }
  }
}

fn invalid(message: &str) -> ArtcraftRouterError {
  ArtcraftRouterError::InvalidInput(message.to_owned())
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::test_helpers::base_nano_banana_2_image_request;

  #[test]
  fn catalog_aspect_ratios_match_replicate_and_reference_limits() {
    use tokens::tokens::media_files::MediaFileToken;

    let mut builder = GenerateImageRequestBuilder {
      model: RouterImageModel::NanoBanana3,
      image_inputs: Some(ImageListRef::MediaFileTokens(vec![MediaFileToken::generate(); MAX_REFERENCE_IMAGES])),
      ..base_nano_banana_2_image_request()
    };
    for (ratio, expected) in [
      (RouterAspectRatio::Auto, "match_input_image"),
      (RouterAspectRatio::WideThreeByTwo, "3:2"),
      (RouterAspectRatio::TallTwoByThree, "2:3"),
      (RouterAspectRatio::WideFourByThree, "4:3"),
      (RouterAspectRatio::TallThreeByFour, "3:4"),
      (RouterAspectRatio::WideFiveByFour, "5:4"),
      (RouterAspectRatio::TallFourByFive, "4:5"),
      (RouterAspectRatio::Wide, "16:9"),
      (RouterAspectRatio::Tall, "9:16"),
      (RouterAspectRatio::WideTwentyOneByNine, "21:9"),
    ] {
      builder.aspect_ratio = Some(ratio);
      assert_eq!(ReplicateNanoBananaSettings::from_builder(&builder).unwrap().aspect_ratio, expected);
    }
    builder.aspect_ratio = Some(RouterAspectRatio::Auto);
    builder.resolution = Some(RouterResolution::HalfK);
    assert!(matches!(builder.clone().build2(), Err(ArtcraftRouterError::InvalidInput(_))));
    builder.resolution = None;
    builder.image_inputs = Some(ImageListRef::MediaFileTokens(vec![MediaFileToken::generate(); MAX_REFERENCE_IMAGES + 1]));
    assert!(matches!(builder.clone().build2(), Err(ArtcraftRouterError::InvalidInput(_))));
    builder.image_inputs = Some(ImageListRef::Urls(vec!["https://example.com/reference.png".into()]));
    assert!(matches!(builder.build2(), Err(ArtcraftRouterError::Client(ClientError::ArtcraftOnlySupportsMediaTokens))));
  }

  #[test]
  fn both_replicate_models_quote_their_per_resolution_price() {
    for (model, four_k_credits) in [(RouterImageModel::NanoBanana2p1, 14), (RouterImageModel::NanoBanana3, 12)] {
      for (resolution, credits) in [
        (RouterResolution::OneK, 4),
        (RouterResolution::TwoK, 6),
        (RouterResolution::FourK, four_k_credits),
      ] {
        let builder = GenerateImageRequestBuilder {
          model,
          resolution: Some(resolution),
          ..base_nano_banana_2_image_request()
        };
        assert_eq!(
          builder.build2().unwrap().estimate_cost().unwrap().cost_in_credits,
          Some(credits)
        );
      }
    }
  }

  #[test]
  fn replicate_nano_banana_rejects_multiple_outputs() {
    let request = GenerateImageRequestBuilder { image_batch_count: Some(2), ..base_nano_banana_2_image_request() };
    assert!(ReplicateNanoBananaSettings::from_builder(&request).is_err());
  }
}
