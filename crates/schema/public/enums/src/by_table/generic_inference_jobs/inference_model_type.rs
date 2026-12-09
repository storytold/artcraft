// The deprecated Seedance 2.0 Ultra variants must stay referenced by this
// enum's own coders, variant lists, and tests; suppress the lint file-wide.
#![allow(deprecated)]

use std::collections::BTreeSet;

#[cfg(test)]
use strum::EnumCount;
#[cfg(test)]
use strum::EnumIter;

use crate::common::generation::common_model_type::CommonModelType;

/// Used in the `generic_inference_jobs` table in `VARCHAR(32)` field `maybe_model_type`.
///
/// Our "generic inference" pipeline supports a wide variety of ML models and other media.
/// Each inference "model type" identified by the following enum variants, though some pipelines
/// may use multiple models or no model (and may report NULL).
///
/// These types are present in the HTTP API and database columns as serialized here.
///
/// `InferenceModelType` is a **superset** of [`CommonModelType`]: every variant in
/// `CommonModelType` has a 1:1 mapping here (see [`from_common_model_type`]). The legacy
/// variants at the top of the enum (`ComfyUi`, `RvcV2`, …) only exist on this side.
///
/// YOU CAN ADD NEW VALUES, BUT DO NOT CHANGE EXISTING VALUES WITHOUT A MIGRATION STRATEGY.
#[cfg_attr(test, derive(EnumIter, EnumCount))]
#[derive(Clone, Copy, Eq, PartialEq, Hash, Ord, PartialOrd, Deserialize, Serialize)]
pub enum InferenceModelType {
  // ---------------------------------------------------------------------------
  // Legacy / inference-pipeline-only variants. These predate CommonModelType
  // and have no counterpart there.
  // ---------------------------------------------------------------------------

  // TODO(bt,2024-07-15): This is too generic. We probably need "StorytellerStudio", "LivePortrait", etc.
  #[serde(rename = "comfy_ui")]
  ComfyUi,

  #[serde(rename = "rvc_v2")]
  RvcV2,
  // NB: sad_talker does use user-supplied models, so there is no "model token"
  #[serde(rename = "sad_talker")]
  SadTalker,
  #[serde(rename = "so_vits_svc")]
  SoVitsSvc,
  // TODO: Does this need to be "legacy_tacotron2" ?

  #[serde(rename = "seed_vc")]
  SeedVc,

  /// NB: This is for Sora GPT 4o image gen
  #[serde(rename = "image_gen_api")]
  ImageGenApi,

  #[serde(rename = "tacotron2")]
  Tacotron2,
  #[serde(rename = "vits")]
  Vits,
  #[serde(rename = "vall_e_x")]
  VallEX,
  #[serde(rename = "rerender_a_video")]
  RerenderAVideo,
  #[serde(rename = "stable_diffusion")]
  StableDiffusion,
  #[serde(rename = "mocap_net")]
  MocapNet,
  #[serde(rename = "styletts2")]
  StyleTTS2,
  /// A job that turns "FBX" game engine files into "GLTF" files (Bevy-compatible).
  #[serde(rename = "convert_fbx_gltf")]
  ConvertFbxToGltf,
  #[serde(rename = "bvh_to_workflow")]
  BvhToWorkflow,

  // ---------------------------------------------------------------------------
  // Mirror of `CommonModelType`. Names and serialized strings must stay in
  // lock-step with that enum so `from_common_model_type` is trivially 1:1.
  // When you add a new variant to `CommonModelType`, the match in
  // `from_common_model_type` below will fail to compile until you mirror it
  // here.
  // ---------------------------------------------------------------------------

  // Image models
  #[serde(rename = "flux_1_dev")]
  Flux1Dev,
  #[serde(rename = "flux_1_schnell")]
  Flux1Schnell,
  #[serde(rename = "flux_dev_juggernaut")]
  FluxDevJuggernaut,
  #[serde(rename = "flux_pro_1")]
  FluxPro1,
  #[serde(rename = "flux_pro_1p1")]
  FluxPro11,
  #[serde(rename = "flux_pro_1p1_ultra")]
  FluxPro11Ultra,
  #[serde(rename = "flux_pro_kontext_max")]
  FluxProKontextMax,
  #[serde(rename = "flux_2_lora_angles")]
  Flux2LoraAngles,
  #[serde(rename = "gpt_image_1")]
  GptImage1,
  #[serde(rename = "gpt_image_1p5")]
  GptImage1p5,
  #[serde(rename = "gpt_image_2")]
  GptImage2,
  #[serde(rename = "gpt_image_2p5_flare")]
  GptImage2p5Flare,
  #[serde(rename = "gpt_image_2p5_sunburst")]
  GptImage2p5Sunburst,
  #[serde(rename = "gpt_image_2p6_flare")]
  GptImage2p6Flare,
  #[serde(rename = "gpt_image_2p6_sunburst")]
  GptImage2p6Sunburst,
  #[serde(rename = "grok_image")]
  GrokImage,
  #[serde(rename = "grok_imagine_image")]
  GrokImagineImage,
  #[serde(rename = "grok_imagine_image_q")]
  GrokImagineImageQuality,
  #[serde(rename = "recraft_3")]
  Recraft3,
  #[serde(rename = "seededit_3")]
  SeedEdit3,
  #[serde(rename = "qwen")]
  Qwen,
  #[serde(rename = "qwen_edit_2511_angles")]
  QwenEdit2511Angles,
  #[serde(rename = "gemini_25_flash")]
  Gemini25Flash,
  #[serde(rename = "nano_banana")]
  NanoBanana,
  #[serde(rename = "nano_banana_2")]
  NanoBanana2,
  #[serde(rename = "nano_banana_2p1")]
  NanoBanana2p1,
  #[serde(rename = "nano_banana_3")]
  NanoBanana3,
  #[serde(rename = "nano_banana_pro")]
  NanoBananaPro,
  #[serde(rename = "seedream_4")]
  Seedream4,
  #[serde(rename = "seedream_4p5")]
  Seedream4p5,
  #[serde(rename = "seedream_5_lite")]
  Seedream5Lite,
  #[serde(rename = "seedream_5p5")]
  Seedream5p5,
  #[serde(rename = "seedream_5p0_pro")]
  Seedream5p0Pro,
  #[serde(rename = "seedream_5p0_pro_u")]
  Seedream5p0ProUltra,
  #[serde(rename = "midjourney")]
  Midjourney,
  #[serde(rename = "midjourney_v6")]
  MidjourneyV6,
  #[serde(rename = "midjourney_v6p1")]
  MidjourneyV6p1,
  #[serde(rename = "midjourney_v6p1_raw")]
  MidjourneyV6p1Raw,
  #[serde(rename = "midjourney_v7")]
  MidjourneyV7,
  #[serde(rename = "midjourney_v7_draft")]
  MidjourneyV7Draft,
  #[serde(rename = "midjourney_v7_draft_raw")]
  MidjourneyV7DraftRaw,
  #[serde(rename = "midjourney_v7_raw")]
  MidjourneyV7Raw,
  /// Midjourney v7 as routed via kinovi
  #[serde(rename = "midjourney_7")]
  Midjourney7,
  /// Midjourney v7 niji as routed via kinovi
  #[serde(rename = "midjourney_7_niji")]
  Midjourney7Niji,
  /// Midjourney v8 as routed via kinovi
  #[serde(rename = "midjourney_8")]
  Midjourney8,

  // Video models
  #[serde(rename = "grok_video")]
  GrokVideo,
  #[serde(rename = "grok_imagine_video")]
  GrokImagineVideo,
  #[serde(rename = "grok_imagine_video_1p5")]
  GrokImagineVideo1p5,
  #[serde(rename = "flux_3")]
  Flux3,
  #[serde(rename = "flux_3_draft")]
  Flux3Draft,
  #[serde(rename = "kling_1p6_pro")]
  Kling16Pro,
  #[serde(rename = "kling_2p1_pro")]
  Kling21Pro,
  #[serde(rename = "kling_2p1_master")]
  Kling21Master,
  #[serde(rename = "kling_2p5_turbo_pro")]
  Kling2p5TurboPro,
  #[serde(rename = "kling_2p6_pro")]
  Kling2p6Pro,
  #[serde(rename = "kling_3p0_standard")]
  Kling3p0Standard,
  #[serde(rename = "kling_3p0_pro")]
  Kling3p0Pro,
  #[serde(rename = "kling_4p0")]
  Kling4p0,

  #[serde(rename = "happy_wan_1p0")]
  HappyWan1p0,
  #[serde(rename = "happy_horse_1p0")]
  HappyHorse1p0,

  #[serde(rename = "wan_3p0")]
  Wan3p0,

  #[serde(rename = "wan_3p0_prime")]
  Wan3p0Prime,
  #[serde(rename = "minimax_h3")]
  MinimaxH3,
  #[serde(rename = "minimax_h3_turbo")]
  MinimaxH3Turbo,
  #[serde(rename = "minimax_h3_ultra")]
  MinimaxH3Ultra,
  #[serde(rename = "seedance_1p0_lite")]
  Seedance10Lite,
  #[serde(rename = "seedance_1p0_pro")]
  Seedance10Pro,
  #[serde(rename = "seedance_1p5_pro")]
  Seedance1p5Pro,
  #[serde(rename = "seedance_2p0")]
  Seedance2p0,
  #[serde(rename = "seedance_2p0_fast")]
  Seedance2p0Fast,
  #[serde(rename = "seedance_2p0_bp")]
  Seedance2p0BytePlus,
  #[serde(rename = "seedance_2p0_bp_fast")]
  Seedance2p0BytePlusFast,
  #[deprecated(note = "Never launched and unroutable; kept only so historical database rows keep decoding")]
  #[serde(rename = "seedance_2p0_u")]
  Seedance2p0Ultra,
  #[deprecated(note = "Never launched and unroutable; kept only so historical database rows keep decoding")]
  #[serde(rename = "seedance_2p0_u_fast")]
  Seedance2p0UltraFast,
  #[serde(rename = "seedance_2p0_bpu")]
  Seedance2p0BytePlusUltra,
  #[serde(rename = "seedance_2p0_bpu_fast")]
  Seedance2p0BytePlusUltraFast,
  #[serde(rename = "seedance_2p0_mini")]
  Seedance2p0Mini,
  #[serde(rename = "seedance_2p0_bp_mini")]
  Seedance2p0BytePlusMini,
  #[serde(rename = "seedance_2p0_bpu_mini")]
  Seedance2p0BytePlusUltraMini,
  #[serde(rename = "seedance_2p5_preview")]
  Seedance2p5Preview,
  #[serde(rename = "seedance_2p5")]
  Seedance2p5,
  #[serde(rename = "seedance_2p5_u")]
  Seedance2p5Ultra,
  #[serde(rename = "sora_2")]
  Sora2,
  #[serde(rename = "sora_2_pro")]
  Sora2Pro,
  #[serde(rename = "veo_2")]
  Veo2,
  #[serde(rename = "veo_3")]
  Veo3,
  #[serde(rename = "veo_3_fast")]
  Veo3Fast,
  #[serde(rename = "veo_3p1")]
  Veo3p1,
  #[serde(rename = "veo_3p1_fast")]
  Veo3p1Fast,
  #[serde(rename = "veo_3p1_lite")]
  Veo3p1Lite,
  #[serde(rename = "vidu_q3")]
  ViduQ3,
  #[serde(rename = "vidu_q3_turbo")]
  ViduQ3Turbo,

  // Audio models
  #[serde(rename = "suno_music")]
  SunoMusic,
  #[serde(rename = "suno_remix")]
  SunoRemix,
  #[serde(rename = "suno_sounds")]
  SunoSounds,
  #[serde(rename = "suno_sample")]
  SunoSample,
  #[serde(rename = "seed_audio_1p0")]
  SeedAudio1p0,

