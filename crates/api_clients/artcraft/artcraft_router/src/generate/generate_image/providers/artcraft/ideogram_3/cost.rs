use enums::common::generation::common_quality::CommonQuality as CommonQualityEnum;

use crate::generate::generate_image::image_generation_cost_estimate::ImageGenerationCostEstimate;
use crate::generate::generate_image::providers::artcraft::ideogram_3::request::ArtcraftIdeogram3RequestState;

/// Cost state for Ideogram 3 (text in image, character reference).
///
/// Ideogram bills per output image and the price does not move with the aspect ratio, so the only
/// input is the quality tier and the batch size. Cents are the maker's own per-image rates: 3¢ turbo,
/// 6¢ balanced, 9¢ quality, defaulting to balanced the way the Ideogram API does.
///
/// Rounded up to whole cents per image, then multiplied by the batch, so a one-image request at any
/// tier cannot round to zero.
#[derive(Clone, Debug)]
pub struct ArtcraftIdeogram3CostState {
  pub quality: Option<CommonQualityEnum>,
  pub num_images: u16,
}

impl ArtcraftIdeogram3CostState {
  pub fn from_request(request: &ArtcraftIdeogram3RequestState) -> Self {
    Self { quality: request.request.quality, num_images: request.request.image_batch_count.unwrap_or(1) }
  }

  pub fn estimate_cost(&self) -> ImageGenerationCostEstimate {
    let cost_in_usd_cents = cents_per_image(clamp_to_supported_quality(self.quality)) * u64::from(self.num_images);
    ImageGenerationCostEstimate { cost_in_credits: Some(cost_in_usd_cents), cost_in_usd_cents: Some(cost_in_usd_cents), is_free: false, is_unlimited: false, is_rate_limited: false, has_watermark: false, failures_are_refunded: None }
  }
}

/// Ideogram 3 has three tiers and no other knob; anything higher or automatic prices as balanced.
fn clamp_to_supported_quality(quality: Option<CommonQualityEnum>) -> CommonQualityEnum {
  match quality {
    Some(CommonQualityEnum::Low) => CommonQualityEnum::Low,
    Some(CommonQualityEnum::High) | Some(CommonQualityEnum::XHigh) | Some(CommonQualityEnum::Max) => CommonQualityEnum::High,
    Some(CommonQualityEnum::Medium) | Some(CommonQualityEnum::Auto) | None => CommonQualityEnum::Medium,
  }
}

fn cents_per_image(quality: CommonQualityEnum) -> u64 {
  match quality {
    CommonQualityEnum::Low => 3,
    CommonQualityEnum::High => 9,
    // Clamped above.
    CommonQualityEnum::Medium | CommonQualityEnum::Auto | CommonQualityEnum::XHigh | CommonQualityEnum::Max => 6,
  }
}
