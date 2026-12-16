//! The ArtCraft prompt record for an image request sent to another provider (Midjourney, fal),
//! created first so the results can be attributed to it.

use artcraft_api_defs::prompts::create_prompt::CreatePromptRequest;
use enums::common::generation::common_aspect_ratio::CommonAspectRatio as EnumsAspectRatio;
use enums::common::generation::common_generation_mode::CommonGenerationMode;
use enums::common::generation::common_model_type::CommonModelType;
use enums::common::generation::common_resolution::CommonResolution as EnumsResolution;
use enums::common::generation_provider::GenerationProvider;

use crate::api::router_aspect_ratio::RouterAspectRatio;
use crate::api::router_image_model::RouterImageModel;
use crate::api::router_provider::RouterProvider;
use crate::api::router_resolution::RouterResolution;
use crate::generate::generate_image::generate_image_request_builder::GenerateImageRequestBuilder;

pub fn router_image_request_to_artcraft_prompt(
  request: &GenerateImageRequestBuilder,
) -> CreatePromptRequest {
  CreatePromptRequest {
    uuid_idempotency_token: uuid::Uuid::new_v4().to_string(),
    positive_prompt: request.prompt.clone(),
    negative_prompt: None,
    model_type: image_model_to_common_model_type(request.model),
    generation_provider: Some(provider_to_generation_provider(request.provider)),
    maybe_generation_mode: Some(determine_image_generation_mode(request)),
    maybe_aspect_ratio: request.aspect_ratio.map(router_aspect_ratio_to_enums),
    maybe_resolution: request.resolution.map(router_resolution_to_enums),
    maybe_batch_count: request.image_batch_count.map(|n| n.min(255) as u8),
    maybe_generate_audio: None,
    maybe_duration_seconds: None,
  }
}

// ── Converters ──

fn determine_image_generation_mode(request: &GenerateImageRequestBuilder) -> CommonGenerationMode {
  if request.image_inputs.is_some() {
    CommonGenerationMode::Edit
  } else {
    CommonGenerationMode::Text
  }
}

fn image_model_to_common_model_type(model: RouterImageModel) -> Option<CommonModelType> {
  match model {
    RouterImageModel::Flux1Dev => Some(CommonModelType::Flux1Dev),
    RouterImageModel::Flux1Schnell => Some(CommonModelType::Flux1Schnell),
    RouterImageModel::FluxPro11 => Some(CommonModelType::FluxPro11),
    RouterImageModel::FluxPro11Ultra => Some(CommonModelType::FluxPro11Ultra),
    RouterImageModel::GptImage1 => Some(CommonModelType::GptImage1),
    RouterImageModel::GptImage1p5 => Some(CommonModelType::GptImage1p5),
    RouterImageModel::GptImage2 => Some(CommonModelType::GptImage2),
    RouterImageModel::GptImage2p5Flare => Some(CommonModelType::GptImage2p5Flare),
    RouterImageModel::GptImage2p5Sunburst => Some(CommonModelType::GptImage2p5Sunburst),
    RouterImageModel::GptImage2p6Flare => Some(CommonModelType::GptImage2p6Flare),
    RouterImageModel::GptImage2p6Sunburst => Some(CommonModelType::GptImage2p6Sunburst),
    RouterImageModel::Flux3p1Image => Some(CommonModelType::Flux3p1Image),
    RouterImageModel::NanoBanana => Some(CommonModelType::NanoBanana),
    RouterImageModel::NanoBanana2 => Some(CommonModelType::NanoBanana2),
    RouterImageModel::NanoBanana2p1 => Some(CommonModelType::NanoBanana2p1),
    RouterImageModel::NanoBanana3 => Some(CommonModelType::NanoBanana3),
    RouterImageModel::NanoBananaPro => Some(CommonModelType::NanoBananaPro),
    RouterImageModel::Seedream4 => Some(CommonModelType::Seedream4),
    RouterImageModel::Seedream4p5 => Some(CommonModelType::Seedream4p5),
    RouterImageModel::Seedream5Lite => Some(CommonModelType::Seedream5Lite),
    RouterImageModel::Seedream5p5 => Some(CommonModelType::Seedream5p5),
    RouterImageModel::Seedream5p0Pro => Some(CommonModelType::Seedream5p0Pro),
    RouterImageModel::Seedream5p0ProUltra => Some(CommonModelType::Seedream5p0ProUltra),
    RouterImageModel::QwenEdit2511Angles => Some(CommonModelType::QwenEdit2511Angles),
    RouterImageModel::Flux2LoraAngles => Some(CommonModelType::Flux2LoraAngles),
    RouterImageModel::GrokImagineImage => Some(CommonModelType::GrokImagineImage),
    RouterImageModel::GrokImagineImageQuality => Some(CommonModelType::GrokImagineImageQuality),
    RouterImageModel::Midjourney7 => Some(CommonModelType::Midjourney7),
    RouterImageModel::Midjourney7Niji => Some(CommonModelType::Midjourney7Niji),
    RouterImageModel::Midjourney8 => Some(CommonModelType::Midjourney8),
  }
}

