use std::sync::Arc;

use artcraft_api_defs::omni_gen::cost_and_generate_requests::omni_gen_video_cost_and_generate_request::OmniGenVideoCostAndGenerateRequest;
use enums::common::generation::common_video_model::CommonVideoModel;
use serde_json::{json, Value};

use crate::api::audio_list_ref::AudioListRef;
use crate::api::character_list_ref::CharacterListRef;
use crate::api::image_list_ref::ImageListRef;
use crate::api::image_ref::ImageRef;
use crate::api::router_aspect_ratio::RouterAspectRatio;
use crate::api::router_provider::RouterProvider;
use crate::api::router_resolution::RouterResolution;
use crate::api::video_list_ref::VideoListRef;
use crate::client::router_client::RouterClient;
use crate::errors::artcraft_router_error::ArtcraftRouterError;
use crate::errors::client_error::ClientError;
use crate::generate::generate_video::generate_video_request_builder::GenerateVideoRequestBuilder;
use crate::generate::generate_video::generate_video_response::{FalVideoResponsePayload, GenerateVideoResponse};
use crate::generate::generate_video::providers::artcraft::build_common::{build_artcraft_omni_video_request, SupportedResolutions, UltraWideSupport};
use crate::generate::generate_video::providers::artcraft::request_common::send_artcraft_omni_video_request;
use crate::generate::generate_video::video_generation_cost_estimate::VideoGenerationCostEstimate;
use crate::generate::generate_video::video_generation_draft_or_request::VideoGenerationDraftOrRequest;
use crate::generate::generate_video::video_generation_request::VideoGenerationRequest;

// Retail multiplier in basis points, applied to the supplier total in whole cents.
const KLING_RETAIL_BASIS_POINTS: u64 = 11_000;

#[derive(Clone, Debug)]
pub struct Kling4p0Request {
  cost_cents: u64,
  request: Request,
}

#[derive(Clone, Debug)]
enum Request {
  Artcraft(OmniGenVideoCostAndGenerateRequest),
  Fal { endpoint: &'static str, payload: Value },
}

pub fn build_kling_4p0(mut builder: GenerateVideoRequestBuilder) -> Result<VideoGenerationDraftOrRequest, ArtcraftRouterError> {
  if builder.video_batch_count.unwrap_or(1) != 1 {
    return Err(unsupported("video_batch_count", builder.video_batch_count.unwrap_or(1)));
  }
  if builder.end_frame.is_some() && builder.start_frame.is_none() {
    return Err(ArtcraftRouterError::InvalidInput("An ending frame requires a starting frame".into()));
  }
  validate_references(&builder)?;

  let duration = builder.duration_seconds.unwrap_or(5);
  if !(3..=30).contains(&duration) {
    return Err(unsupported("duration_seconds", duration));
  }
  // Fal Kling 4 base SDR rates in tenths of a cent per second.
  // https://fal.ai/models/kling/v4/text-to-video/llms.txt
  // https://fal.ai/models/kling/v4/image-to-video/llms.txt
  let (resolution, rate) = match builder.resolution {
    Some(RouterResolution::SevenTwentyP) => ("720p", 157),
    Some(RouterResolution::TenEightyP) | None => ("1080p", 235),
    Some(RouterResolution::FourK) => ("4k", 549),
    Some(other) => return Err(unsupported("resolution", format!("{other:?}"))),
  };
  let base_cost_cents = (rate * u64::from(duration)).div_ceil(10);
  let cost_cents = if matches!(builder.provider, RouterProvider::Artcraft) {
    (base_cost_cents * KLING_RETAIL_BASIS_POINTS).div_ceil(10_000)
  } else {
    base_cost_cents
  };
  let prompt = builder.prompt.as_deref().unwrap_or_default();
  if prompt.chars().take(26_001).count() > 26_000 {
    return Err(ArtcraftRouterError::InvalidInput("Prompt exceeds 26000 characters".into()));
  }
  let aspect_ratio = ratio(builder.aspect_ratio)?;

  let request = if matches!(builder.provider, RouterProvider::Artcraft) {
    // The shared Omni helper's duration window tops out at 15s.
    builder.duration_seconds = None;
    let mut request = build_artcraft_omni_video_request(builder, CommonVideoModel::Kling4p0, SupportedResolutions::FullWith4k, UltraWideSupport::Supported)?;
    request.duration_seconds = Some(duration);
    Request::Artcraft(request)
  } else {
    let mut payload = json!({ "resolution": resolution, "duration": duration });
    if !prompt.trim().is_empty() {
      payload["prompt"] = json!(prompt);
    }
    let endpoint = match &builder.start_frame {
      Some(ImageRef::Url(start_url)) => {
        payload["start_image_url"] = json!(start_url);
        match &builder.end_frame {
          Some(ImageRef::Url(end_url)) => payload["end_image_url"] = json!(end_url),
          Some(ImageRef::MediaFileToken(_)) => return Err(ClientError::FalOnlySupportsUrls.into()),
          None => {},
        }
        "kling/v4/image-to-video"
      },
      Some(ImageRef::MediaFileToken(_)) => return Err(ClientError::FalOnlySupportsUrls.into()),
      None => {
        if prompt.trim().is_empty() {
          return Err(ArtcraftRouterError::InvalidInput("A prompt is required for text-to-video".into()));
        }
        payload["aspect_ratio"] = json!(aspect_ratio);
        "kling/v4/text-to-video"
      },
    };
    Request::Fal { endpoint, payload }
  };

  Ok(VideoGenerationDraftOrRequest::Request(VideoGenerationRequest::Kling4p0(Kling4p0Request { cost_cents, request })))
}

impl Kling4p0Request {
  pub fn provider(&self) -> RouterProvider {
    match self.request {
      Request::Artcraft(_) => RouterProvider::Artcraft,
      Request::Fal { .. } => RouterProvider::Fal,
    }
  }

