use std::sync::Arc;

use artcraft_api_defs::omni_gen::cost_and_generate_requests::omni_gen_image_cost_and_generate_request::OmniGenImageCostAndGenerateRequest;
use enums::common::generation::common_image_model::CommonImageModel;
use serde_json::{json, Value};

use crate::api::image_list_ref::ImageListRef;
use crate::api::router_aspect_ratio::RouterAspectRatio;
use crate::api::router_image_model::RouterImageModel;
use crate::api::router_provider::RouterProvider;
use crate::api::router_quality::RouterQuality;
use crate::api::router_resolution::RouterResolution;
use crate::client::router_client::RouterClient;
use crate::errors::artcraft_router_error::ArtcraftRouterError;
use crate::errors::client_error::ClientError;
use crate::generate::generate_image::generate_image_request_builder::GenerateImageRequestBuilder;
use crate::generate::generate_image::generate_image_response::{FalImageResponsePayload, GenerateImageResponse};
use crate::generate::generate_image::image_generation_cost_estimate::ImageGenerationCostEstimate;
use crate::generate::generate_image::image_generation_draft_or_request::ImageGenerationDraftOrRequest;
use crate::generate::generate_image::image_generation_request::ImageGenerationRequest;
use crate::generate::generate_image::providers::artcraft::build_common::{build_artcraft_omni_image_request, max_batch_count, plan_batch_count_with_max};
use crate::generate::generate_image::providers::artcraft::request_common::send_artcraft_omni_image_request;

// Retail multipliers in basis points. Round up per output image.
const GPT_IMAGE_RETAIL_BASIS_POINTS: u64 = 10_500;
const SEEDREAM_RETAIL_BASIS_POINTS: u64 = 11_500;

#[derive(Clone, Debug)]
pub struct GptImage2p6OrSeedream5p5Request {
  cost_cents: u64,
  request: Request,
}

#[derive(Clone, Debug)]
enum Request {
  Artcraft(OmniGenImageCostAndGenerateRequest),
  Fal { endpoint: &'static str, payload: Value },
}

pub fn build_gpt_image_2p6_or_seedream_5p5(builder: GenerateImageRequestBuilder) -> Result<ImageGenerationDraftOrRequest, ArtcraftRouterError> {
  let (model, generation_endpoint, edit_endpoint, reference_limit) = match builder.model {
    RouterImageModel::GptImage2p6Flare => (CommonImageModel::GptImage2p6Flare, "openai/gpt-image-2.6/flare/text-to-image", "openai/gpt-image-2.6/flare/edit", 16),
    RouterImageModel::GptImage2p6Sunburst => (CommonImageModel::GptImage2p6Sunburst, "openai/gpt-image-2.6/sunburst/text-to-image", "openai/gpt-image-2.6/sunburst/edit", 16),
    RouterImageModel::Seedream5p5 => (CommonImageModel::Seedream5p5, "bytedance/seedream/v5.5/text-to-image", "bytedance/seedream/v5.5/edit", 10),
    model => return Err(ArtcraftRouterError::UnsupportedModel(format!("{model:?}"))),
  };
  let reference_count = match &builder.image_inputs {
    Some(ImageListRef::MediaFileTokens(tokens)) => tokens.len(),
    Some(ImageListRef::Urls(urls)) => urls.len(),
    None => 0,
  };
  if reference_count > reference_limit {
    return Err(ArtcraftRouterError::InvalidInput(format!("This model accepts at most {reference_limit} reference images")));
  }
  let count = plan_batch_count_with_max(builder.image_batch_count, builder.request_mismatch_mitigation_strategy, max_batch_count(model))?;
  let prompt = builder.prompt.as_deref().unwrap_or_default();
  if prompt.chars().take(32_001).count() > 32_000 {
    return Err(ArtcraftRouterError::InvalidInput("Prompt exceeds 32000 characters".into()));
  }

  let seedream = model == CommonImageModel::Seedream5p5;
  validate_image_size(&builder, seedream)?;

  let (mut payload, cost_cents) = if seedream { plan_seedream(&builder, count, reference_count) } else { plan_gpt_image(&builder, count, reference_count) };

  let request = if matches!(builder.provider, RouterProvider::Artcraft) {
    if matches!(&builder.image_inputs, Some(ImageListRef::Urls(urls)) if !urls.is_empty()) {
      return Err(ClientError::ArtcraftOnlySupportsMediaTokens.into());
    }
    Request::Artcraft(build_artcraft_omni_image_request(builder, model)?)
  } else {
    if prompt.trim().is_empty() {
      return Err(ArtcraftRouterError::InvalidInput("An image prompt is required".into()));
    }
    payload["prompt"] = json!(prompt);
    let endpoint = match &builder.image_inputs {
      Some(ImageListRef::Urls(urls)) if !urls.is_empty() => {
        payload["image_urls"] = json!(urls);
        edit_endpoint
      },
      Some(ImageListRef::MediaFileTokens(tokens)) if !tokens.is_empty() => {
        return Err(ClientError::FalOnlySupportsUrls.into());
      },
      _ => generation_endpoint,
    };
    Request::Fal { endpoint, payload }
  };

  Ok(ImageGenerationDraftOrRequest::Request(ImageGenerationRequest::GptImage2p6OrSeedream5p5(GptImage2p6OrSeedream5p5Request { cost_cents, request })))
}

impl GptImage2p6OrSeedream5p5Request {
  pub fn provider(&self) -> RouterProvider {
    match self.request {
      Request::Artcraft(_) => RouterProvider::Artcraft,
      Request::Fal { .. } => RouterProvider::Fal,
    }
  }