  #[serde(rename = "preview_model")]
  PreviewModel,
  #[serde(rename = "preview_model_fast")]
  PreviewModelFast,
  #[serde(rename = "switch_x")]
  SwitchX,

  // 3D Object generation models
  #[serde(rename = "hunyuan_3d_2p0")]
  Hunyuan3d2_0,
  #[serde(rename = "hunyuan_3d_2p1")]
  Hunyuan3d2_1,
  #[serde(rename = "hunyuan_3d_3")]
  Hunyuan3d3,
  #[serde(rename = "hunyuan_3d_3p1_pro")]
  Hunyuan3d3_1Pro,
  #[serde(rename = "hunyuan_3d_3p1_rapid")]
  Hunyuan3d3_1Rapid,
  #[serde(rename = "hunyuan_3d_3p1_part")]
  Hunyuan3d3_1Part,
  #[serde(rename = "hunyuan_3d_3p1_topology")]
  Hunyuan3d3_1SmartTopology,
  #[serde(rename = "tripo3d_h3p1")]
  Tripo3dH3_1,
  #[serde(rename = "meshy_v6")]
  MeshyV6,
  #[serde(rename = "rodin_2p5_fast")]
  Rodin2_5Fast,

  // Splat generation models (World Labs)
  #[serde(rename = "marble_0p1_mini")]
  Marble0p1Mini,
  #[serde(rename = "marble_0p1_plus")]
  Marble0p1Plus,
  #[serde(rename = "marble_1p0")]
  Marble1p0,
  #[serde(rename = "marble_1p0_draft")]
  Marble1p0Draft,
  #[serde(rename = "marble_1p1")]
  Marble1p1,
  #[serde(rename = "marble_1p1_plus")]
  Marble1p1Plus,
  #[serde(rename = "triposplat")]
  TripoSplat,
}

// TODO(bt, 2022-12-21): This desperately needs MySQL integration tests!
impl_enum_display_and_debug_using_to_str!(InferenceModelType);
impl_mysql_enum_coders!(InferenceModelType);