  pub fn estimate_cost(&self) -> VideoGenerationCostEstimate {
    VideoGenerationCostEstimate { cost_in_credits: Some(self.cost_cents), cost_in_usd_cents: Some(self.cost_cents), is_free: false, is_unlimited: false, is_rate_limited: false, has_watermark: false, failures_are_refunded: None }
  }

  pub async fn send(&self, client: &RouterClient) -> Result<GenerateVideoResponse, ArtcraftRouterError> {
    match &self.request {
      Request::Artcraft(request) => send_artcraft_omni_video_request(request, client.get_artcraft_client_ref()?).await,
      Request::Fal { endpoint, payload } => {
        let submitted = client.get_fal_client_ref()?.submit(endpoint, payload).await?;
        Ok(GenerateVideoResponse::Fal(FalVideoResponsePayload { request_id: submitted.request_id, gateway_request_id: submitted.gateway_request_id, maybe_status_url: submitted.status_url, maybe_response_url: submitted.response_url, maybe_outbound_request: Some(Arc::new(payload.clone())) }))
      },
    }
  }
}

fn ratio(ratio: Option<RouterAspectRatio>) -> Result<&'static str, ArtcraftRouterError> {
  match ratio {
    None | Some(RouterAspectRatio::Auto | RouterAspectRatio::Wide | RouterAspectRatio::WideSixteenByNine) => Ok("16:9"),
    Some(RouterAspectRatio::Tall | RouterAspectRatio::TallNineBySixteen) => Ok("9:16"),
    Some(RouterAspectRatio::Square) => Ok("1:1"),
    Some(RouterAspectRatio::WideFourByThree) => Ok("4:3"),
    Some(RouterAspectRatio::TallThreeByFour) => Ok("3:4"),
    Some(RouterAspectRatio::WideTwentyOneByNine) => Ok("21:9"),
    Some(other) => Err(unsupported("aspect_ratio", format!("{other:?}"))),
  }
}

fn validate_references(builder: &GenerateVideoRequestBuilder) -> Result<(), ArtcraftRouterError> {
  let images = match &builder.reference_images {
    Some(ImageListRef::Urls(items)) => !items.is_empty(),
    Some(ImageListRef::MediaFileTokens(items)) => !items.is_empty(),
    None => false,
  };
  let videos = match &builder.reference_videos {
    Some(VideoListRef::Urls(items)) => !items.is_empty(),
    Some(VideoListRef::MediaFileTokens(items)) => !items.is_empty(),
    None => false,
  };
  let audio = match &builder.reference_audio {
    Some(AudioListRef::Urls(items)) => !items.is_empty(),
    Some(AudioListRef::MediaFileTokens(items)) => !items.is_empty(),
    None => false,
  };
  let characters = matches!(
    &builder.reference_character_tokens,
    Some(CharacterListRef::CharacterTokens(items)) if !items.is_empty()
  );
  if images || videos || audio || characters {
    return Err(unsupported("references", "use a starting or ending frame"));
  }
  Ok(())
}