fn provider_to_generation_provider(provider: RouterProvider) -> GenerationProvider {
  match provider {
    RouterProvider::Artcraft => GenerationProvider::Artcraft,
    RouterProvider::Midjourney => GenerationProvider::Midjourney,
    RouterProvider::Fal => GenerationProvider::Fal,
    // Unused providers -> ArtCraft
    RouterProvider::KinoviWeb => GenerationProvider::Artcraft ,
    RouterProvider::GmiCloud => GenerationProvider::Artcraft,
    RouterProvider::GrokApi => GenerationProvider::Artcraft,
    RouterProvider::WorldLabs => GenerationProvider::Artcraft,
  }
}

fn router_aspect_ratio_to_enums(ar: RouterAspectRatio) -> EnumsAspectRatio {
  match ar {
    RouterAspectRatio::Auto => EnumsAspectRatio::Auto,
    RouterAspectRatio::Square => EnumsAspectRatio::Square,
    RouterAspectRatio::WideThreeByTwo => EnumsAspectRatio::WideThreeByTwo,
    RouterAspectRatio::WideFourByThree => EnumsAspectRatio::WideFourByThree,
    RouterAspectRatio::WideFiveByFour => EnumsAspectRatio::WideFiveByFour,
    RouterAspectRatio::WideSixteenByNine => EnumsAspectRatio::WideSixteenByNine,
    RouterAspectRatio::WideTwentyOneByNine => EnumsAspectRatio::WideTwentyOneByNine,
    RouterAspectRatio::TallTwoByThree => EnumsAspectRatio::TallTwoByThree,
    RouterAspectRatio::TallThreeByFour => EnumsAspectRatio::TallThreeByFour,
    RouterAspectRatio::TallFourByFive => EnumsAspectRatio::TallFourByFive,
    RouterAspectRatio::TallNineBySixteen => EnumsAspectRatio::TallNineBySixteen,
    RouterAspectRatio::TallNineByTwentyOne => EnumsAspectRatio::TallNineByTwentyOne,
    RouterAspectRatio::Wide => EnumsAspectRatio::Wide,
    RouterAspectRatio::Tall => EnumsAspectRatio::Tall,
    RouterAspectRatio::Auto2k => EnumsAspectRatio::Auto2k,
    RouterAspectRatio::Auto3k => EnumsAspectRatio::Auto3k,
    RouterAspectRatio::Auto4k => EnumsAspectRatio::Auto4k,
    RouterAspectRatio::SquareHd => EnumsAspectRatio::SquareHd,
  }
}