/// NB: Legacy API for older code.
impl InferenceModelType {
  pub fn to_str(&self) -> &'static str {
    match self {
      // Legacy variants
      Self::RvcV2 => "rvc_v2",
      Self::SadTalker => "sad_talker",
      Self::SoVitsSvc => "so_vits_svc",
      Self::Tacotron2 => "tacotron2",
      Self::Vits => "vits",
      Self::VallEX => "vall_e_x",
      Self::RerenderAVideo => "rerender_a_video",
      Self::StableDiffusion => "stable_diffusion",
      Self::ImageGenApi => "image_gen_api",
      Self::SeedVc => "seed_vc",
      Self::MocapNet => "mocap_net",
      Self::StyleTTS2 => "styletts2",
      Self::ComfyUi => "comfy_ui",
      Self::ConvertFbxToGltf => "convert_fbx_gltf",
      Self::BvhToWorkflow => "bvh_to_workflow",

      // Image models (mirror of CommonModelType)
      Self::Flux1Dev => "flux_1_dev",
      Self::Flux1Schnell => "flux_1_schnell",
      Self::FluxDevJuggernaut => "flux_dev_juggernaut",
      Self::FluxPro1 => "flux_pro_1",
      Self::FluxPro11 => "flux_pro_1p1",
      Self::FluxPro11Ultra => "flux_pro_1p1_ultra",
      Self::FluxProKontextMax => "flux_pro_kontext_max",
      Self::Flux2LoraAngles => "flux_2_lora_angles",
      Self::GptImage1 => "gpt_image_1",
      Self::GptImage1p5 => "gpt_image_1p5",
      Self::GptImage2 => "gpt_image_2",
      Self::GptImage2p5Flare => "gpt_image_2p5_flare",
      Self::GptImage2p5Sunburst => "gpt_image_2p5_sunburst",
      Self::GptImage2p6Flare => "gpt_image_2p6_flare",
      Self::GptImage2p6Sunburst => "gpt_image_2p6_sunburst",
      Self::GrokImage => "grok_image",
      Self::GrokImagineImage => "grok_imagine_image",
      Self::GrokImagineImageQuality => "grok_imagine_image_q",
      Self::Recraft3 => "recraft_3",
      Self::SeedEdit3 => "seededit_3",
      Self::Qwen => "qwen",
      Self::QwenEdit2511Angles => "qwen_edit_2511_angles",
      Self::Gemini25Flash => "gemini_25_flash",
      Self::NanoBanana => "nano_banana",
      Self::NanoBanana2 => "nano_banana_2",
      Self::NanoBanana2p1 => "nano_banana_2p1",
      Self::NanoBanana3 => "nano_banana_3",
      Self::NanoBananaPro => "nano_banana_pro",
      Self::Seedream4 => "seedream_4",
      Self::Seedream4p5 => "seedream_4p5",
      Self::Seedream5Lite => "seedream_5_lite",
      Self::Seedream5p5 => "seedream_5p5",
      Self::Seedream5p0Pro => "seedream_5p0_pro",
      Self::Seedream5p0ProUltra => "seedream_5p0_pro_u",
      Self::Midjourney => "midjourney",
      Self::MidjourneyV6 => "midjourney_v6",
      Self::MidjourneyV6p1 => "midjourney_v6p1",
      Self::MidjourneyV6p1Raw => "midjourney_v6p1_raw",
      Self::MidjourneyV7 => "midjourney_v7",
      Self::MidjourneyV7Draft => "midjourney_v7_draft",
      Self::MidjourneyV7DraftRaw => "midjourney_v7_draft_raw",
      Self::MidjourneyV7Raw => "midjourney_v7_raw",
      Self::Midjourney7 => "midjourney_7",
      Self::Midjourney7Niji => "midjourney_7_niji",
      Self::Midjourney8 => "midjourney_8",

      // Video models
      Self::GrokVideo => "grok_video",
      Self::GrokImagineVideo => "grok_imagine_video",
      Self::GrokImagineVideo1p5 => "grok_imagine_video_1p5",
      Self::Flux3 => "flux_3",
      Self::Flux3Draft => "flux_3_draft",
      Self::Kling16Pro => "kling_1p6_pro",
      Self::Kling21Pro => "kling_2p1_pro",
      Self::Kling21Master => "kling_2p1_master",
      Self::Kling2p5TurboPro => "kling_2p5_turbo_pro",
      Self::Kling2p6Pro => "kling_2p6_pro",
      Self::Kling3p0Standard => "kling_3p0_standard",
      Self::Kling3p0Pro => "kling_3p0_pro",
      Self::Kling4p0 => "kling_4p0",
      Self::HappyWan1p0 => "happy_wan_1p0",
      Self::HappyHorse1p0 => "happy_horse_1p0",
      Self::Wan3p0 => "wan_3p0",
      Self::Wan3p0Prime => "wan_3p0_prime",
      Self::MinimaxH3 => "minimax_h3",
      Self::MinimaxH3Turbo => "minimax_h3_turbo",
      Self::MinimaxH3Ultra => "minimax_h3_ultra",
      Self::Seedance10Lite => "seedance_1p0_lite",
      Self::Seedance10Pro => "seedance_1p0_pro",
      Self::Seedance1p5Pro => "seedance_1p5_pro",
      Self::Seedance2p0 => "seedance_2p0",
      Self::Seedance2p0Fast => "seedance_2p0_fast",
      Self::Seedance2p0BytePlus => "seedance_2p0_bp",
      Self::Seedance2p0BytePlusFast => "seedance_2p0_bp_fast",
      Self::Seedance2p0Ultra => "seedance_2p0_u",
      Self::Seedance2p0UltraFast => "seedance_2p0_u_fast",
      Self::Seedance2p0BytePlusUltra => "seedance_2p0_bpu",
      Self::Seedance2p0BytePlusUltraFast => "seedance_2p0_bpu_fast",
      Self::Seedance2p0Mini => "seedance_2p0_mini",
      Self::Seedance2p0BytePlusMini => "seedance_2p0_bp_mini",
      Self::Seedance2p0BytePlusUltraMini => "seedance_2p0_bpu_mini",
      Self::Seedance2p5Preview => "seedance_2p5_preview",
      Self::Seedance2p5 => "seedance_2p5",
      Self::Seedance2p5Ultra => "seedance_2p5_u",
      Self::Sora2 => "sora_2",
      Self::Sora2Pro => "sora_2_pro",
      Self::Veo2 => "veo_2",
      Self::Veo3 => "veo_3",
      Self::Veo3Fast => "veo_3_fast",
      Self::Veo3p1 => "veo_3p1",
      Self::Veo3p1Fast => "veo_3p1_fast",
      Self::Veo3p1Lite => "veo_3p1_lite",
      Self::ViduQ3 => "vidu_q3",
      Self::ViduQ3Turbo => "vidu_q3_turbo",

      // Audio models
      Self::SunoMusic => "suno_music",
      Self::SunoRemix => "suno_remix",
      Self::SunoSounds => "suno_sounds",
      Self::SunoSample => "suno_sample",
      Self::SeedAudio1p0 => "seed_audio_1p0",

      Self::PreviewModel => "preview_model",
      Self::PreviewModelFast => "preview_model_fast",
      Self::SwitchX => "switch_x",

      // 3D Object generation models
      Self::Hunyuan3d2_0 => "hunyuan_3d_2p0",
      Self::Hunyuan3d2_1 => "hunyuan_3d_2p1",
      Self::Hunyuan3d3 => "hunyuan_3d_3",
      Self::Hunyuan3d3_1Pro => "hunyuan_3d_3p1_pro",
      Self::Hunyuan3d3_1Rapid => "hunyuan_3d_3p1_rapid",
      Self::Hunyuan3d3_1Part => "hunyuan_3d_3p1_part",
      Self::Hunyuan3d3_1SmartTopology => "hunyuan_3d_3p1_topology",
      Self::Tripo3dH3_1 => "tripo3d_h3p1",
      Self::MeshyV6 => "meshy_v6",
      Self::Rodin2_5Fast => "rodin_2p5_fast",

      // Splat generation models (World Labs)
      Self::Marble0p1Mini => "marble_0p1_mini",
      Self::Marble0p1Plus => "marble_0p1_plus",
      Self::Marble1p0 => "marble_1p0",
      Self::Marble1p0Draft => "marble_1p0_draft",
      Self::Marble1p1 => "marble_1p1",
      Self::Marble1p1Plus => "marble_1p1_plus",
      Self::TripoSplat => "triposplat",
    }
  }

  pub fn from_str(value: &str) -> Result<Self, String> {
    match value {
      // Legacy variants
      "rvc_v2" => Ok(Self::RvcV2),
      "sad_talker" => Ok(Self::SadTalker),
      "so_vits_svc" => Ok(Self::SoVitsSvc),
      "seed_vc" => Ok(Self::SeedVc),
      "tacotron2" => Ok(Self::Tacotron2),
      "vits" => Ok(Self::Vits),
      "vall_e_x" => Ok(Self::VallEX),
      "rerender_a_video" => Ok(Self::RerenderAVideo),
      "stable_diffusion" => Ok(Self::StableDiffusion),
      "image_gen_api" => Ok(Self::ImageGenApi),
      "mocap_net" => Ok(Self::MocapNet),
      "styletts2" => Ok(Self::StyleTTS2),
      "comfy_ui" => Ok(Self::ComfyUi),
      "convert_fbx_gltf" => Ok(Self::ConvertFbxToGltf),
      "bvh_to_workflow" => Ok(Self::BvhToWorkflow),

      // Image models (mirror of CommonModelType)
      "flux_1_dev" => Ok(Self::Flux1Dev),
      "flux_1_schnell" => Ok(Self::Flux1Schnell),
      "flux_dev_juggernaut" => Ok(Self::FluxDevJuggernaut),
      "flux_pro_1" => Ok(Self::FluxPro1),
      "flux_pro_1p1" => Ok(Self::FluxPro11),
      "flux_pro_1p1_ultra" => Ok(Self::FluxPro11Ultra),
      "flux_pro_kontext_max" => Ok(Self::FluxProKontextMax),
      "flux_2_lora_angles" => Ok(Self::Flux2LoraAngles),
      "gpt_image_1" => Ok(Self::GptImage1),
      "gpt_image_1p5" => Ok(Self::GptImage1p5),
      "gpt_image_2" => Ok(Self::GptImage2),
      "gpt_image_2p5_flare" => Ok(Self::GptImage2p5Flare),
      "gpt_image_2p5_sunburst" => Ok(Self::GptImage2p5Sunburst),
      "gpt_image_2p6_flare" => Ok(Self::GptImage2p6Flare),
      "gpt_image_2p6_sunburst" => Ok(Self::GptImage2p6Sunburst),
      "grok_image" => Ok(Self::GrokImage),
      "grok_imagine_image" => Ok(Self::GrokImagineImage),
      "grok_imagine_image_q" => Ok(Self::GrokImagineImageQuality),
      "recraft_3" => Ok(Self::Recraft3),
      "seededit_3" => Ok(Self::SeedEdit3),
      "qwen" => Ok(Self::Qwen),
      "qwen_edit_2511_angles" => Ok(Self::QwenEdit2511Angles),
      "gemini_25_flash" => Ok(Self::Gemini25Flash),
      "nano_banana" => Ok(Self::NanoBanana),
      "nano_banana_2" => Ok(Self::NanoBanana2),
      "nano_banana_2p1" => Ok(Self::NanoBanana2p1),
      "nano_banana_3" => Ok(Self::NanoBanana3),
      "nano_banana_pro" => Ok(Self::NanoBananaPro),
      "seedream_4" => Ok(Self::Seedream4),
      "seedream_4p5" => Ok(Self::Seedream4p5),
      "seedream_5_lite" => Ok(Self::Seedream5Lite),
      "seedream_5p5" => Ok(Self::Seedream5p5),
      "seedream_5p0_pro" => Ok(Self::Seedream5p0Pro),
      "seedream_5p0_pro_u" => Ok(Self::Seedream5p0ProUltra),
      "midjourney" => Ok(Self::Midjourney),
      "midjourney_v6" => Ok(Self::MidjourneyV6),
      "midjourney_v6p1" => Ok(Self::MidjourneyV6p1),
      "midjourney_v6p1_raw" => Ok(Self::MidjourneyV6p1Raw),
      "midjourney_v7" => Ok(Self::MidjourneyV7),
      "midjourney_v7_draft" => Ok(Self::MidjourneyV7Draft),
      "midjourney_v7_draft_raw" => Ok(Self::MidjourneyV7DraftRaw),
      "midjourney_v7_raw" => Ok(Self::MidjourneyV7Raw),
      "midjourney_7" => Ok(Self::Midjourney7),
      "midjourney_7_niji" => Ok(Self::Midjourney7Niji),
      "midjourney_8" => Ok(Self::Midjourney8),

      // Video models
      "grok_video" => Ok(Self::GrokVideo),
      "grok_imagine_video" => Ok(Self::GrokImagineVideo),
      "grok_imagine_video_1p5" => Ok(Self::GrokImagineVideo1p5),
      "flux_3" => Ok(Self::Flux3),
      "flux_3_draft" => Ok(Self::Flux3Draft),
      "kling_1p6_pro" => Ok(Self::Kling16Pro),
      "kling_2p1_pro" => Ok(Self::Kling21Pro),
      "kling_2p1_master" => Ok(Self::Kling21Master),
      "kling_2p5_turbo_pro" => Ok(Self::Kling2p5TurboPro),
      "kling_2p6_pro" => Ok(Self::Kling2p6Pro),
      "kling_3p0_standard" => Ok(Self::Kling3p0Standard),
      "kling_3p0_pro" => Ok(Self::Kling3p0Pro),
      "kling_4p0" => Ok(Self::Kling4p0),
      "happy_wan_1p0" => Ok(Self::HappyWan1p0),
      "happy_horse_1p0" => Ok(Self::HappyHorse1p0),
      "wan_3p0" => Ok(Self::Wan3p0),
      "wan_3p0_prime" => Ok(Self::Wan3p0Prime),
      "minimax_h3" => Ok(Self::MinimaxH3),
      "minimax_h3_turbo" => Ok(Self::MinimaxH3Turbo),
      "minimax_h3_ultra" => Ok(Self::MinimaxH3Ultra),
      "seedance_1p0_lite" => Ok(Self::Seedance10Lite),
      "seedance_1p0_pro" => Ok(Self::Seedance10Pro),
      "seedance_1p5_pro" => Ok(Self::Seedance1p5Pro),
      "seedance_2p0" => Ok(Self::Seedance2p0),
      "seedance_2p0_fast" => Ok(Self::Seedance2p0Fast),
      "seedance_2p0_bp" => Ok(Self::Seedance2p0BytePlus),
      "seedance_2p0_bp_fast" => Ok(Self::Seedance2p0BytePlusFast),
      "seedance_2p0_u" => Ok(Self::Seedance2p0Ultra),
      "seedance_2p0_u_fast" => Ok(Self::Seedance2p0UltraFast),
      "seedance_2p0_bpu" => Ok(Self::Seedance2p0BytePlusUltra),
      "seedance_2p0_bpu_fast" => Ok(Self::Seedance2p0BytePlusUltraFast),
      "seedance_2p0_mini" => Ok(Self::Seedance2p0Mini),
      "seedance_2p0_bp_mini" => Ok(Self::Seedance2p0BytePlusMini),
      "seedance_2p0_bpu_mini" => Ok(Self::Seedance2p0BytePlusUltraMini),
      "seedance_2p5_preview" => Ok(Self::Seedance2p5Preview),
      "seedance_2p5" => Ok(Self::Seedance2p5),
      "seedance_2p5_u" => Ok(Self::Seedance2p5Ultra),
      "sora_2" => Ok(Self::Sora2),
      "sora_2_pro" => Ok(Self::Sora2Pro),
      "veo_2" => Ok(Self::Veo2),
      "veo_3" => Ok(Self::Veo3),
      "veo_3_fast" => Ok(Self::Veo3Fast),
      "veo_3p1" => Ok(Self::Veo3p1),
      "veo_3p1_fast" => Ok(Self::Veo3p1Fast),
      "veo_3p1_lite" => Ok(Self::Veo3p1Lite),
      "vidu_q3" => Ok(Self::ViduQ3),
      "vidu_q3_turbo" => Ok(Self::ViduQ3Turbo),

      // Audio models
      "suno_music" => Ok(Self::SunoMusic),
      "suno_remix" => Ok(Self::SunoRemix),
      "suno_sounds" => Ok(Self::SunoSounds),
      "suno_sample" => Ok(Self::SunoSample),
      "seed_audio_1p0" => Ok(Self::SeedAudio1p0),

      "preview_model" => Ok(Self::PreviewModel),
      "preview_model_fast" => Ok(Self::PreviewModelFast),
      "switch_x" => Ok(Self::SwitchX),

      // 3D Object generation models
      "hunyuan_3d_2p0" => Ok(Self::Hunyuan3d2_0),
      "hunyuan_3d_2p1" => Ok(Self::Hunyuan3d2_1),
      "hunyuan_3d_3" => Ok(Self::Hunyuan3d3),
      "hunyuan_3d_3p1_pro" => Ok(Self::Hunyuan3d3_1Pro),
      "hunyuan_3d_3p1_rapid" => Ok(Self::Hunyuan3d3_1Rapid),
      "hunyuan_3d_3p1_part" => Ok(Self::Hunyuan3d3_1Part),
      "hunyuan_3d_3p1_topology" => Ok(Self::Hunyuan3d3_1SmartTopology),
      "tripo3d_h3p1" => Ok(Self::Tripo3dH3_1),
      "meshy_v6" => Ok(Self::MeshyV6),
      "rodin_2p5_fast" => Ok(Self::Rodin2_5Fast),

      // Splat generation models (World Labs)
      "marble_0p1_mini" => Ok(Self::Marble0p1Mini),
      "marble_0p1_plus" => Ok(Self::Marble0p1Plus),
      "marble_1p0" => Ok(Self::Marble1p0),
      "marble_1p0_draft" => Ok(Self::Marble1p0Draft),
      "marble_1p1" => Ok(Self::Marble1p1),
      "marble_1p1_plus" => Ok(Self::Marble1p1Plus),
      "triposplat" => Ok(Self::TripoSplat),

      _ => Err(format!("invalid value: {:?}", value)),
    }
  }

  pub fn all_variants() -> BTreeSet<Self> {
    // NB: BTreeSet is sorted
    // NB: BTreeSet::from() isn't const, but not worth using LazyStatic, etc.
    BTreeSet::from([
      // Legacy variants
      Self::ComfyUi,
      Self::RvcV2,
      Self::SadTalker,
      Self::SoVitsSvc,
      Self::SeedVc,
      Self::Tacotron2,
      Self::Vits,
      Self::VallEX,
      Self::RerenderAVideo,
      Self::StableDiffusion,
      Self::ImageGenApi,
      Self::MocapNet,
      Self::StyleTTS2,
      Self::ConvertFbxToGltf,
      Self::BvhToWorkflow,

      // Image models (mirror of CommonModelType)
      Self::Flux1Dev,
      Self::Flux1Schnell,
      Self::FluxDevJuggernaut,
      Self::FluxPro1,
      Self::FluxPro11,
      Self::FluxPro11Ultra,
      Self::FluxProKontextMax,
      Self::Flux2LoraAngles,
      Self::GptImage1,
      Self::GptImage1p5,
      Self::GptImage2,
      Self::GptImage2p5Flare,
      Self::GptImage2p5Sunburst,
      Self::GptImage2p6Flare,
      Self::GptImage2p6Sunburst,
      Self::GrokImage,
      Self::GrokImagineImage,
      Self::GrokImagineImageQuality,
      Self::Recraft3,
      Self::SeedEdit3,
      Self::Qwen,
      Self::QwenEdit2511Angles,
      Self::Gemini25Flash,
      Self::NanoBanana,
      Self::NanoBanana2,
      Self::NanoBanana2p1,
      Self::NanoBanana3,
      Self::NanoBananaPro,
      Self::Seedream4,
      Self::Seedream4p5,
      Self::Seedream5Lite,
      Self::Seedream5p5,
      Self::Seedream5p0Pro,
      Self::Seedream5p0ProUltra,
      Self::Midjourney,
      Self::MidjourneyV6,
      Self::MidjourneyV6p1,
      Self::MidjourneyV6p1Raw,
      Self::MidjourneyV7,
      Self::MidjourneyV7Draft,
      Self::MidjourneyV7DraftRaw,
      Self::MidjourneyV7Raw,
      Self::Midjourney7,
      Self::Midjourney7Niji,
      Self::Midjourney8,

      // Video models
      Self::GrokVideo,
      Self::GrokImagineVideo,
      Self::GrokImagineVideo1p5,
      Self::Flux3,
      Self::Flux3Draft,
      Self::Kling16Pro,
      Self::Kling21Pro,
      Self::Kling21Master,
      Self::Kling2p5TurboPro,
      Self::Kling2p6Pro,
      Self::Kling3p0Standard,
      Self::Kling3p0Pro,
      Self::Kling4p0,
      Self::HappyWan1p0,
      Self::HappyHorse1p0,
      Self::Wan3p0,
      Self::Wan3p0Prime,
      Self::MinimaxH3,
      Self::MinimaxH3Turbo,
      Self::MinimaxH3Ultra,
      Self::Seedance10Lite,
      Self::Seedance10Pro,
      Self::Seedance1p5Pro,
      Self::Seedance2p0,
      Self::Seedance2p0Fast,
      Self::Seedance2p0BytePlus,
      Self::Seedance2p0BytePlusFast,
      Self::Seedance2p0Ultra,
      Self::Seedance2p0UltraFast,
      Self::Seedance2p0BytePlusUltra,
      Self::Seedance2p0BytePlusUltraFast,
      Self::Seedance2p0Mini,
      Self::Seedance2p0BytePlusMini,
      Self::Seedance2p0BytePlusUltraMini,
      Self::Seedance2p5Preview,
      Self::Seedance2p5,
      Self::Seedance2p5Ultra,
      Self::Sora2,
      Self::Sora2Pro,
      Self::Veo2,
      Self::Veo3,
      Self::Veo3Fast,
      Self::Veo3p1,
      Self::Veo3p1Fast,
      Self::Veo3p1Lite,
      Self::ViduQ3,
      Self::ViduQ3Turbo,

      // Audio models
      Self::SunoMusic,
      Self::SunoRemix,
      Self::SunoSounds,
      Self::SunoSample,
      Self::SeedAudio1p0,

      Self::PreviewModel,
      Self::PreviewModelFast,
      Self::SwitchX,

      // 3D Object generation models
      Self::Hunyuan3d2_0,
      Self::Hunyuan3d2_1,
      Self::Hunyuan3d3,
      Self::Hunyuan3d3_1Pro,
      Self::Hunyuan3d3_1Rapid,
      Self::Hunyuan3d3_1Part,
      Self::Hunyuan3d3_1SmartTopology,
      Self::Tripo3dH3_1,
      Self::MeshyV6,
      Self::Rodin2_5Fast,

      // Splat generation models (World Labs)
      Self::Marble0p1Mini,
      Self::Marble0p1Plus,
      Self::Marble1p0,
      Self::Marble1p0Draft,
      Self::Marble1p1,
      Self::Marble1p1Plus,
      Self::TripoSplat,
    ])
  }

  /// Infallibly map a [`CommonModelType`] to its [`InferenceModelType`]
  /// counterpart. The mapping is exhaustively 1:1 by variant name; when a
  /// new variant is added to `CommonModelType`, this match will fail to
  /// compile until you mirror the variant here too.
  pub fn from_common_model_type(common: CommonModelType) -> Self {
    match common {
      // Image models
      CommonModelType::Flux1Dev => Self::Flux1Dev,
      CommonModelType::Flux1Schnell => Self::Flux1Schnell,
      CommonModelType::FluxDevJuggernaut => Self::FluxDevJuggernaut,
      CommonModelType::FluxPro1 => Self::FluxPro1,
      CommonModelType::FluxPro11 => Self::FluxPro11,
      CommonModelType::FluxPro11Ultra => Self::FluxPro11Ultra,
      CommonModelType::FluxProKontextMax => Self::FluxProKontextMax,
      CommonModelType::Flux2LoraAngles => Self::Flux2LoraAngles,
      CommonModelType::GptImage1 => Self::GptImage1,
      CommonModelType::GptImage1p5 => Self::GptImage1p5,
      CommonModelType::GptImage2 => Self::GptImage2,
      CommonModelType::GptImage2p5Flare => Self::GptImage2p5Flare,
      CommonModelType::GptImage2p5Sunburst => Self::GptImage2p5Sunburst,
      CommonModelType::GptImage2p6Flare => Self::GptImage2p6Flare,
      CommonModelType::GptImage2p6Sunburst => Self::GptImage2p6Sunburst,
      CommonModelType::GrokImage => Self::GrokImage,
      CommonModelType::GrokImagineImage => Self::GrokImagineImage,
      CommonModelType::GrokImagineImageQuality => Self::GrokImagineImageQuality,
      CommonModelType::Recraft3 => Self::Recraft3,
      CommonModelType::SeedEdit3 => Self::SeedEdit3,
      CommonModelType::Qwen => Self::Qwen,
      CommonModelType::QwenEdit2511Angles => Self::QwenEdit2511Angles,
      CommonModelType::Gemini25Flash => Self::Gemini25Flash,
      CommonModelType::NanoBanana => Self::NanoBanana,
      CommonModelType::NanoBanana2 => Self::NanoBanana2,
      CommonModelType::NanoBanana2p1 => Self::NanoBanana2p1,
      CommonModelType::NanoBanana3 => Self::NanoBanana3,
      CommonModelType::NanoBananaPro => Self::NanoBananaPro,
      CommonModelType::Seedream4 => Self::Seedream4,
      CommonModelType::Seedream4p5 => Self::Seedream4p5,
      CommonModelType::Seedream5Lite => Self::Seedream5Lite,
      CommonModelType::Seedream5p5 => Self::Seedream5p5,
      CommonModelType::Seedream5p0Pro => Self::Seedream5p0Pro,
      CommonModelType::Seedream5p0ProUltra => Self::Seedream5p0ProUltra,
      CommonModelType::Midjourney => Self::Midjourney,
      CommonModelType::MidjourneyV6 => Self::MidjourneyV6,
      CommonModelType::MidjourneyV6p1 => Self::MidjourneyV6p1,
      CommonModelType::MidjourneyV6p1Raw => Self::MidjourneyV6p1Raw,
      CommonModelType::MidjourneyV7 => Self::MidjourneyV7,
      CommonModelType::MidjourneyV7Draft => Self::MidjourneyV7Draft,
      CommonModelType::MidjourneyV7DraftRaw => Self::MidjourneyV7DraftRaw,
      CommonModelType::MidjourneyV7Raw => Self::MidjourneyV7Raw,
      CommonModelType::Midjourney7 => Self::Midjourney7,
      CommonModelType::Midjourney7Niji => Self::Midjourney7Niji,
      CommonModelType::Midjourney8 => Self::Midjourney8,

      // Video models
      CommonModelType::GrokVideo => Self::GrokVideo,
      CommonModelType::GrokImagineVideo => Self::GrokImagineVideo,
      CommonModelType::GrokImagineVideo1p5 => Self::GrokImagineVideo1p5,
      CommonModelType::Flux3 => Self::Flux3,
      CommonModelType::Flux3Draft => Self::Flux3Draft,
      CommonModelType::Kling16Pro => Self::Kling16Pro,
      CommonModelType::Kling21Pro => Self::Kling21Pro,
      CommonModelType::Kling21Master => Self::Kling21Master,
      CommonModelType::Kling2p5TurboPro => Self::Kling2p5TurboPro,
      CommonModelType::Kling2p6Pro => Self::Kling2p6Pro,
      CommonModelType::Kling3p0Standard => Self::Kling3p0Standard,
      CommonModelType::Kling3p0Pro => Self::Kling3p0Pro,
      CommonModelType::Kling4p0 => Self::Kling4p0,
      CommonModelType::HappyWan1p0 => Self::HappyWan1p0,
      CommonModelType::HappyHorse1p0 => Self::HappyHorse1p0,
      CommonModelType::Wan3p0 => Self::Wan3p0,
      CommonModelType::Wan3p0Prime => Self::Wan3p0Prime,
      CommonModelType::MinimaxH3 => Self::MinimaxH3,
      CommonModelType::MinimaxH3Turbo => Self::MinimaxH3Turbo,
      CommonModelType::MinimaxH3Ultra => Self::MinimaxH3Ultra,
      CommonModelType::Seedance10Lite => Self::Seedance10Lite,
      CommonModelType::Seedance10Pro => Self::Seedance10Pro,
      CommonModelType::Seedance1p5Pro => Self::Seedance1p5Pro,
      CommonModelType::Seedance2p0 => Self::Seedance2p0,
      CommonModelType::Seedance2p0Fast => Self::Seedance2p0Fast,
      CommonModelType::Seedance2p0BytePlus => Self::Seedance2p0BytePlus,
      CommonModelType::Seedance2p0BytePlusFast => Self::Seedance2p0BytePlusFast,
      CommonModelType::Seedance2p0Ultra => Self::Seedance2p0Ultra,
      CommonModelType::Seedance2p0UltraFast => Self::Seedance2p0UltraFast,
      CommonModelType::Seedance2p0BytePlusUltra => Self::Seedance2p0BytePlusUltra,
      CommonModelType::Seedance2p0BytePlusUltraFast => Self::Seedance2p0BytePlusUltraFast,
      CommonModelType::Seedance2p0Mini => Self::Seedance2p0Mini,
      CommonModelType::Seedance2p0BytePlusMini => Self::Seedance2p0BytePlusMini,
      CommonModelType::Seedance2p0BytePlusUltraMini => Self::Seedance2p0BytePlusUltraMini,
      CommonModelType::Seedance2p5Preview => Self::Seedance2p5Preview,
      CommonModelType::Seedance2p5 => Self::Seedance2p5,
      CommonModelType::Seedance2p5Ultra => Self::Seedance2p5Ultra,
      CommonModelType::Sora2 => Self::Sora2,
      CommonModelType::Sora2Pro => Self::Sora2Pro,
      CommonModelType::Veo2 => Self::Veo2,
      CommonModelType::Veo3 => Self::Veo3,
      CommonModelType::Veo3Fast => Self::Veo3Fast,
      CommonModelType::Veo3p1 => Self::Veo3p1,
      CommonModelType::Veo3p1Fast => Self::Veo3p1Fast,
      CommonModelType::Veo3p1Lite => Self::Veo3p1Lite,
      CommonModelType::ViduQ3 => Self::ViduQ3,
      CommonModelType::ViduQ3Turbo => Self::ViduQ3Turbo,

      // Audio models
      CommonModelType::SunoMusic => Self::SunoMusic,
      CommonModelType::SunoRemix => Self::SunoRemix,
      CommonModelType::SunoSounds => Self::SunoSounds,
      CommonModelType::SunoSample => Self::SunoSample,
      CommonModelType::SeedAudio1p0 => Self::SeedAudio1p0,

      CommonModelType::PreviewModel => Self::PreviewModel,
      CommonModelType::PreviewModelFast => Self::PreviewModelFast,
      CommonModelType::SwitchX => Self::SwitchX,

      // 3D Object generation models
      CommonModelType::Hunyuan3d2_0 => Self::Hunyuan3d2_0,
      CommonModelType::Hunyuan3d2_1 => Self::Hunyuan3d2_1,
      CommonModelType::Hunyuan3d3 => Self::Hunyuan3d3,
      CommonModelType::Hunyuan3d3_1Pro => Self::Hunyuan3d3_1Pro,
      CommonModelType::Hunyuan3d3_1Rapid => Self::Hunyuan3d3_1Rapid,
      CommonModelType::Hunyuan3d3_1Part => Self::Hunyuan3d3_1Part,
      CommonModelType::Hunyuan3d3_1SmartTopology => Self::Hunyuan3d3_1SmartTopology,
      CommonModelType::Tripo3dH3_1 => Self::Tripo3dH3_1,
      CommonModelType::MeshyV6 => Self::MeshyV6,
      CommonModelType::Rodin2_5Fast => Self::Rodin2_5Fast,

      // Splat generation models (World Labs)
      CommonModelType::Marble0p1Mini => Self::Marble0p1Mini,
      CommonModelType::Marble0p1Plus => Self::Marble0p1Plus,
      CommonModelType::Marble1p0 => Self::Marble1p0,
      CommonModelType::Marble1p0Draft => Self::Marble1p0Draft,
      CommonModelType::Marble1p1 => Self::Marble1p1,
      CommonModelType::Marble1p1Plus => Self::Marble1p1Plus,
      CommonModelType::TripoSplat => Self::TripoSplat,
    }
  }
}

