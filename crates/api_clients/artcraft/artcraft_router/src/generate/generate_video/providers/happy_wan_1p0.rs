use artcraft_api_defs::omni_gen::cost_and_generate_requests::omni_gen_video_cost_and_generate_request::OmniGenVideoCostAndGenerateRequest;
use enums::common::generation::common_aspect_ratio::CommonAspectRatio;
use enums::common::generation::common_resolution::CommonResolution;
use enums::common::generation::common_video_model::CommonVideoModel;

use crate::api::audio_list_ref::AudioListRef;
use crate::api::character_list_ref::CharacterListRef;
use crate::api::image_list_ref::ImageListRef;
use crate::api::image_ref::ImageRef;
use crate::api::router_aspect_ratio::RouterAspectRatio;
use crate::api::router_resolution::RouterResolution;
use crate::api::video_list_ref::VideoListRef;
use crate::client::router_artcraft_client::RouterArtcraftClient;
use crate::errors::artcraft_router_error::ArtcraftRouterError;
use crate::errors::client_error::ClientError;
use crate::generate::generate_video::generate_video_request_builder::GenerateVideoRequestBuilder;
use crate::generate::generate_video::generate_video_response::GenerateVideoResponse;
use crate::generate::generate_video::providers::artcraft::request_common::send_artcraft_omni_video_request;
use crate::generate::generate_video::video_generation_cost_estimate::VideoGenerationCostEstimate;
use crate::generate::generate_video::video_generation_draft_or_request::VideoGenerationDraftOrRequest;
use crate::generate::generate_video::video_generation_request::VideoGenerationRequest;
use tokens::tokens::media_files::MediaFileToken;

pub const MIN_DURATION_SECONDS: u16 = 2;
pub const MAX_DURATION_SECONDS: u16 = 45;
pub const DEFAULT_DURATION_SECONDS: u16 = 5;
pub const MAX_PROMPT_CHARS: usize = 25_000;

// Kinovi standard per-second rates in hundredths of a US cent.
const SUPPLIER_RATES: [u64; 3] = [380, 760, 1520];
const RETAIL_MARKUP_PERCENT: u64 = 115;

#[derive(Clone, Debug)]
pub struct HappyWan1p0Request {
  request: OmniGenVideoCostAndGenerateRequest,
  settings: HappyWanSettings,
}

#[derive(Clone, Debug)]
pub struct HappyWanSettings {
  pub duration_seconds: u16,
  pub generate_audio: bool,
  pub provider_aspect_ratio: &'static str,
  pub provider_resolution: &'static str,
  aspect_ratio: CommonAspectRatio,
  resolution: CommonResolution,
  supplier_hundredths: u64,
}

pub fn build_happy_wan_1p0(builder: GenerateVideoRequestBuilder) -> Result<VideoGenerationDraftOrRequest, ArtcraftRouterError> {
  let settings = HappyWanSettings::from_builder(&builder)?;
  let idempotency_token = builder.get_or_generate_idempotency_token();
  let request = OmniGenVideoCostAndGenerateRequest {
    model: Some(CommonVideoModel::HappyWan1p0),
    idempotency_token: Some(idempotency_token),
    prompt: builder.prompt,
    start_frame_image_media_token: frame_token(builder.start_frame)?,
    end_frame_image_media_token: frame_token(builder.end_frame)?,
    aspect_ratio: Some(settings.aspect_ratio),
    resolution: Some(settings.resolution),
    duration_seconds: Some(settings.duration_seconds),
    generate_audio: Some(settings.generate_audio),
    video_batch_count: Some(1),
    negative_prompt: None,
    reference_image_media_tokens: None,
    reference_video_media_tokens: None,
    reference_audio_media_tokens: None,
    reference_character_tokens: None,
    bitrate: None,
    maybe_output_format: None,
    quality: None,
    estimate_only: None,
  };
  Ok(VideoGenerationDraftOrRequest::Request(VideoGenerationRequest::ArtcraftHappyWan1p0(
    HappyWan1p0Request { request, settings },
  )))
}

