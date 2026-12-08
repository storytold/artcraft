use artcraft_api_defs::omni_gen::cost_and_generate_requests::omni_gen_image_cost_and_generate_request::OmniGenImageCostAndGenerateRequest;
use enums::common::generation::common_image_model::CommonImageModel;

use crate::api::image_list_ref::ImageListRef;
use crate::api::router_aspect_ratio::RouterAspectRatio;
use crate::api::router_resolution::RouterResolution;
use crate::client::router_artcraft_client::RouterArtcraftClient;
use crate::errors::artcraft_router_error::ArtcraftRouterError;
use crate::generate::generate_image::generate_image_request_builder::GenerateImageRequestBuilder;
use crate::generate::generate_image::generate_image_response::GenerateImageResponse;
use crate::generate::generate_image::image_generation_cost_estimate::ImageGenerationCostEstimate;
use crate::generate::generate_image::image_generation_draft_or_request::ImageGenerationDraftOrRequest;
use crate::generate::generate_image::image_generation_request::ImageGenerationRequest;
use crate::generate::generate_image::providers::artcraft::build_common::build_artcraft_omni_image_request;
use crate::generate::generate_image::providers::artcraft::request_common::send_artcraft_omni_image_request;

pub const MAX_REFERENCE_IMAGES: usize = 14;

#[derive(Clone, Debug)]
pub struct ArtcraftNanoBanana3Request {
  request: OmniGenImageCostAndGenerateRequest,
  settings: NanoBanana3Settings,
}

/// Supported Replicate inputs and the retail quote for one image.
#[derive(Clone, Debug)]
pub struct NanoBanana3Settings {
  pub resolution: &'static str,
  pub aspect_ratio: &'static str,
  supplier_hundredths_of_cent: u64,
}

pub fn build_artcraft_nano_banana_3(
  builder: GenerateImageRequestBuilder,
) -> Result<ImageGenerationDraftOrRequest, ArtcraftRouterError> {
  let settings = NanoBanana3Settings::from_builder(&builder)?;
  let request = build_artcraft_omni_image_request(builder, CommonImageModel::NanoBanana3)?;
  Ok(ImageGenerationDraftOrRequest::Request(
    ImageGenerationRequest::ArtcraftNanoBanana3(ArtcraftNanoBanana3Request { request, settings }),
  ))
}

impl ArtcraftNanoBanana3Request {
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

impl NanoBanana3Settings {
  pub fn from_builder(builder: &GenerateImageRequestBuilder) -> Result<Self, ArtcraftRouterError> {
    if builder.image_batch_count.unwrap_or(1) != 1 {
      return Err(invalid("Nano Banana 3 produces one image per request"));
    }
    let input_count = match &builder.image_inputs {
      Some(ImageListRef::MediaFileTokens(tokens)) => tokens.len(),
      Some(ImageListRef::Urls(urls)) => urls.len(),
      None => 0,
    };
    if input_count > MAX_REFERENCE_IMAGES {
      return Err(invalid("Nano Banana 3 accepts up to 14 reference images"));
    }
    // Replicate's listed USD prices are $0.0336, $0.0504, and $0.1134.
    // https://replicate.com/google/nano-banana-3
    let (resolution, supplier_hundredths_of_cent) = match builder.resolution {
      None | Some(RouterResolution::OneK) => ("1K", 336),
      Some(RouterResolution::TwoK) => ("2K", 504),
      Some(RouterResolution::FourK) => ("4K", 1134),
      _ => return Err(invalid("Nano Banana 3 supports 1K, 2K, and 4K")),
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
      _ => return Err(invalid("Unsupported aspect ratio for Nano Banana 3")),
    };
    Ok(Self { resolution, aspect_ratio, supplier_hundredths_of_cent })
  }

  pub fn retail_credits(&self) -> u64 {
    (self.supplier_hundredths_of_cent * 115).div_ceil(10_000)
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
  fn nano_banana_3_quotes_each_published_price_with_the_standard_markup() {
    for (resolution, credits) in [
      (RouterResolution::OneK, 4),
      (RouterResolution::TwoK, 6),
      (RouterResolution::FourK, 14),
    ] {
      let settings = NanoBanana3Settings::from_builder(&GenerateImageRequestBuilder {
        resolution: Some(resolution),
        ..base_nano_banana_2_image_request()
      }).unwrap();
      assert_eq!(settings.retail_credits(), credits);
    }
  }

  #[test]
  fn nano_banana_3_settings_reject_batch_counts_that_cannot_be_fulfilled() {
    let request = GenerateImageRequestBuilder { image_batch_count: Some(2), ..base_nano_banana_2_image_request() };
    assert!(NanoBanana3Settings::from_builder(&request).is_err());
  }
}