fn router_resolution_to_enums(res: RouterResolution) -> EnumsResolution {
  match res {
    RouterResolution::OneK => EnumsResolution::OneK,
    RouterResolution::TwoK => EnumsResolution::TwoK,
    RouterResolution::ThreeK => EnumsResolution::ThreeK,
    RouterResolution::FourK => EnumsResolution::FourK,
    RouterResolution::HalfK => EnumsResolution::HalfK,
    RouterResolution::FourEightyP => EnumsResolution::FourEightyP,
    RouterResolution::SevenTwentyP => EnumsResolution::SevenTwentyP,
    RouterResolution::TenEightyP => EnumsResolution::TenEightyP,
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::client::request_mismatch_mitigation_strategy::RequestMismatchMitigationStrategy;

  fn base_builder() -> GenerateImageRequestBuilder {
    GenerateImageRequestBuilder {
      model: RouterImageModel::NanoBananaPro,
      provider: RouterProvider::Fal,
      prompt: Some("a cat in space".to_string()),
      image_inputs: None,
      resolution: None,
      aspect_ratio: None,
      quality: None,
      image_batch_count: None,
      horizontal_angle: None,
      vertical_angle: None,
      zoom: None,
      request_mismatch_mitigation_strategy: RequestMismatchMitigationStrategy::ErrorOut,
      generation_mode_mismatch_strategy: None,
      idempotency_token: None,
    }
  }

  #[test]
  fn basic_conversion() {
    let builder = base_builder();
    let prompt = router_image_request_to_artcraft_prompt(&builder);
    assert_eq!(prompt.positive_prompt.as_deref(), Some("a cat in space"));
    assert_eq!(prompt.model_type, Some(CommonModelType::NanoBananaPro));
    assert_eq!(prompt.generation_provider, Some(GenerationProvider::Fal));
    assert_eq!(prompt.maybe_generation_mode, Some(CommonGenerationMode::Text));
    assert!(prompt.negative_prompt.is_none());
    assert!(prompt.maybe_aspect_ratio.is_none());
    assert!(prompt.maybe_resolution.is_none());
    assert!(prompt.maybe_batch_count.is_none());
    assert!(!prompt.uuid_idempotency_token.is_empty());
  }

  #[test]
  fn text_mode_when_no_images() {
    let builder = base_builder();
    let prompt = router_image_request_to_artcraft_prompt(&builder);
    assert_eq!(prompt.maybe_generation_mode, Some(CommonGenerationMode::Text));
  }

  #[test]
  fn edit_mode_when_images_present() {
    use crate::api::image_list_ref::ImageListRef;
    let builder = GenerateImageRequestBuilder {
      image_inputs: Some(ImageListRef::Urls(vec!["https://example.com/img.jpg".to_string()])),
      ..base_builder()
    };
    let prompt = router_image_request_to_artcraft_prompt(&builder);
    assert_eq!(prompt.maybe_generation_mode, Some(CommonGenerationMode::Edit));
  }

  #[test]
  fn with_aspect_ratio_and_resolution() {
    let builder = GenerateImageRequestBuilder {
      aspect_ratio: Some(RouterAspectRatio::WideSixteenByNine),
      resolution: Some(RouterResolution::TwoK),
      image_batch_count: Some(3),
      ..base_builder()
    };
    let prompt = router_image_request_to_artcraft_prompt(&builder);
    assert_eq!(prompt.maybe_aspect_ratio, Some(EnumsAspectRatio::WideSixteenByNine));
    assert_eq!(prompt.maybe_resolution, Some(EnumsResolution::TwoK));
    assert_eq!(prompt.maybe_batch_count, Some(3));
  }

  #[test]
  fn no_prompt() {
    let builder = GenerateImageRequestBuilder {
      prompt: None,
      ..base_builder()
    };
    let prompt = router_image_request_to_artcraft_prompt(&builder);
    assert!(prompt.positive_prompt.is_none());
  }

  #[test]
  fn all_image_models_map() {
    let models = [
      (RouterImageModel::Flux1Dev, CommonModelType::Flux1Dev),
      (RouterImageModel::Flux1Schnell, CommonModelType::Flux1Schnell),
      (RouterImageModel::NanoBananaPro, CommonModelType::NanoBananaPro),
      (RouterImageModel::GptImage1, CommonModelType::GptImage1),
      (RouterImageModel::Seedream4, CommonModelType::Seedream4),
    ];
    for (router_model, expected) in models {
      let builder = GenerateImageRequestBuilder { model: router_model, ..base_builder() };
      let prompt = router_image_request_to_artcraft_prompt(&builder);
      assert_eq!(prompt.model_type, Some(expected));
    }
  }

  #[test]
  fn provider_mapping() {
    let builder = GenerateImageRequestBuilder { provider: RouterProvider::Artcraft, ..base_builder() };
    let prompt = router_image_request_to_artcraft_prompt(&builder);
    assert_eq!(prompt.generation_provider, Some(GenerationProvider::Artcraft));
  }
}