  pub fn estimate_cost(&self) -> ImageGenerationCostEstimate {
    ImageGenerationCostEstimate { cost_in_credits: Some(self.cost_cents), cost_in_usd_cents: Some(self.cost_cents), is_free: false, is_unlimited: false, is_rate_limited: false, has_watermark: false, failures_are_refunded: None }
  }

  pub async fn send(&self, client: &RouterClient) -> Result<GenerateImageResponse, ArtcraftRouterError> {
    match &self.request {
      Request::Artcraft(request) => send_artcraft_omni_image_request(request, client.get_artcraft_client_ref()?).await,
      Request::Fal { endpoint, payload } => {
        let submitted = client.get_fal_client_ref()?.submit(endpoint, payload).await?;
        Ok(GenerateImageResponse::Fal(FalImageResponsePayload { request_id: submitted.request_id, gateway_request_id: submitted.gateway_request_id, maybe_status_url: submitted.status_url, maybe_response_url: submitted.response_url, maybe_outbound_request: Some(Arc::new(payload.clone())) }))
      },
    }
  }
}

fn validate_image_size(builder: &GenerateImageRequestBuilder, seedream: bool) -> Result<(), ArtcraftRouterError> {
  if let Some(ratio) = builder.aspect_ratio {
    if !matches!(ratio, RouterAspectRatio::Auto | RouterAspectRatio::Square | RouterAspectRatio::Wide | RouterAspectRatio::Tall | RouterAspectRatio::WideFourByThree | RouterAspectRatio::TallThreeByFour | RouterAspectRatio::WideSixteenByNine | RouterAspectRatio::TallNineBySixteen) {
      return Err(ArtcraftRouterError::InvalidInput(format!("Unsupported image aspect ratio: {ratio:?}")));
    }
  }
  match builder.resolution {
    None | Some(RouterResolution::OneK) => Ok(()),
    Some(RouterResolution::TwoK | RouterResolution::FourK) if seedream => Ok(()),
    Some(other) => Err(ArtcraftRouterError::InvalidInput(format!("Unsupported image resolution: {other:?}"))),
  }
}

fn plan_seedream(builder: &GenerateImageRequestBuilder, count: u16, references: usize) -> (Value, u64) {
  let resolution = builder.resolution.unwrap_or(RouterResolution::OneK);
  use RouterAspectRatio as Ratio;
  use RouterResolution as Res;
  let (width, height) = match (builder.aspect_ratio, resolution) {
    (Some(Ratio::Wide | Ratio::WideSixteenByNine), Res::FourK) => (3840, 2160),
    (Some(Ratio::Tall | Ratio::TallNineBySixteen), Res::FourK) => (2160, 3840),
    (Some(Ratio::WideFourByThree), Res::FourK) => (3312, 2480),
    (Some(Ratio::TallThreeByFour), Res::FourK) => (2480, 3312),
    (_, Res::FourK) => (2880, 2880),
    (Some(Ratio::Wide | Ratio::WideSixteenByNine), Res::TwoK) => (2560, 1440),
    (Some(Ratio::Tall | Ratio::TallNineBySixteen), Res::TwoK) => (1440, 2560),
    (Some(Ratio::WideFourByThree), Res::TwoK) => (2304, 1728),
    (Some(Ratio::TallThreeByFour), Res::TwoK) => (1728, 2304),
    (_, Res::TwoK) => (2048, 2048),
    (Some(Ratio::Wide | Ratio::WideSixteenByNine), _) => (1280, 720),
    (Some(Ratio::Tall | Ratio::TallNineBySixteen), _) => (720, 1280),
    (Some(Ratio::WideFourByThree), _) => (1280, 960),
    (Some(Ratio::TallThreeByFour), _) => (960, 1280),
    _ => (1024, 1024),
  };
  // Fal charges by the actual pixel area, with identical output rates
  // for text and editing. Editing charges for every reference per output.
  // https://fal.ai/models/bytedance/seedream/v5.5/edit/llms.txt
  // https://fal.ai/models/bytedance/seedream/v5.5/text-to-image/llms.txt
  let output_price = match width * height {
    ..=2_601_123 => 300,
    ..=4_624_220 => 525,
    _ => 1185,
  };
  let per_image = output_price + 120 * references as u64;
  let payload = json!({
    "image_size": { "width": width, "height": height },
    "num_images": count,
    "output_format": "png",
  });
  (payload, price_image_batch(builder.provider, per_image, count, SEEDREAM_RETAIL_BASIS_POINTS))
}

fn plan_gpt_image(builder: &GenerateImageRequestBuilder, count: u16, references: usize) -> (Value, u64) {
  // Canonical dimensions and per-output estimates in hundredths of a cent,
  // rounded up from https://fal.ai/models/openai/gpt-image-2.6/flare/edit.
  // Use explicit dimensions and low reasoning
  // to keep the quoted workload predictable.
  let (width, height, rates) = match builder.aspect_ratio {
    Some(RouterAspectRatio::WideFourByThree) => (1024, 768, [169, 298, 362, 642, 1445]),
    Some(RouterAspectRatio::TallThreeByFour) => (768, 1024, [169, 298, 362, 642, 1445]),
    Some(RouterAspectRatio::Wide | RouterAspectRatio::WideSixteenByNine) => (1920, 1072, [186, 314, 395, 702, 1578]),
    Some(RouterAspectRatio::Tall | RouterAspectRatio::TallNineBySixteen) => (1072, 1920, [186, 314, 395, 702, 1578]),
    _ => (1024, 1024, [247, 435, 527, 937, 2108]),
  };
  let (quality, tier) = match builder.quality {
    Some(RouterQuality::Low) => ("low", 0),
    Some(RouterQuality::Medium) => ("medium", 1),
    Some(RouterQuality::XHigh) => ("xhigh", 3),
    Some(RouterQuality::Max) => ("max", 4),
    _ => ("high", 2),
  };
  // Use the 2.5 estimate of 1,000 tokens per reference and a fixed 1¢
  // text and reasoning allowance per output. The quote stays the same
  // when a client estimates before the prompt is available.
  let per_image = rates[tier] + 80 * references as u64 + 100;
  let payload = json!({
    "image_size": { "width": width, "height": height },
    "num_images": count,
    "output_format": "png",
    "quality": quality,
    "reasoning_effort": "low",
  });
  (payload, price_image_batch(builder.provider, per_image, count, GPT_IMAGE_RETAIL_BASIS_POINTS))
}

fn price_image_batch(provider: RouterProvider, hundredths_per_image: u64, count: u16, retail_basis_points: u64) -> u64 {
  if matches!(provider, RouterProvider::Artcraft) {
    (hundredths_per_image * retail_basis_points).div_ceil(1_000_000) * u64::from(count)
  } else {
    (hundredths_per_image * u64::from(count)).div_ceil(100)
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::client::request_mismatch_mitigation_strategy::RequestMismatchMitigationStrategy;
  use tokens::tokens::media_files::MediaFileToken;

  #[test]
  fn gpt_image_preserves_ratio_and_quality_in_the_quote_and_payload() {
    use RouterAspectRatio as Ratio;
    use RouterQuality as Quality;

    for (ratio, width, height) in [
      (Ratio::WideFourByThree, 1024, 768),
      (Ratio::TallThreeByFour, 768, 1024),
      (Ratio::WideSixteenByNine, 1920, 1072),
      (Ratio::TallNineBySixteen, 1072, 1920),
    ] {
      let mut previous_cost = 0;
      for (quality, label) in [(Quality::Low, "low"), (Quality::Medium, "medium"), (Quality::Max, "max")] {
        let result = request(GenerateImageRequestBuilder {
          aspect_ratio: Some(ratio),
          quality: Some(quality),
          ..builder(RouterImageModel::GptImage2p6Flare)
        });
        assert!(matches!(result.provider(), RouterProvider::Fal));
        let cost = result.estimate_cost().cost_in_credits.unwrap();
        assert!(cost > previous_cost);
        previous_cost = cost;
        let Request::Fal { payload, .. } = result.request else { panic!("expected Fal payload") };
        assert_eq!(payload["quality"], label);
        assert_eq!(payload["image_size"], json!({ "width": width, "height": height }));
      }
    }
  }

  #[test]
  fn seedream_respects_output_budget_across_landscape_and_portrait() {
    use RouterAspectRatio as Ratio;
    use RouterResolution as Res;

    for (resolution, expected_cost, dimensions) in [
      (Res::OneK, 3, [(1280, 720), (720, 1280), (1280, 960), (960, 1280), (1024, 1024)]),
      (Res::TwoK, 6, [(2560, 1440), (1440, 2560), (2304, 1728), (1728, 2304), (2048, 2048)]),
      (Res::FourK, 12, [(3840, 2160), (2160, 3840), (3312, 2480), (2480, 3312), (2880, 2880)]),
    ] {
      let ratios = [Ratio::WideSixteenByNine, Ratio::TallNineBySixteen, Ratio::WideFourByThree, Ratio::TallThreeByFour, Ratio::Square];
      for (ratio, (width, height)) in ratios.into_iter().zip(dimensions) {
        let result = request(GenerateImageRequestBuilder {
          resolution: Some(resolution),
          aspect_ratio: Some(ratio),
          ..builder(RouterImageModel::Seedream5p5)
        });
        assert_eq!(result.estimate_cost().cost_in_credits, Some(expected_cost));
        let Request::Fal { payload, .. } = result.request else { panic!("expected Fal payload") };
        assert_eq!(payload["image_size"], json!({ "width": width, "height": height }));
      }
    }
  }

  #[test]
  fn image_validation_rejects_options_only_the_other_provider_accepts() {
    let model = RouterImageModel::GptImage2p6Sunburst;
    for params in [
      GenerateImageRequestBuilder { prompt: Some(" ".into()), ..builder(model) },
      GenerateImageRequestBuilder { prompt: Some("é".repeat(32_001)), ..builder(model) },
      GenerateImageRequestBuilder { resolution: Some(RouterResolution::FourK), ..builder(model) },
      GenerateImageRequestBuilder { aspect_ratio: Some(RouterAspectRatio::WideTwentyOneByNine), ..builder(model) },
    ] {
      assert!(matches!(params.build2(), Err(ArtcraftRouterError::InvalidInput(_))));
    }

    let artcraft_urls = GenerateImageRequestBuilder {
      provider: RouterProvider::Artcraft,
      image_inputs: Some(ImageListRef::Urls(vec!["https://example.com/reference.png".into()])),
      ..builder(model)
    };
    assert!(matches!(artcraft_urls.build2(), Err(ArtcraftRouterError::Client(ClientError::ArtcraftOnlySupportsMediaTokens))));
    let fal_tokens = GenerateImageRequestBuilder {
      image_inputs: Some(ImageListRef::MediaFileTokens(vec![MediaFileToken::generate()])),
      ..builder(model)
    };
    assert!(matches!(fal_tokens.build2(), Err(ArtcraftRouterError::Client(ClientError::FalOnlySupportsUrls))));
  }

  #[test]
  fn image_models_select_their_own_text_and_edit_endpoints() {
    for (model, prefix) in [(RouterImageModel::GptImage2p6Flare, "openai/gpt-image-2.6/flare"), (RouterImageModel::GptImage2p6Sunburst, "openai/gpt-image-2.6/sunburst"), (RouterImageModel::Seedream5p5, "bytedance/seedream/v5.5")] {
      let text = request(builder(model));
      let Request::Fal { endpoint, payload } = text.request else {
        panic!("expected a Fal request")
      };
      assert_eq!(endpoint, format!("{prefix}/text-to-image"));
      assert!(payload.get("image_urls").is_none());

      let edit = request(GenerateImageRequestBuilder { image_inputs: Some(ImageListRef::Urls(vec!["https://example.com/input.png".into()])), ..builder(model) });
      let Request::Fal { endpoint, payload } = edit.request else {
        panic!("expected a Fal request")
      };
      assert_eq!(endpoint, format!("{prefix}/edit"));
      assert_eq!(payload["image_urls"][0], "https://example.com/input.png");
    }
  }

  #[test]
  fn seedream_edit_separates_retail_and_supplier_estimates() {
    let model = RouterImageModel::Seedream5p5;
    let mut params = GenerateImageRequestBuilder { resolution: Some(RouterResolution::TwoK), image_batch_count: Some(2), image_inputs: Some(ImageListRef::Urls(vec!["https://example.com/input.png".into()])), ..builder(model) };
    let fal = request(params.clone());
    let Request::Fal { payload, .. } = fal.request else {
      panic!("expected a Fal request")
    };
    assert_eq!(payload["image_size"], json!({ "width": 2048, "height": 2048 }));
    assert_eq!(payload["num_images"], 2);
    params.provider = RouterProvider::Artcraft;
    params.image_inputs = Some(ImageListRef::MediaFileTokens(vec![MediaFileToken::generate()]));
    let artcraft = request(params);
    // $0.0525 per output and $0.012 per reference per output.
    assert_eq!(fal.cost_cents, 13);
    assert_eq!(artcraft.cost_cents, 16);
  }

  #[test]
  fn seedream_text_uses_the_same_base_output_rate_as_editing() {
    let mut params = GenerateImageRequestBuilder {
      resolution: Some(RouterResolution::TwoK), image_batch_count: Some(2),
      ..builder(RouterImageModel::Seedream5p5)
    };
    assert_eq!(request(params.clone()).cost_cents, 11);
    params.provider = RouterProvider::Artcraft;
    assert_eq!(request(params).cost_cents, 14);
  }

  #[test]
  fn gpt_image_quote_applies_its_markup_consistently_with_or_without_a_prompt() {
    for model in [RouterImageModel::GptImage2p6Flare, RouterImageModel::GptImage2p6Sunburst] {
      for (quality, aspect_ratio, supplier_cents, retail_credits) in [
        (RouterQuality::Low, Some(RouterAspectRatio::Wide), 6, 8),
        (RouterQuality::High, None, 13, 14),
        (RouterQuality::XHigh, None, 21, 22),
      ] {
        let mut params = GenerateImageRequestBuilder {
          quality: Some(quality), aspect_ratio, image_batch_count: Some(2), ..builder(model)
        };
        assert_eq!(request(params.clone()).cost_cents, supplier_cents);
        params.provider = RouterProvider::Artcraft;
        assert_eq!(request(params.clone()).cost_cents, retail_credits);
        params.prompt = None;
        assert_eq!(request(params).cost_cents, retail_credits);
      }
    }
  }

  #[test]
  fn seedream_4k_canvas_ratios_use_the_same_dimensions_and_price_as_modern_ratios() {
    for (legacy, modern, width, height) in [
      (RouterAspectRatio::Wide, RouterAspectRatio::WideSixteenByNine, 3840, 2160),
      (RouterAspectRatio::Tall, RouterAspectRatio::TallNineBySixteen, 2160, 3840),
    ] {
      for ratio in [legacy, modern] {
        let mut params = GenerateImageRequestBuilder {
          aspect_ratio: Some(ratio),
          resolution: Some(RouterResolution::FourK),
          ..builder(RouterImageModel::Seedream5p5)
        };
        let result = request(params.clone());
        let Request::Fal { payload, .. } = result.request else {
          panic!("expected a Fal request")
        };
        assert_eq!(payload["image_size"], json!({ "width": width, "height": height }));
        assert_eq!(result.cost_cents, 12);

        params.provider = RouterProvider::Artcraft;
        assert_eq!(request(params).cost_cents, 14);
      }
    }
  }

  #[test]
  fn too_many_references_are_rejected_before_provider_submission() {
    let result = GenerateImageRequestBuilder { image_inputs: Some(ImageListRef::Urls(vec!["https://example.com/input.png".into(); 11])), ..builder(RouterImageModel::Seedream5p5) }.build2();
    assert!(matches!(result, Err(ArtcraftRouterError::InvalidInput(_))));
  }

  fn builder(model: RouterImageModel) -> GenerateImageRequestBuilder {
    GenerateImageRequestBuilder { model, provider: RouterProvider::Fal, prompt: Some("A cat in space".into()), image_inputs: None, resolution: None, aspect_ratio: None, quality: None, image_batch_count: None, horizontal_angle: None, vertical_angle: None, zoom: None, request_mismatch_mitigation_strategy: RequestMismatchMitigationStrategy::ErrorOut, generation_mode_mismatch_strategy: None, idempotency_token: None }
  }

  fn request(builder: GenerateImageRequestBuilder) -> GptImage2p6OrSeedream5p5Request {
    let ImageGenerationDraftOrRequest::Request(ImageGenerationRequest::GptImage2p6OrSeedream5p5(state)) = builder.build2().expect("build should succeed") else {
      panic!("expected a GPT Image 2.6 or Seedream 5.5 request")
    };
    state
  }
}