#[cfg(test)]
mod tests {
  use crate::by_table::generic_inference_jobs::inference_model_type::InferenceModelType;
  use crate::common::generation::common_model_type::CommonModelType;
  use crate::test_helpers::assert_serialization;

  mod explicit_checks {
    use super::*;

    #[test]
    fn test_serialization() {
      // Legacy variants
      assert_serialization(InferenceModelType::RvcV2, "rvc_v2");
      assert_serialization(InferenceModelType::SadTalker, "sad_talker");
      assert_serialization(InferenceModelType::SeedVc, "seed_vc");
      assert_serialization(InferenceModelType::SoVitsSvc, "so_vits_svc");
      assert_serialization(InferenceModelType::Tacotron2, "tacotron2");
      assert_serialization(InferenceModelType::Vits, "vits");
      assert_serialization(InferenceModelType::VallEX, "vall_e_x");
      assert_serialization(InferenceModelType::RerenderAVideo, "rerender_a_video");
      assert_serialization(InferenceModelType::StableDiffusion, "stable_diffusion");
      assert_serialization(InferenceModelType::ImageGenApi, "image_gen_api");
      assert_serialization(InferenceModelType::MocapNet, "mocap_net");
      assert_serialization(InferenceModelType::ComfyUi, "comfy_ui");
      assert_serialization(InferenceModelType::StyleTTS2, "styletts2");
      assert_serialization(InferenceModelType::ConvertFbxToGltf, "convert_fbx_gltf");
      assert_serialization(InferenceModelType::BvhToWorkflow, "bvh_to_workflow");

      // Image models (mirror of CommonModelType)
      assert_serialization(InferenceModelType::Flux1Dev, "flux_1_dev");
      assert_serialization(InferenceModelType::Flux1Schnell, "flux_1_schnell");
      assert_serialization(InferenceModelType::FluxDevJuggernaut, "flux_dev_juggernaut");
      assert_serialization(InferenceModelType::FluxPro1, "flux_pro_1");
      assert_serialization(InferenceModelType::FluxPro11, "flux_pro_1p1");
      assert_serialization(InferenceModelType::FluxPro11Ultra, "flux_pro_1p1_ultra");
      assert_serialization(InferenceModelType::FluxProKontextMax, "flux_pro_kontext_max");
      assert_serialization(InferenceModelType::Flux2LoraAngles, "flux_2_lora_angles");
      assert_serialization(InferenceModelType::GptImage1, "gpt_image_1");
      assert_serialization(InferenceModelType::GptImage1p5, "gpt_image_1p5");
      assert_serialization(InferenceModelType::GptImage2, "gpt_image_2");
      assert_serialization(InferenceModelType::GptImage2p5Flare, "gpt_image_2p5_flare");
      assert_serialization(InferenceModelType::GptImage2p5Sunburst, "gpt_image_2p5_sunburst");
      assert_serialization(InferenceModelType::GptImage2p6Flare, "gpt_image_2p6_flare");
      assert_serialization(InferenceModelType::GptImage2p6Sunburst, "gpt_image_2p6_sunburst");
      assert_serialization(InferenceModelType::GrokImage, "grok_image");
      assert_serialization(InferenceModelType::GrokImagineImage, "grok_imagine_image");
      assert_serialization(InferenceModelType::GrokImagineImageQuality, "grok_imagine_image_q");
      assert_serialization(InferenceModelType::Recraft3, "recraft_3");
      assert_serialization(InferenceModelType::SeedEdit3, "seededit_3");
      assert_serialization(InferenceModelType::Qwen, "qwen");
      assert_serialization(InferenceModelType::QwenEdit2511Angles, "qwen_edit_2511_angles");
      assert_serialization(InferenceModelType::Gemini25Flash, "gemini_25_flash");
      assert_serialization(InferenceModelType::NanoBanana, "nano_banana");
      assert_serialization(InferenceModelType::NanoBanana2, "nano_banana_2");
      assert_serialization(InferenceModelType::NanoBanana2p1, "nano_banana_2p1");
      assert_serialization(InferenceModelType::NanoBanana3, "nano_banana_3");
      assert_serialization(InferenceModelType::NanoBananaPro, "nano_banana_pro");
      assert_serialization(InferenceModelType::Seedream4, "seedream_4");
      assert_serialization(InferenceModelType::Seedream4p5, "seedream_4p5");
      assert_serialization(InferenceModelType::Seedream5Lite, "seedream_5_lite");
      assert_serialization(InferenceModelType::Seedream5p5, "seedream_5p5");
      assert_serialization(InferenceModelType::Seedream5p0Pro, "seedream_5p0_pro");
      assert_serialization(InferenceModelType::Midjourney, "midjourney");
      assert_serialization(InferenceModelType::MidjourneyV6, "midjourney_v6");
      assert_serialization(InferenceModelType::MidjourneyV6p1, "midjourney_v6p1");
      assert_serialization(InferenceModelType::MidjourneyV6p1Raw, "midjourney_v6p1_raw");
      assert_serialization(InferenceModelType::MidjourneyV7, "midjourney_v7");
      assert_serialization(InferenceModelType::MidjourneyV7Draft, "midjourney_v7_draft");
      assert_serialization(InferenceModelType::MidjourneyV7DraftRaw, "midjourney_v7_draft_raw");
      assert_serialization(InferenceModelType::MidjourneyV7Raw, "midjourney_v7_raw");
      assert_serialization(InferenceModelType::Midjourney7, "midjourney_7");
      assert_serialization(InferenceModelType::Midjourney7Niji, "midjourney_7_niji");
      assert_serialization(InferenceModelType::Midjourney8, "midjourney_8");

      // Video models
      assert_serialization(InferenceModelType::GrokVideo, "grok_video");
      assert_serialization(InferenceModelType::GrokImagineVideo, "grok_imagine_video");
      assert_serialization(InferenceModelType::GrokImagineVideo1p5, "grok_imagine_video_1p5");
      assert_serialization(InferenceModelType::Flux3, "flux_3");
      assert_serialization(InferenceModelType::Flux3Draft, "flux_3_draft");
      assert_serialization(InferenceModelType::Kling16Pro, "kling_1p6_pro");
      assert_serialization(InferenceModelType::Kling21Pro, "kling_2p1_pro");
      assert_serialization(InferenceModelType::Kling21Master, "kling_2p1_master");
      assert_serialization(InferenceModelType::Kling2p5TurboPro, "kling_2p5_turbo_pro");
      assert_serialization(InferenceModelType::Kling2p6Pro, "kling_2p6_pro");
      assert_serialization(InferenceModelType::Kling3p0Standard, "kling_3p0_standard");
      assert_serialization(InferenceModelType::Kling3p0Pro, "kling_3p0_pro");
      assert_serialization(InferenceModelType::Kling4p0, "kling_4p0");
      assert_serialization(InferenceModelType::HappyHorse1p0, "happy_horse_1p0");
      assert_serialization(InferenceModelType::Wan3p0, "wan_3p0");
      assert_serialization(InferenceModelType::Wan3p0Prime, "wan_3p0_prime");
      assert_serialization(InferenceModelType::MinimaxH3, "minimax_h3");
      assert_serialization(InferenceModelType::MinimaxH3Turbo, "minimax_h3_turbo");
      assert_serialization(InferenceModelType::MinimaxH3Ultra, "minimax_h3_ultra");
      assert_serialization(InferenceModelType::Seedance10Lite, "seedance_1p0_lite");
      assert_serialization(InferenceModelType::Seedance10Pro, "seedance_1p0_pro");
      assert_serialization(InferenceModelType::Seedance1p5Pro, "seedance_1p5_pro");
      assert_serialization(InferenceModelType::Seedance2p0, "seedance_2p0");
      assert_serialization(InferenceModelType::Seedance2p0Fast, "seedance_2p0_fast");
      assert_serialization(InferenceModelType::Seedance2p0BytePlus, "seedance_2p0_bp");
      assert_serialization(InferenceModelType::Seedance2p0BytePlusFast, "seedance_2p0_bp_fast");
      assert_serialization(InferenceModelType::Seedance2p0Ultra, "seedance_2p0_u");
      assert_serialization(InferenceModelType::Seedance2p0UltraFast, "seedance_2p0_u_fast");
      assert_serialization(InferenceModelType::Seedance2p0BytePlusUltra, "seedance_2p0_bpu");
      assert_serialization(InferenceModelType::Seedance2p0BytePlusUltraFast, "seedance_2p0_bpu_fast");
      assert_serialization(InferenceModelType::Seedance2p0Mini, "seedance_2p0_mini");
      assert_serialization(InferenceModelType::Seedance2p0BytePlusMini, "seedance_2p0_bp_mini");
      assert_serialization(InferenceModelType::Seedance2p0BytePlusUltraMini, "seedance_2p0_bpu_mini");
      assert_serialization(InferenceModelType::Seedance2p5Preview, "seedance_2p5_preview");
      assert_serialization(InferenceModelType::Seedance2p5, "seedance_2p5");
      assert_serialization(InferenceModelType::Seedance2p5Ultra, "seedance_2p5_u");
      assert_serialization(InferenceModelType::Sora2, "sora_2");
      assert_serialization(InferenceModelType::Sora2Pro, "sora_2_pro");
      assert_serialization(InferenceModelType::Veo2, "veo_2");
      assert_serialization(InferenceModelType::Veo3, "veo_3");
      assert_serialization(InferenceModelType::Veo3Fast, "veo_3_fast");
      assert_serialization(InferenceModelType::Veo3p1, "veo_3p1");
      assert_serialization(InferenceModelType::Veo3p1Fast, "veo_3p1_fast");
      assert_serialization(InferenceModelType::Veo3p1Lite, "veo_3p1_lite");
      assert_serialization(InferenceModelType::ViduQ3, "vidu_q3");
      assert_serialization(InferenceModelType::ViduQ3Turbo, "vidu_q3_turbo");
      // Audio models
      assert_serialization(InferenceModelType::SunoMusic, "suno_music");
      assert_serialization(InferenceModelType::SunoRemix, "suno_remix");
      assert_serialization(InferenceModelType::SunoSounds, "suno_sounds");
      assert_serialization(InferenceModelType::SunoSample, "suno_sample");
      assert_serialization(InferenceModelType::SeedAudio1p0, "seed_audio_1p0");
      assert_serialization(InferenceModelType::PreviewModel, "preview_model");
      assert_serialization(InferenceModelType::PreviewModelFast, "preview_model_fast");
      assert_serialization(InferenceModelType::SwitchX, "switch_x");

      // 3D Object generation models
      assert_serialization(InferenceModelType::Hunyuan3d2_0, "hunyuan_3d_2p0");
      assert_serialization(InferenceModelType::Hunyuan3d2_1, "hunyuan_3d_2p1");
      assert_serialization(InferenceModelType::Hunyuan3d3, "hunyuan_3d_3");
      assert_serialization(InferenceModelType::Hunyuan3d3_1Pro, "hunyuan_3d_3p1_pro");
      assert_serialization(InferenceModelType::Hunyuan3d3_1Rapid, "hunyuan_3d_3p1_rapid");
      assert_serialization(InferenceModelType::Hunyuan3d3_1Part, "hunyuan_3d_3p1_part");
      assert_serialization(InferenceModelType::Hunyuan3d3_1SmartTopology, "hunyuan_3d_3p1_topology");
      assert_serialization(InferenceModelType::Tripo3dH3_1, "tripo3d_h3p1");
      assert_serialization(InferenceModelType::MeshyV6, "meshy_v6");
      assert_serialization(InferenceModelType::Rodin2_5Fast, "rodin_2p5_fast");

      // Splat generation models (World Labs)
      assert_serialization(InferenceModelType::Marble0p1Mini, "marble_0p1_mini");
      assert_serialization(InferenceModelType::Marble0p1Plus, "marble_0p1_plus");
      assert_serialization(InferenceModelType::Marble1p0, "marble_1p0");
      assert_serialization(InferenceModelType::Marble1p0Draft, "marble_1p0_draft");
      assert_serialization(InferenceModelType::Marble1p1, "marble_1p1");
      assert_serialization(InferenceModelType::Marble1p1Plus, "marble_1p1_plus");
      assert_serialization(InferenceModelType::TripoSplat, "triposplat");
    }