fn unsupported(field: &'static str, value: impl ToString) -> ArtcraftRouterError {
  ArtcraftRouterError::InvalidInput(format!("Unsupported Kling 4.0 {field}: {}", value.to_string()))
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::api::router_video_model::RouterVideoModel;
  use tokens::tokens::media_files::MediaFileToken;

  #[test]
  fn text_video_uses_requested_catalog_ratios_and_720p_quote() {
    use RouterAspectRatio as Ratio;
    for (ratio, expected) in [
      (Ratio::Wide, "16:9"),
      (Ratio::Tall, "9:16"),
      (Ratio::Square, "1:1"),
      (Ratio::WideFourByThree, "4:3"),
      (Ratio::TallThreeByFour, "3:4"),
      (Ratio::WideTwentyOneByNine, "21:9"),
    ] {
      let result = request(GenerateVideoRequestBuilder {
        aspect_ratio: Some(ratio),
        resolution: Some(RouterResolution::SevenTwentyP),
        ..builder()
      });
      assert!(matches!(result.provider(), RouterProvider::Fal));
      assert!(result.estimate_cost().cost_in_credits < request(builder()).estimate_cost().cost_in_credits);
      let Request::Fal { payload, .. } = result.request else { panic!("expected Fal payload") };
      assert_eq!(payload["aspect_ratio"], expected);
      assert_eq!(payload["resolution"], "720p");
    }
  }

  #[test]
  fn rejects_options_kling_does_not_send_to_the_provider() {
    for params in [
      GenerateVideoRequestBuilder { video_batch_count: Some(2), ..builder() },
      GenerateVideoRequestBuilder { duration_seconds: Some(31), ..builder() },
      GenerateVideoRequestBuilder { resolution: Some(RouterResolution::FourEightyP), ..builder() },
      GenerateVideoRequestBuilder { prompt: Some("é".repeat(26_001)), ..builder() },
      GenerateVideoRequestBuilder { prompt: None, ..builder() },
      GenerateVideoRequestBuilder { aspect_ratio: Some(RouterAspectRatio::TallTwoByThree), ..builder() },
      GenerateVideoRequestBuilder { reference_images: Some(ImageListRef::Urls(vec!["https://example.com/reference.png".into()])), ..builder() },
    ] {
      assert!(matches!(params.build2(), Err(ArtcraftRouterError::InvalidInput(_))));
    }

    let frame = GenerateVideoRequestBuilder {
      start_frame: Some(ImageRef::Url("https://example.com/start.png".into())),
      end_frame: Some(ImageRef::MediaFileToken(MediaFileToken::generate())),
      ..builder()
    };
    assert!(matches!(frame.build2(), Err(ArtcraftRouterError::Client(ClientError::FalOnlySupportsUrls))));
  }

  #[test]
  fn text_mode_uses_the_text_endpoint_and_requested_duration() {
    let Kling4p0Request { request, .. } = request(GenerateVideoRequestBuilder { duration_seconds: Some(30), ..builder() });
    let Request::Fal { endpoint, payload } = request else {
      panic!("expected a Fal request")
    };
    assert_eq!(endpoint, "kling/v4/text-to-video");
    assert_eq!(payload["duration"], 30);
    assert_eq!(payload["aspect_ratio"], "16:9");
    assert!(payload.get("start_image_url").is_none());
  }

  #[test]
  fn four_k_frame_requests_use_the_kling_retail_markup() {
    let mut params = GenerateVideoRequestBuilder { start_frame: Some(ImageRef::Url("https://example.com/start.png".into())), end_frame: Some(ImageRef::Url("https://example.com/end.png".into())), resolution: Some(RouterResolution::FourK), duration_seconds: Some(24), ..builder() };
    let fal = request(params.clone());
    let Request::Fal { endpoint, payload } = fal.request else {
      panic!("expected a Fal request")
    };
    assert_eq!(endpoint, "kling/v4/image-to-video");
    assert_eq!(payload["end_image_url"], "https://example.com/end.png");
    assert_eq!(payload["resolution"], "4k");
    assert!(payload.get("aspect_ratio").is_none());

    params.provider = RouterProvider::Artcraft;
    params.start_frame = Some(ImageRef::MediaFileToken(MediaFileToken::generate()));
    params.end_frame = Some(ImageRef::MediaFileToken(MediaFileToken::generate()));
    let artcraft = request(params);
    assert_eq!(fal.cost_cents, 1318);
    assert_eq!(artcraft.cost_cents, 1450);
    assert!(artcraft.cost_cents > request(builder()).cost_cents);
    let Request::Artcraft(omni) = artcraft.request else {
      panic!("expected an Omni request")
    };
    assert_eq!(omni.duration_seconds, Some(24));
  }

  #[test]
  fn five_seconds_at_default_resolution_quotes_130_credits() {
    let fal = request(builder());
    let artcraft = request(GenerateVideoRequestBuilder { provider: RouterProvider::Artcraft, ..builder() });
    assert_eq!(fal.cost_cents, 118);
    assert_eq!(artcraft.estimate_cost().cost_in_credits, Some(130));
  }

  #[test]
  fn an_end_frame_without_a_start_frame_cannot_be_submitted() {
    let result = GenerateVideoRequestBuilder { end_frame: Some(ImageRef::Url("https://example.com/end.png".into())), ..builder() }.build2();
    assert!(matches!(result, Err(ArtcraftRouterError::InvalidInput(_))));
  }

  fn builder() -> GenerateVideoRequestBuilder {
    GenerateVideoRequestBuilder { model: RouterVideoModel::Kling4p0, provider: RouterProvider::Fal, prompt: Some("A red kite over the ocean".into()), ..Default::default() }
  }

  fn request(builder: GenerateVideoRequestBuilder) -> Kling4p0Request {
    let VideoGenerationDraftOrRequest::Request(VideoGenerationRequest::Kling4p0(state)) = builder.build2().expect("build should succeed") else {
      panic!("expected a Kling 4.0 request")
    };
    state
  }
}