impl HappyWan1p0Request {
  pub fn estimate_cost(&self) -> VideoGenerationCostEstimate {
    let credits = self.settings.retail_credits();
    VideoGenerationCostEstimate {
      cost_in_credits: Some(credits),
      cost_in_usd_cents: Some(credits),
      is_free: false,
      is_unlimited: false,
      is_rate_limited: false,
      has_watermark: false,
      failures_are_refunded: Some(true),
    }
  }

  pub async fn send(&self, client: &RouterArtcraftClient) -> Result<GenerateVideoResponse, ArtcraftRouterError> {
    send_artcraft_omni_video_request(&self.request, client).await
  }
}

impl HappyWanSettings {
  pub fn from_builder(builder: &GenerateVideoRequestBuilder) -> Result<Self, ArtcraftRouterError> {
    if builder.video_batch_count.unwrap_or(1) != 1 {
      return Err(invalid("HappyWan supports one video per request"));
    }
    if builder.end_frame.is_some() && builder.start_frame.is_none() {
      return Err(invalid("An ending frame requires a starting frame"));
    }
    if has_references(builder) {
      return Err(invalid("HappyWan accepts text and keyframes in this integration"));
    }
    if let Some(prompt) = &builder.prompt {
      if prompt.chars().take(MAX_PROMPT_CHARS + 1).count() > MAX_PROMPT_CHARS {
        return Err(invalid("HappyWan prompts must be 25,000 characters or fewer"));
      }
    }
    let duration_seconds = builder.duration_seconds.unwrap_or(DEFAULT_DURATION_SECONDS);
    if !(MIN_DURATION_SECONDS..=MAX_DURATION_SECONDS).contains(&duration_seconds) {
      return Err(invalid("HappyWan duration must be 2 to 45 seconds"));
    }
    let (resolution, provider_resolution, rate) = match builder.resolution {
      Some(RouterResolution::FourEightyP) => (CommonResolution::FourEightyP, "480p", SUPPLIER_RATES[0]),
      Some(RouterResolution::SevenTwentyP) | None => (CommonResolution::SevenTwentyP, "720p", SUPPLIER_RATES[1]),
      Some(RouterResolution::TenEightyP) => (CommonResolution::TenEightyP, "1080p", SUPPLIER_RATES[2]),
      _ => return Err(invalid("HappyWan supports 480p, 720p and 1080p")),
    };
    let (aspect_ratio, provider_aspect_ratio) = match builder.aspect_ratio {
      None | Some(RouterAspectRatio::Wide | RouterAspectRatio::WideSixteenByNine) =>
        (CommonAspectRatio::WideSixteenByNine, "16:9"),
      Some(RouterAspectRatio::Tall | RouterAspectRatio::TallNineBySixteen) =>
        (CommonAspectRatio::TallNineBySixteen, "9:16"),
      Some(RouterAspectRatio::Square) => (CommonAspectRatio::Square, "1:1"),
      _ => return Err(invalid("HappyWan supports 16:9, 9:16 and 1:1")),
    };
    Ok(Self {
      duration_seconds,
      generate_audio: builder.generate_audio.unwrap_or(true),
      provider_aspect_ratio,
      provider_resolution,
      aspect_ratio,
      resolution,
      supplier_hundredths: rate * u64::from(duration_seconds),
    })
  }

  pub fn supplier_cost_cents(&self) -> u64 {
    self.supplier_hundredths.div_ceil(100)
  }

  pub fn retail_credits(&self) -> u64 {
    (self.supplier_hundredths * RETAIL_MARKUP_PERCENT).div_ceil(10_000)
  }
}

fn frame_token(frame: Option<ImageRef>) -> Result<Option<MediaFileToken>, ArtcraftRouterError> {
  match frame {
    None => Ok(None),
    Some(ImageRef::MediaFileToken(token)) => Ok(Some(token)),
    Some(ImageRef::Url(_)) => Err(ClientError::ArtcraftOnlySupportsMediaTokens.into()),
  }
}