    #[test]
    fn to_str() {
      // Legacy variants
      assert_eq!(InferenceModelType::ComfyUi.to_str(), "comfy_ui");
      assert_eq!(InferenceModelType::RvcV2.to_str(), "rvc_v2");
      assert_eq!(InferenceModelType::SadTalker.to_str(), "sad_talker");
      assert_eq!(InferenceModelType::SoVitsSvc.to_str(), "so_vits_svc");
      assert_eq!(InferenceModelType::SeedVc.to_str(), "seed_vc");
      assert_eq!(InferenceModelType::ImageGenApi.to_str(), "image_gen_api");
      assert_eq!(InferenceModelType::Tacotron2.to_str(), "tacotron2");
      assert_eq!(InferenceModelType::Vits.to_str(), "vits");
      assert_eq!(InferenceModelType::VallEX.to_str(), "vall_e_x");
      assert_eq!(InferenceModelType::RerenderAVideo.to_str(), "rerender_a_video");
      assert_eq!(InferenceModelType::StableDiffusion.to_str(), "stable_diffusion");
      assert_eq!(InferenceModelType::MocapNet.to_str(), "mocap_net");
      assert_eq!(InferenceModelType::StyleTTS2.to_str(), "styletts2");
      assert_eq!(InferenceModelType::ConvertFbxToGltf.to_str(), "convert_fbx_gltf");
      assert_eq!(InferenceModelType::BvhToWorkflow.to_str(), "bvh_to_workflow");

      // Image models (mirror of CommonModelType)
      assert_eq!(InferenceModelType::Flux1Dev.to_str(), "flux_1_dev");
      assert_eq!(InferenceModelType::Flux1Schnell.to_str(), "flux_1_schnell");
      assert_eq!(InferenceModelType::FluxDevJuggernaut.to_str(), "flux_dev_juggernaut");
      assert_eq!(InferenceModelType::FluxPro1.to_str(), "flux_pro_1");
      assert_eq!(InferenceModelType::FluxPro11.to_str(), "flux_pro_1p1");
      assert_eq!(InferenceModelType::FluxPro11Ultra.to_str(), "flux_pro_1p1_ultra");
      assert_eq!(InferenceModelType::FluxProKontextMax.to_str(), "flux_pro_kontext_max");
      assert_eq!(InferenceModelType::Flux2LoraAngles.to_str(), "flux_2_lora_angles");
      assert_eq!(InferenceModelType::GptImage1.to_str(), "gpt_image_1");
      assert_eq!(InferenceModelType::GptImage1p5.to_str(), "gpt_image_1p5");
      assert_eq!(InferenceModelType::GptImage2.to_str(), "gpt_image_2");
      assert_eq!(InferenceModelType::GptImage2p5Flare.to_str(), "gpt_image_2p5_flare");
      assert_eq!(InferenceModelType::GptImage2p5Sunburst.to_str(), "gpt_image_2p5_sunburst");
      assert_eq!(InferenceModelType::GptImage2p6Flare.to_str(), "gpt_image_2p6_flare");
      assert_eq!(InferenceModelType::GptImage2p6Sunburst.to_str(), "gpt_image_2p6_sunburst");
      assert_eq!(InferenceModelType::GrokImage.to_str(), "grok_image");
      assert_eq!(InferenceModelType::GrokImagineImage.to_str(), "grok_imagine_image");
      assert_eq!(InferenceModelType::GrokImagineImageQuality.to_str(), "grok_imagine_image_q");
      assert_eq!(InferenceModelType::Recraft3.to_str(), "recraft_3");
      assert_eq!(InferenceModelType::SeedEdit3.to_str(), "seededit_3");
      assert_eq!(InferenceModelType::Qwen.to_str(), "qwen");
      assert_eq!(InferenceModelType::QwenEdit2511Angles.to_str(), "qwen_edit_2511_angles");
      assert_eq!(InferenceModelType::Gemini25Flash.to_str(), "gemini_25_flash");
      assert_eq!(InferenceModelType::NanoBanana.to_str(), "nano_banana");
      assert_eq!(InferenceModelType::NanoBanana2.to_str(), "nano_banana_2");
      assert_eq!(InferenceModelType::NanoBanana2p1.to_str(), "nano_banana_2p1");
      assert_eq!(InferenceModelType::NanoBanana3.to_str(), "nano_banana_3");
      assert_eq!(InferenceModelType::NanoBananaPro.to_str(), "nano_banana_pro");
      assert_eq!(InferenceModelType::Seedream4.to_str(), "seedream_4");
      assert_eq!(InferenceModelType::Seedream4p5.to_str(), "seedream_4p5");
      assert_eq!(InferenceModelType::Seedream5Lite.to_str(), "seedream_5_lite");
      assert_eq!(InferenceModelType::Seedream5p5.to_str(), "seedream_5p5");
      assert_eq!(InferenceModelType::Seedream5p0Pro.to_str(), "seedream_5p0_pro");
      assert_eq!(InferenceModelType::Midjourney.to_str(), "midjourney");
      assert_eq!(InferenceModelType::MidjourneyV6.to_str(), "midjourney_v6");
      assert_eq!(InferenceModelType::MidjourneyV6p1.to_str(), "midjourney_v6p1");
      assert_eq!(InferenceModelType::MidjourneyV6p1Raw.to_str(), "midjourney_v6p1_raw");
      assert_eq!(InferenceModelType::MidjourneyV7.to_str(), "midjourney_v7");
      assert_eq!(InferenceModelType::MidjourneyV7Draft.to_str(), "midjourney_v7_draft");
      assert_eq!(InferenceModelType::MidjourneyV7DraftRaw.to_str(), "midjourney_v7_draft_raw");
      assert_eq!(InferenceModelType::MidjourneyV7Raw.to_str(), "midjourney_v7_raw");
      assert_eq!(InferenceModelType::Midjourney7.to_str(), "midjourney_7");
      assert_eq!(InferenceModelType::Midjourney7Niji.to_str(), "midjourney_7_niji");
      assert_eq!(InferenceModelType::Midjourney8.to_str(), "midjourney_8");

      // Video models
      assert_eq!(InferenceModelType::GrokVideo.to_str(), "grok_video");
      assert_eq!(InferenceModelType::GrokImagineVideo.to_str(), "grok_imagine_video");
      assert_eq!(InferenceModelType::GrokImagineVideo1p5.to_str(), "grok_imagine_video_1p5");
      assert_eq!(InferenceModelType::Flux3.to_str(), "flux_3");
      assert_eq!(InferenceModelType::Flux3Draft.to_str(), "flux_3_draft");
      assert_eq!(InferenceModelType::Kling16Pro.to_str(), "kling_1p6_pro");
      assert_eq!(InferenceModelType::Kling21Pro.to_str(), "kling_2p1_pro");
      assert_eq!(InferenceModelType::Kling21Master.to_str(), "kling_2p1_master");
      assert_eq!(InferenceModelType::Kling2p5TurboPro.to_str(), "kling_2p5_turbo_pro");
      assert_eq!(InferenceModelType::Kling2p6Pro.to_str(), "kling_2p6_pro");
      assert_eq!(InferenceModelType::Kling3p0Standard.to_str(), "kling_3p0_standard");
      assert_eq!(InferenceModelType::Kling3p0Pro.to_str(), "kling_3p0_pro");
      assert_eq!(InferenceModelType::Kling4p0.to_str(), "kling_4p0");
      assert_eq!(InferenceModelType::HappyHorse1p0.to_str(), "happy_horse_1p0");
      assert_eq!(InferenceModelType::Wan3p0.to_str(), "wan_3p0");
      assert_eq!(InferenceModelType::Wan3p0Prime.to_str(), "wan_3p0_prime");
      assert_eq!(InferenceModelType::MinimaxH3.to_str(), "minimax_h3");
      assert_eq!(InferenceModelType::MinimaxH3Turbo.to_str(), "minimax_h3_turbo");
      assert_eq!(InferenceModelType::MinimaxH3Ultra.to_str(), "minimax_h3_ultra");
      assert_eq!(InferenceModelType::Seedance10Lite.to_str(), "seedance_1p0_lite");
      assert_eq!(InferenceModelType::Seedance10Pro.to_str(), "seedance_1p0_pro");
      assert_eq!(InferenceModelType::Seedance1p5Pro.to_str(), "seedance_1p5_pro");
      assert_eq!(InferenceModelType::Seedance2p0.to_str(), "seedance_2p0");
      assert_eq!(InferenceModelType::Seedance2p0Fast.to_str(), "seedance_2p0_fast");
      assert_eq!(InferenceModelType::Seedance2p0BytePlus.to_str(), "seedance_2p0_bp");
      assert_eq!(InferenceModelType::Seedance2p0BytePlusFast.to_str(), "seedance_2p0_bp_fast");
      assert_eq!(InferenceModelType::Seedance2p0Ultra.to_str(), "seedance_2p0_u");
      assert_eq!(InferenceModelType::Seedance2p0UltraFast.to_str(), "seedance_2p0_u_fast");
      assert_eq!(InferenceModelType::Seedance2p0BytePlusUltra.to_str(), "seedance_2p0_bpu");
      assert_eq!(InferenceModelType::Seedance2p0BytePlusUltraFast.to_str(), "seedance_2p0_bpu_fast");
      assert_eq!(InferenceModelType::Seedance2p0Mini.to_str(), "seedance_2p0_mini");
      assert_eq!(InferenceModelType::Seedance2p0BytePlusMini.to_str(), "seedance_2p0_bp_mini");
      assert_eq!(InferenceModelType::Seedance2p0BytePlusUltraMini.to_str(), "seedance_2p0_bpu_mini");
      assert_eq!(InferenceModelType::Seedance2p5Preview.to_str(), "seedance_2p5_preview");
      assert_eq!(InferenceModelType::Seedance2p5.to_str(), "seedance_2p5");
      assert_eq!(InferenceModelType::Seedance2p5Ultra.to_str(), "seedance_2p5_u");
      assert_eq!(InferenceModelType::Sora2.to_str(), "sora_2");
      assert_eq!(InferenceModelType::Sora2Pro.to_str(), "sora_2_pro");
      assert_eq!(InferenceModelType::Veo2.to_str(), "veo_2");
      assert_eq!(InferenceModelType::Veo3.to_str(), "veo_3");
      assert_eq!(InferenceModelType::Veo3Fast.to_str(), "veo_3_fast");
      assert_eq!(InferenceModelType::Veo3p1.to_str(), "veo_3p1");
      assert_eq!(InferenceModelType::Veo3p1Fast.to_str(), "veo_3p1_fast");
      assert_eq!(InferenceModelType::Veo3p1Lite.to_str(), "veo_3p1_lite");
      assert_eq!(InferenceModelType::ViduQ3.to_str(), "vidu_q3");
      assert_eq!(InferenceModelType::ViduQ3Turbo.to_str(), "vidu_q3_turbo");

      // Audio models
      assert_eq!(InferenceModelType::SunoMusic.to_str(), "suno_music");
      assert_eq!(InferenceModelType::SunoRemix.to_str(), "suno_remix");
      assert_eq!(InferenceModelType::SunoSounds.to_str(), "suno_sounds");
      assert_eq!(InferenceModelType::SunoSample.to_str(), "suno_sample");
      assert_eq!(InferenceModelType::SeedAudio1p0.to_str(), "seed_audio_1p0");

      assert_eq!(InferenceModelType::PreviewModel.to_str(), "preview_model");
      assert_eq!(InferenceModelType::PreviewModelFast.to_str(), "preview_model_fast");
      assert_eq!(InferenceModelType::SwitchX.to_str(), "switch_x");

      // 3D Object generation models
      assert_eq!(InferenceModelType::Hunyuan3d2_0.to_str(), "hunyuan_3d_2p0");
      assert_eq!(InferenceModelType::Hunyuan3d2_1.to_str(), "hunyuan_3d_2p1");
      assert_eq!(InferenceModelType::Hunyuan3d3.to_str(), "hunyuan_3d_3");
      assert_eq!(InferenceModelType::Hunyuan3d3_1Pro.to_str(), "hunyuan_3d_3p1_pro");
      assert_eq!(InferenceModelType::Hunyuan3d3_1Rapid.to_str(), "hunyuan_3d_3p1_rapid");
      assert_eq!(InferenceModelType::Hunyuan3d3_1Part.to_str(), "hunyuan_3d_3p1_part");
      assert_eq!(InferenceModelType::Hunyuan3d3_1SmartTopology.to_str(), "hunyuan_3d_3p1_topology");
      assert_eq!(InferenceModelType::Tripo3dH3_1.to_str(), "tripo3d_h3p1");
      assert_eq!(InferenceModelType::MeshyV6.to_str(), "meshy_v6");
      assert_eq!(InferenceModelType::Rodin2_5Fast.to_str(), "rodin_2p5_fast");

      // Splat generation models (World Labs)
      assert_eq!(InferenceModelType::Marble0p1Mini.to_str(), "marble_0p1_mini");
      assert_eq!(InferenceModelType::Marble0p1Plus.to_str(), "marble_0p1_plus");
      assert_eq!(InferenceModelType::Marble1p0.to_str(), "marble_1p0");
      assert_eq!(InferenceModelType::Marble1p0Draft.to_str(), "marble_1p0_draft");
      assert_eq!(InferenceModelType::Marble1p1.to_str(), "marble_1p1");
      assert_eq!(InferenceModelType::Marble1p1Plus.to_str(), "marble_1p1_plus");
      assert_eq!(InferenceModelType::TripoSplat.to_str(), "triposplat");
    }

    #[test]
    fn from_str() {
      // Legacy variants
      assert_eq!(InferenceModelType::from_str("comfy_ui").unwrap(), InferenceModelType::ComfyUi);
      assert_eq!(InferenceModelType::from_str("rvc_v2").unwrap(), InferenceModelType::RvcV2);
      assert_eq!(InferenceModelType::from_str("sad_talker").unwrap(), InferenceModelType::SadTalker);
      assert_eq!(InferenceModelType::from_str("so_vits_svc").unwrap(), InferenceModelType::SoVitsSvc);
      assert_eq!(InferenceModelType::from_str("seed_vc").unwrap(), InferenceModelType::SeedVc);
      assert_eq!(InferenceModelType::from_str("image_gen_api").unwrap(), InferenceModelType::ImageGenApi);
      assert_eq!(InferenceModelType::from_str("tacotron2").unwrap(), InferenceModelType::Tacotron2);
      assert_eq!(InferenceModelType::from_str("vits").unwrap(), InferenceModelType::Vits);
      assert_eq!(InferenceModelType::from_str("vall_e_x").unwrap(), InferenceModelType::VallEX);
      assert_eq!(InferenceModelType::from_str("rerender_a_video").unwrap(), InferenceModelType::RerenderAVideo);
      assert_eq!(InferenceModelType::from_str("stable_diffusion").unwrap(), InferenceModelType::StableDiffusion);
      assert_eq!(InferenceModelType::from_str("mocap_net").unwrap(), InferenceModelType::MocapNet);
      assert_eq!(InferenceModelType::from_str("styletts2").unwrap(), InferenceModelType::StyleTTS2);
      assert_eq!(InferenceModelType::from_str("convert_fbx_gltf").unwrap(), InferenceModelType::ConvertFbxToGltf);
      assert_eq!(InferenceModelType::from_str("bvh_to_workflow").unwrap(), InferenceModelType::BvhToWorkflow);

      // Image models (mirror of CommonModelType)
      assert_eq!(InferenceModelType::from_str("flux_1_dev").unwrap(), InferenceModelType::Flux1Dev);
      assert_eq!(InferenceModelType::from_str("flux_1_schnell").unwrap(), InferenceModelType::Flux1Schnell);
      assert_eq!(InferenceModelType::from_str("flux_dev_juggernaut").unwrap(), InferenceModelType::FluxDevJuggernaut);
      assert_eq!(InferenceModelType::from_str("flux_pro_1").unwrap(), InferenceModelType::FluxPro1);
      assert_eq!(InferenceModelType::from_str("flux_pro_1p1").unwrap(), InferenceModelType::FluxPro11);
      assert_eq!(InferenceModelType::from_str("flux_pro_1p1_ultra").unwrap(), InferenceModelType::FluxPro11Ultra);
      assert_eq!(InferenceModelType::from_str("flux_pro_kontext_max").unwrap(), InferenceModelType::FluxProKontextMax);
      assert_eq!(InferenceModelType::from_str("flux_2_lora_angles").unwrap(), InferenceModelType::Flux2LoraAngles);
      assert_eq!(InferenceModelType::from_str("gpt_image_1").unwrap(), InferenceModelType::GptImage1);
      assert_eq!(InferenceModelType::from_str("gpt_image_1p5").unwrap(), InferenceModelType::GptImage1p5);
      assert_eq!(InferenceModelType::from_str("gpt_image_2").unwrap(), InferenceModelType::GptImage2);
      assert_eq!(InferenceModelType::from_str("gpt_image_2p5_flare").unwrap(), InferenceModelType::GptImage2p5Flare);
      assert_eq!(InferenceModelType::from_str("gpt_image_2p5_sunburst").unwrap(), InferenceModelType::GptImage2p5Sunburst);
      assert_eq!(InferenceModelType::from_str("gpt_image_2p6_flare").unwrap(), InferenceModelType::GptImage2p6Flare);
      assert_eq!(InferenceModelType::from_str("gpt_image_2p6_sunburst").unwrap(), InferenceModelType::GptImage2p6Sunburst);
      assert_eq!(InferenceModelType::from_str("grok_image").unwrap(), InferenceModelType::GrokImage);
      assert_eq!(InferenceModelType::from_str("grok_imagine_image").unwrap(), InferenceModelType::GrokImagineImage);
      assert_eq!(InferenceModelType::from_str("grok_imagine_image_q").unwrap(), InferenceModelType::GrokImagineImageQuality);
      assert_eq!(InferenceModelType::from_str("recraft_3").unwrap(), InferenceModelType::Recraft3);
      assert_eq!(InferenceModelType::from_str("seededit_3").unwrap(), InferenceModelType::SeedEdit3);
      assert_eq!(InferenceModelType::from_str("qwen").unwrap(), InferenceModelType::Qwen);
      assert_eq!(InferenceModelType::from_str("qwen_edit_2511_angles").unwrap(), InferenceModelType::QwenEdit2511Angles);
      assert_eq!(InferenceModelType::from_str("gemini_25_flash").unwrap(), InferenceModelType::Gemini25Flash);
      assert_eq!(InferenceModelType::from_str("nano_banana").unwrap(), InferenceModelType::NanoBanana);
      assert_eq!(InferenceModelType::from_str("nano_banana_2").unwrap(), InferenceModelType::NanoBanana2);
      assert_eq!(InferenceModelType::from_str("nano_banana_2p1").unwrap(), InferenceModelType::NanoBanana2p1);
      assert_eq!(InferenceModelType::from_str("nano_banana_3").unwrap(), InferenceModelType::NanoBanana3);
      assert_eq!(InferenceModelType::from_str("nano_banana_pro").unwrap(), InferenceModelType::NanoBananaPro);
      assert_eq!(InferenceModelType::from_str("seedream_4").unwrap(), InferenceModelType::Seedream4);
      assert_eq!(InferenceModelType::from_str("seedream_4p5").unwrap(), InferenceModelType::Seedream4p5);
      assert_eq!(InferenceModelType::from_str("seedream_5_lite").unwrap(), InferenceModelType::Seedream5Lite);
      assert_eq!(InferenceModelType::from_str("seedream_5p5").unwrap(), InferenceModelType::Seedream5p5);
      assert_eq!(InferenceModelType::from_str("seedream_5p0_pro").unwrap(), InferenceModelType::Seedream5p0Pro);
      assert_eq!(InferenceModelType::from_str("midjourney").unwrap(), InferenceModelType::Midjourney);
      assert_eq!(InferenceModelType::from_str("midjourney_v6").unwrap(), InferenceModelType::MidjourneyV6);
      assert_eq!(InferenceModelType::from_str("midjourney_v6p1").unwrap(), InferenceModelType::MidjourneyV6p1);
      assert_eq!(InferenceModelType::from_str("midjourney_v6p1_raw").unwrap(), InferenceModelType::MidjourneyV6p1Raw);
      assert_eq!(InferenceModelType::from_str("midjourney_v7").unwrap(), InferenceModelType::MidjourneyV7);
      assert_eq!(InferenceModelType::from_str("midjourney_v7_draft").unwrap(), InferenceModelType::MidjourneyV7Draft);
      assert_eq!(InferenceModelType::from_str("midjourney_v7_draft_raw").unwrap(), InferenceModelType::MidjourneyV7DraftRaw);
      assert_eq!(InferenceModelType::from_str("midjourney_v7_raw").unwrap(), InferenceModelType::MidjourneyV7Raw);
      assert_eq!(InferenceModelType::from_str("midjourney_7").unwrap(), InferenceModelType::Midjourney7);
      assert_eq!(InferenceModelType::from_str("midjourney_7_niji").unwrap(), InferenceModelType::Midjourney7Niji);
      assert_eq!(InferenceModelType::from_str("midjourney_8").unwrap(), InferenceModelType::Midjourney8);

      // Video models
      assert_eq!(InferenceModelType::from_str("grok_video").unwrap(), InferenceModelType::GrokVideo);
      assert_eq!(InferenceModelType::from_str("grok_imagine_video").unwrap(), InferenceModelType::GrokImagineVideo);
      assert_eq!(InferenceModelType::from_str("grok_imagine_video_1p5").unwrap(), InferenceModelType::GrokImagineVideo1p5);
      assert_eq!(InferenceModelType::from_str("flux_3").unwrap(), InferenceModelType::Flux3);
      assert_eq!(InferenceModelType::from_str("flux_3_draft").unwrap(), InferenceModelType::Flux3Draft);
      assert_eq!(InferenceModelType::from_str("kling_1p6_pro").unwrap(), InferenceModelType::Kling16Pro);
      assert_eq!(InferenceModelType::from_str("kling_2p1_pro").unwrap(), InferenceModelType::Kling21Pro);
      assert_eq!(InferenceModelType::from_str("kling_2p1_master").unwrap(), InferenceModelType::Kling21Master);
      assert_eq!(InferenceModelType::from_str("kling_2p5_turbo_pro").unwrap(), InferenceModelType::Kling2p5TurboPro);
      assert_eq!(InferenceModelType::from_str("kling_2p6_pro").unwrap(), InferenceModelType::Kling2p6Pro);
      assert_eq!(InferenceModelType::from_str("kling_3p0_standard").unwrap(), InferenceModelType::Kling3p0Standard);
      assert_eq!(InferenceModelType::from_str("kling_3p0_pro").unwrap(), InferenceModelType::Kling3p0Pro);
      assert_eq!(InferenceModelType::from_str("kling_4p0").unwrap(), InferenceModelType::Kling4p0);
      assert_eq!(InferenceModelType::from_str("happy_horse_1p0").unwrap(), InferenceModelType::HappyHorse1p0);
      assert_eq!(InferenceModelType::from_str("wan_3p0").unwrap(), InferenceModelType::Wan3p0);
      assert_eq!(InferenceModelType::from_str("wan_3p0_prime").unwrap(), InferenceModelType::Wan3p0Prime);
      assert_eq!(InferenceModelType::from_str("minimax_h3").unwrap(), InferenceModelType::MinimaxH3);
      assert_eq!(InferenceModelType::from_str("minimax_h3_turbo").unwrap(), InferenceModelType::MinimaxH3Turbo);
      assert_eq!(InferenceModelType::from_str("minimax_h3_ultra").unwrap(), InferenceModelType::MinimaxH3Ultra);
      assert_eq!(InferenceModelType::from_str("seedance_1p0_lite").unwrap(), InferenceModelType::Seedance10Lite);
      assert_eq!(InferenceModelType::from_str("seedance_1p0_pro").unwrap(), InferenceModelType::Seedance10Pro);
      assert_eq!(InferenceModelType::from_str("seedance_1p5_pro").unwrap(), InferenceModelType::Seedance1p5Pro);
      assert_eq!(InferenceModelType::from_str("seedance_2p0").unwrap(), InferenceModelType::Seedance2p0);
      assert_eq!(InferenceModelType::from_str("seedance_2p0_fast").unwrap(), InferenceModelType::Seedance2p0Fast);
      assert_eq!(InferenceModelType::from_str("seedance_2p0_bp").unwrap(), InferenceModelType::Seedance2p0BytePlus);
      assert_eq!(InferenceModelType::from_str("seedance_2p0_bp_fast").unwrap(), InferenceModelType::Seedance2p0BytePlusFast);
      assert_eq!(InferenceModelType::from_str("seedance_2p0_u").unwrap(), InferenceModelType::Seedance2p0Ultra);
      assert_eq!(InferenceModelType::from_str("seedance_2p0_u_fast").unwrap(), InferenceModelType::Seedance2p0UltraFast);
      assert_eq!(InferenceModelType::from_str("seedance_2p0_bpu").unwrap(), InferenceModelType::Seedance2p0BytePlusUltra);
      assert_eq!(InferenceModelType::from_str("seedance_2p0_bpu_fast").unwrap(), InferenceModelType::Seedance2p0BytePlusUltraFast);
      assert_eq!(InferenceModelType::from_str("seedance_2p0_mini").unwrap(), InferenceModelType::Seedance2p0Mini);
      assert_eq!(InferenceModelType::from_str("seedance_2p0_bp_mini").unwrap(), InferenceModelType::Seedance2p0BytePlusMini);
      assert_eq!(InferenceModelType::from_str("seedance_2p0_bpu_mini").unwrap(), InferenceModelType::Seedance2p0BytePlusUltraMini);
      assert_eq!(InferenceModelType::from_str("seedance_2p5_preview").unwrap(), InferenceModelType::Seedance2p5Preview);
      assert_eq!(InferenceModelType::from_str("seedance_2p5").unwrap(), InferenceModelType::Seedance2p5);
      assert_eq!(InferenceModelType::from_str("seedance_2p5_u").unwrap(), InferenceModelType::Seedance2p5Ultra);
      assert_eq!(InferenceModelType::from_str("sora_2").unwrap(), InferenceModelType::Sora2);
      assert_eq!(InferenceModelType::from_str("sora_2_pro").unwrap(), InferenceModelType::Sora2Pro);
      assert_eq!(InferenceModelType::from_str("veo_2").unwrap(), InferenceModelType::Veo2);
      assert_eq!(InferenceModelType::from_str("veo_3").unwrap(), InferenceModelType::Veo3);
      assert_eq!(InferenceModelType::from_str("veo_3_fast").unwrap(), InferenceModelType::Veo3Fast);
      assert_eq!(InferenceModelType::from_str("veo_3p1").unwrap(), InferenceModelType::Veo3p1);
      assert_eq!(InferenceModelType::from_str("veo_3p1_fast").unwrap(), InferenceModelType::Veo3p1Fast);
      assert_eq!(InferenceModelType::from_str("veo_3p1_lite").unwrap(), InferenceModelType::Veo3p1Lite);
      assert_eq!(InferenceModelType::from_str("vidu_q3").unwrap(), InferenceModelType::ViduQ3);
      assert_eq!(InferenceModelType::from_str("vidu_q3_turbo").unwrap(), InferenceModelType::ViduQ3Turbo);
      // Audio models
      assert_eq!(InferenceModelType::from_str("suno_music").unwrap(), InferenceModelType::SunoMusic);
      assert_eq!(InferenceModelType::from_str("suno_remix").unwrap(), InferenceModelType::SunoRemix);
      assert_eq!(InferenceModelType::from_str("suno_sounds").unwrap(), InferenceModelType::SunoSounds);
      assert_eq!(InferenceModelType::from_str("suno_sample").unwrap(), InferenceModelType::SunoSample);
      assert_eq!(InferenceModelType::from_str("seed_audio_1p0").unwrap(), InferenceModelType::SeedAudio1p0);
      assert_eq!(InferenceModelType::from_str("preview_model").unwrap(), InferenceModelType::PreviewModel);
      assert_eq!(InferenceModelType::from_str("preview_model_fast").unwrap(), InferenceModelType::PreviewModelFast);
      assert_eq!(InferenceModelType::from_str("switch_x").unwrap(), InferenceModelType::SwitchX);

      // 3D Object generation models
      assert_eq!(InferenceModelType::from_str("hunyuan_3d_2p0").unwrap(), InferenceModelType::Hunyuan3d2_0);
      assert_eq!(InferenceModelType::from_str("hunyuan_3d_2p1").unwrap(), InferenceModelType::Hunyuan3d2_1);
      assert_eq!(InferenceModelType::from_str("hunyuan_3d_3").unwrap(), InferenceModelType::Hunyuan3d3);
      assert_eq!(InferenceModelType::from_str("hunyuan_3d_3p1_pro").unwrap(), InferenceModelType::Hunyuan3d3_1Pro);
      assert_eq!(InferenceModelType::from_str("hunyuan_3d_3p1_rapid").unwrap(), InferenceModelType::Hunyuan3d3_1Rapid);
      assert_eq!(InferenceModelType::from_str("hunyuan_3d_3p1_part").unwrap(), InferenceModelType::Hunyuan3d3_1Part);
      assert_eq!(InferenceModelType::from_str("hunyuan_3d_3p1_topology").unwrap(), InferenceModelType::Hunyuan3d3_1SmartTopology);
      assert_eq!(InferenceModelType::from_str("tripo3d_h3p1").unwrap(), InferenceModelType::Tripo3dH3_1);
      assert_eq!(InferenceModelType::from_str("meshy_v6").unwrap(), InferenceModelType::MeshyV6);
      assert_eq!(InferenceModelType::from_str("rodin_2p5_fast").unwrap(), InferenceModelType::Rodin2_5Fast);

      // Splat generation models (World Labs)
      assert_eq!(InferenceModelType::from_str("marble_0p1_mini").unwrap(), InferenceModelType::Marble0p1Mini);
      assert_eq!(InferenceModelType::from_str("marble_0p1_plus").unwrap(), InferenceModelType::Marble0p1Plus);
      assert_eq!(InferenceModelType::from_str("marble_1p0").unwrap(), InferenceModelType::Marble1p0);
      assert_eq!(InferenceModelType::from_str("marble_1p0_draft").unwrap(), InferenceModelType::Marble1p0Draft);
      assert_eq!(InferenceModelType::from_str("marble_1p1").unwrap(), InferenceModelType::Marble1p1);
      assert_eq!(InferenceModelType::from_str("marble_1p1_plus").unwrap(), InferenceModelType::Marble1p1Plus);
      assert_eq!(InferenceModelType::from_str("triposplat").unwrap(), InferenceModelType::TripoSplat);
    }