fn has_references(builder: &GenerateVideoRequestBuilder) -> bool {
  let has_images = match &builder.reference_images {
    Some(ImageListRef::MediaFileTokens(tokens)) => !tokens.is_empty(),
    Some(ImageListRef::Urls(urls)) => !urls.is_empty(),
    None => false,
  };
  let has_videos = match &builder.reference_videos {
    Some(VideoListRef::MediaFileTokens(tokens)) => !tokens.is_empty(),
    Some(VideoListRef::Urls(urls)) => !urls.is_empty(),
    None => false,
  };
  let has_audio = match &builder.reference_audio {
    Some(AudioListRef::MediaFileTokens(tokens)) => !tokens.is_empty(),
    Some(AudioListRef::Urls(urls)) => !urls.is_empty(),
    None => false,
  };
  has_images || has_videos || has_audio
    || matches!(&builder.reference_character_tokens, Some(CharacterListRef::CharacterTokens(tokens)) if !tokens.is_empty())
}

fn invalid(message: &str) -> ArtcraftRouterError {
  ArtcraftRouterError::InvalidInput(message.to_owned())
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn fixed_duration_pricing_uses_one_retail_rounding_step() {
    for (resolution, supplier, retail) in [
      (RouterResolution::FourEightyP, 19, 22),
      (RouterResolution::SevenTwentyP, 38, 44),
      (RouterResolution::TenEightyP, 76, 88),
    ] {
      let settings = HappyWanSettings::from_builder(&GenerateVideoRequestBuilder {
        resolution: Some(resolution),
        ..Default::default()
      }).unwrap();
      assert_eq!(settings.supplier_cost_cents(), supplier);
      assert_eq!(settings.retail_credits(), retail);
    }
  }

  #[test]
  fn rejects_unquotable_durations_batches_and_input_shapes() {
    for builder in [
      GenerateVideoRequestBuilder { duration_seconds: Some(46), ..Default::default() },
      GenerateVideoRequestBuilder { video_batch_count: Some(2), ..Default::default() },
      GenerateVideoRequestBuilder { resolution: Some(RouterResolution::FourK), ..Default::default() },
      GenerateVideoRequestBuilder { aspect_ratio: Some(RouterAspectRatio::WideTwentyOneByNine), ..Default::default() },
      GenerateVideoRequestBuilder { prompt: Some("é".repeat(MAX_PROMPT_CHARS + 1)), ..Default::default() },
      GenerateVideoRequestBuilder {
        end_frame: Some(ImageRef::MediaFileToken(MediaFileToken::generate())),
        ..Default::default()
      },
      GenerateVideoRequestBuilder {
        reference_videos: Some(VideoListRef::MediaFileTokens(vec![MediaFileToken::generate()])),
        ..Default::default()
      },
    ] {
      assert!(HappyWanSettings::from_builder(&builder).is_err());
    }
  }

  #[test]
  fn keyframe_quotes_keep_orientation_and_refund_policy() {
    let start_frame = MediaFileToken::generate();
    for (ratio, wire_ratio) in [
      (RouterAspectRatio::Tall, CommonAspectRatio::TallNineBySixteen),
      (RouterAspectRatio::Square, CommonAspectRatio::Square),
    ] {
      let VideoGenerationDraftOrRequest::Request(VideoGenerationRequest::ArtcraftHappyWan1p0(request)) =
        build_happy_wan_1p0(GenerateVideoRequestBuilder {
          aspect_ratio: Some(ratio),
          start_frame: Some(ImageRef::MediaFileToken(start_frame.clone())),
          ..Default::default()
        }).unwrap()
      else { panic!("expected an ArtCraft HappyWan request"); };

      assert_eq!(request.request.aspect_ratio, Some(wire_ratio));
      assert_eq!(request.request.start_frame_image_media_token.as_ref(), Some(&start_frame));
      let quote = request.estimate_cost();
      assert!(quote.cost_in_credits.unwrap() > 0);
      assert_eq!(quote.failures_are_refunded, Some(true));
    }
  }

  #[test]
  fn artcraft_request_preserves_long_duration_and_explicit_audio_choice() {
    let VideoGenerationDraftOrRequest::Request(VideoGenerationRequest::ArtcraftHappyWan1p0(state)) =
      build_happy_wan_1p0(GenerateVideoRequestBuilder {
        duration_seconds: Some(45),
        generate_audio: Some(false),
        ..Default::default()
      }).unwrap()
    else { panic!("expected an ArtCraft HappyWan request"); };
    assert_eq!(state.request.duration_seconds, Some(45));
    assert_eq!(state.request.generate_audio, Some(false));
  }
}