    #[test]
    fn from_str_unknown_value_errors() {
      assert!(InferenceModelType::from_str("not_a_real_model").is_err());
    }

    #[test]
    fn all_variants() {
      // 15 legacy variants + every CommonModelType variant we mirror.
      let variants = InferenceModelType::all_variants();
      assert_eq!(variants.len(), 15 + CommonModelType::all_variants().len());

      // BTreeSet sort order is enum Ord = declaration order. The legacy
      // block is declared first, so ComfyUi is always pop_first, and the
      // legacy block is exhausted before the mirrored block begins.
      assert_eq!(variants.iter().next(), Some(&InferenceModelType::ComfyUi));

      // Every variant must be reachable via from_str(to_str(.)) — round-trip
      // is the structural guarantee we actually care about here.
      for variant in &variants {
        assert_eq!(*variant, InferenceModelType::from_str(variant.to_str()).unwrap());
      }
    }
  }

  mod from_common_model_type_tests {
    use super::*;

    #[test]
    fn round_trip_via_serialized_string() {
      // Every CommonModelType maps to an InferenceModelType whose
      // serialization matches exactly. This proves the 1:1 mapping
      // is consistent (no swapped variants).
      for common in CommonModelType::all_variants() {
        let inference = InferenceModelType::from_common_model_type(common);
        assert_eq!(
          common.to_str(),
          inference.to_str(),
          "mismatch: CommonModelType::{:?} -> InferenceModelType::{:?}",
          common, inference,
        );
      }
    }

    #[test]
    fn every_common_variant_is_covered() {
      // If a CommonModelType variant is missing from the match in
      // from_common_model_type, this would fail to compile. The runtime
      // assertion is a belt-and-suspenders sanity check.
      let count = CommonModelType::all_variants().len();
      assert!(count > 0);
      for common in CommonModelType::all_variants() {
        let _ = InferenceModelType::from_common_model_type(common);
      }
    }

    #[test]
    fn spot_check_specific_mappings() {
      assert_eq!(
        InferenceModelType::from_common_model_type(CommonModelType::Flux1Dev),
        InferenceModelType::Flux1Dev,
      );
      assert_eq!(
        InferenceModelType::from_common_model_type(CommonModelType::Sora2Pro),
        InferenceModelType::Sora2Pro,
      );
      assert_eq!(
        InferenceModelType::from_common_model_type(CommonModelType::Marble0p1Plus),
        InferenceModelType::Marble0p1Plus,
      );
    }
  }

  mod mechanical_checks {
    use super::*;

    #[test]
    fn variant_length() {
      use strum::IntoEnumIterator;
      assert_eq!(InferenceModelType::all_variants().len(), InferenceModelType::iter().len());
    }

    #[test]
    fn round_trip() {
      for variant in InferenceModelType::all_variants() {
        assert_eq!(variant, InferenceModelType::from_str(variant.to_str()).unwrap());
        assert_eq!(variant, InferenceModelType::from_str(&format!("{}", variant)).unwrap());
        assert_eq!(variant, InferenceModelType::from_str(&format!("{:?}", variant)).unwrap());
      }
    }

    #[test]
    fn serialized_length_ok_for_database() {
      const MAX_LENGTH : usize = 32;
      for variant in InferenceModelType::all_variants() {
        let serialized = variant.to_str();
        assert!(serialized.len() > 0, "variant {:?} is too short", variant);
        assert!(serialized.len() <= MAX_LENGTH, "variant {:?} is too long ({} chars)", variant, serialized.len());
      }
    }
  }
}
