// The deprecated Seedance 2.0 Ultra variants must stay referenced by this
// enum's own coders, variant lists, and tests; suppress the lint file-wide.
#![allow(deprecated)]

use utoipa::ToSchema;

/// Video models available for generation.
/// Mirrors artcraft_router::api::router_video_model::RouterVideoModel.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum CommonVideoModel {
  /// NB: This was for the web login version
  #[deprecated = "Use `GrokImagineVideo` instead."]
  #[serde(rename = "grok_video")]
  GrokVideo,

  /// NB: This is for the API version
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

  // NB: Temporary model rollout. Previously used for "Seedance 2.0 BytePlus".
  // This can be reused in the future.
  #[serde(rename = "preview_model")]
  PreviewModel,

  // NB: Temporary model rollout. Previously used for "Seedance 2.0 BytePlus Fast".
  // This can be reused in the future.
  #[serde(rename = "preview_model_fast")]
  PreviewModelFast,
}

impl CommonVideoModel {
  pub fn to_common_model_type(&self) -> crate::common::generation::common_model_type::CommonModelType {
    use crate::common::generation::common_model_type::CommonModelType;
    match self {
      Self::GrokVideo => CommonModelType::GrokVideo,
      Self::GrokImagineVideo => CommonModelType::GrokImagineVideo,
      Self::GrokImagineVideo1p5 => CommonModelType::GrokImagineVideo1p5,
      Self::Flux3 => CommonModelType::Flux3,
      Self::Flux3Draft => CommonModelType::Flux3Draft,
      Self::Kling16Pro => CommonModelType::Kling16Pro,
      Self::Kling21Pro => CommonModelType::Kling21Pro,
      Self::Kling21Master => CommonModelType::Kling21Master,
      Self::Kling2p5TurboPro => CommonModelType::Kling2p5TurboPro,
      Self::Kling2p6Pro => CommonModelType::Kling2p6Pro,
      Self::Kling3p0Standard => CommonModelType::Kling3p0Standard,
      Self::Kling3p0Pro => CommonModelType::Kling3p0Pro,
      Self::Kling4p0 => CommonModelType::Kling4p0,
      Self::HappyWan1p0 => CommonModelType::HappyWan1p0,
      Self::HappyHorse1p0 => CommonModelType::HappyHorse1p0,
      Self::Wan3p0 => CommonModelType::Wan3p0,
      Self::Wan3p0Prime => CommonModelType::Wan3p0Prime,
      Self::MinimaxH3 => CommonModelType::MinimaxH3,
      Self::MinimaxH3Turbo => CommonModelType::MinimaxH3Turbo,
      Self::MinimaxH3Ultra => CommonModelType::MinimaxH3Ultra,
      Self::Seedance10Lite => CommonModelType::Seedance10Lite,
      Self::Seedance1p5Pro => CommonModelType::Seedance1p5Pro,
      Self::Seedance2p0 => CommonModelType::Seedance2p0,
      Self::Seedance2p0Fast => CommonModelType::Seedance2p0Fast,
      Self::Seedance2p0BytePlus => CommonModelType::Seedance2p0BytePlus,
      Self::Seedance2p0BytePlusFast => CommonModelType::Seedance2p0BytePlusFast,
      Self::Seedance2p0Ultra => CommonModelType::Seedance2p0Ultra,
      Self::Seedance2p0UltraFast => CommonModelType::Seedance2p0UltraFast,
      Self::Seedance2p0BytePlusUltra => CommonModelType::Seedance2p0BytePlusUltra,
      Self::Seedance2p0BytePlusUltraFast => CommonModelType::Seedance2p0BytePlusUltraFast,
      Self::Seedance2p0Mini => CommonModelType::Seedance2p0Mini,
      Self::Seedance2p0BytePlusMini => CommonModelType::Seedance2p0BytePlusMini,
      Self::Seedance2p0BytePlusUltraMini => CommonModelType::Seedance2p0BytePlusUltraMini,
      Self::Seedance2p5Preview => CommonModelType::Seedance2p5Preview,
      Self::Seedance2p5 => CommonModelType::Seedance2p5,
      Self::Seedance2p5Ultra => CommonModelType::Seedance2p5Ultra,
      Self::Sora2 => CommonModelType::Sora2,
      Self::Sora2Pro => CommonModelType::Sora2Pro,
      Self::Veo2 => CommonModelType::Veo2,
      Self::Veo3 => CommonModelType::Veo3,
      Self::Veo3Fast => CommonModelType::Veo3Fast,
      Self::Veo3p1 => CommonModelType::Veo3p1,
      Self::Veo3p1Fast => CommonModelType::Veo3p1Fast,
      Self::Veo3p1Lite => CommonModelType::Veo3p1Lite,
      Self::ViduQ3 => CommonModelType::ViduQ3,
      Self::ViduQ3Turbo => CommonModelType::ViduQ3Turbo,
      Self::PreviewModel => CommonModelType::PreviewModel,
      Self::PreviewModelFast => CommonModelType::PreviewModelFast,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::common::generation::common_model_type::CommonModelType;
  use crate::test_helpers::assert_serialization;

  #[test]
  fn test_serialization() {
    assert_serialization(CommonVideoModel::GrokVideo, "grok_video");
    assert_serialization(CommonVideoModel::GrokImagineVideo, "grok_imagine_video");
    assert_serialization(CommonVideoModel::GrokImagineVideo1p5, "grok_imagine_video_1p5");
    assert_serialization(CommonVideoModel::Flux3, "flux_3");
    assert_serialization(CommonVideoModel::Flux3Draft, "flux_3_draft");
    assert_serialization(CommonVideoModel::Kling16Pro, "kling_1p6_pro");
    assert_serialization(CommonVideoModel::Kling21Pro, "kling_2p1_pro");
    assert_serialization(CommonVideoModel::Kling21Master, "kling_2p1_master");
    assert_serialization(CommonVideoModel::Kling2p5TurboPro, "kling_2p5_turbo_pro");
    assert_serialization(CommonVideoModel::Kling2p6Pro, "kling_2p6_pro");
    assert_serialization(CommonVideoModel::Kling3p0Standard, "kling_3p0_standard");
    assert_serialization(CommonVideoModel::Kling3p0Pro, "kling_3p0_pro");
    assert_serialization(CommonVideoModel::Kling4p0, "kling_4p0");
    assert_serialization(CommonVideoModel::HappyWan1p0, "happy_wan_1p0");
    assert_serialization(CommonVideoModel::HappyHorse1p0, "happy_horse_1p0");
    assert_serialization(CommonVideoModel::Wan3p0, "wan_3p0");
    assert_serialization(CommonVideoModel::Wan3p0Prime, "wan_3p0_prime");
    assert_serialization(CommonVideoModel::MinimaxH3, "minimax_h3");
    assert_serialization(CommonVideoModel::MinimaxH3Turbo, "minimax_h3_turbo");
    assert_serialization(CommonVideoModel::MinimaxH3Ultra, "minimax_h3_ultra");
    assert_serialization(CommonVideoModel::Seedance10Lite, "seedance_1p0_lite");
    assert_serialization(CommonVideoModel::Seedance1p5Pro, "seedance_1p5_pro");
    assert_serialization(CommonVideoModel::Seedance2p0, "seedance_2p0");
    assert_serialization(CommonVideoModel::Seedance2p0Fast, "seedance_2p0_fast");
    assert_serialization(CommonVideoModel::Seedance2p0BytePlus, "seedance_2p0_bp");
    assert_serialization(CommonVideoModel::Seedance2p0BytePlusFast, "seedance_2p0_bp_fast");
    assert_serialization(CommonVideoModel::Seedance2p0Ultra, "seedance_2p0_u");
    assert_serialization(CommonVideoModel::Seedance2p0UltraFast, "seedance_2p0_u_fast");
    assert_serialization(CommonVideoModel::Seedance2p0BytePlusUltra, "seedance_2p0_bpu");
    assert_serialization(CommonVideoModel::Seedance2p0BytePlusUltraFast, "seedance_2p0_bpu_fast");
    assert_serialization(CommonVideoModel::Seedance2p0Mini, "seedance_2p0_mini");
    assert_serialization(CommonVideoModel::Seedance2p0BytePlusMini, "seedance_2p0_bp_mini");
    assert_serialization(CommonVideoModel::Seedance2p0BytePlusUltraMini, "seedance_2p0_bpu_mini");
    assert_serialization(CommonVideoModel::Seedance2p5Preview, "seedance_2p5_preview");
    assert_serialization(CommonVideoModel::Seedance2p5, "seedance_2p5");
    assert_serialization(CommonVideoModel::Seedance2p5Ultra, "seedance_2p5_u");
    assert_serialization(CommonVideoModel::Sora2, "sora_2");
    assert_serialization(CommonVideoModel::Sora2Pro, "sora_2_pro");
    assert_serialization(CommonVideoModel::Veo2, "veo_2");
    assert_serialization(CommonVideoModel::Veo3, "veo_3");
    assert_serialization(CommonVideoModel::Veo3Fast, "veo_3_fast");
    assert_serialization(CommonVideoModel::Veo3p1, "veo_3p1");
    assert_serialization(CommonVideoModel::Veo3p1Fast, "veo_3p1_fast");
    assert_serialization(CommonVideoModel::Veo3p1Lite, "veo_3p1_lite");
    assert_serialization(CommonVideoModel::ViduQ3, "vidu_q3");
    assert_serialization(CommonVideoModel::ViduQ3Turbo, "vidu_q3_turbo");
    assert_serialization(CommonVideoModel::PreviewModel, "preview_model");
    assert_serialization(CommonVideoModel::PreviewModelFast, "preview_model_fast");
  }

  #[test]
  fn test_deserialization() {
    let cases = [
      ("grok_video", CommonVideoModel::GrokVideo),
      ("grok_imagine_video", CommonVideoModel::GrokImagineVideo),
      ("grok_imagine_video_1p5", CommonVideoModel::GrokImagineVideo1p5),
      ("flux_3", CommonVideoModel::Flux3),
      ("flux_3_draft", CommonVideoModel::Flux3Draft),
      ("kling_1p6_pro", CommonVideoModel::Kling16Pro),
      ("kling_2p1_pro", CommonVideoModel::Kling21Pro),
      ("kling_2p1_master", CommonVideoModel::Kling21Master),
      ("kling_2p5_turbo_pro", CommonVideoModel::Kling2p5TurboPro),
      ("kling_2p6_pro", CommonVideoModel::Kling2p6Pro),
      ("kling_3p0_standard", CommonVideoModel::Kling3p0Standard),
      ("kling_3p0_pro", CommonVideoModel::Kling3p0Pro),
      ("kling_4p0", CommonVideoModel::Kling4p0),
      ("happy_wan_1p0", CommonVideoModel::HappyWan1p0),
      ("happy_horse_1p0", CommonVideoModel::HappyHorse1p0),
      ("wan_3p0", CommonVideoModel::Wan3p0),
      ("wan_3p0_prime", CommonVideoModel::Wan3p0Prime),
      ("minimax_h3", CommonVideoModel::MinimaxH3),
      ("minimax_h3_turbo", CommonVideoModel::MinimaxH3Turbo),
      ("minimax_h3_ultra", CommonVideoModel::MinimaxH3Ultra),
      ("seedance_1p0_lite", CommonVideoModel::Seedance10Lite),
      ("seedance_1p5_pro", CommonVideoModel::Seedance1p5Pro),
      ("seedance_2p0", CommonVideoModel::Seedance2p0),
      ("seedance_2p0_fast", CommonVideoModel::Seedance2p0Fast),
      ("seedance_2p0_bp", CommonVideoModel::Seedance2p0BytePlus),
      ("seedance_2p0_bp_fast", CommonVideoModel::Seedance2p0BytePlusFast),
      ("seedance_2p0_u", CommonVideoModel::Seedance2p0Ultra),
      ("seedance_2p0_u_fast", CommonVideoModel::Seedance2p0UltraFast),
      ("seedance_2p0_bpu", CommonVideoModel::Seedance2p0BytePlusUltra),
      ("seedance_2p0_bpu_fast", CommonVideoModel::Seedance2p0BytePlusUltraFast),
      ("seedance_2p0_mini", CommonVideoModel::Seedance2p0Mini),
      ("seedance_2p0_bp_mini", CommonVideoModel::Seedance2p0BytePlusMini),
      ("seedance_2p0_bpu_mini", CommonVideoModel::Seedance2p0BytePlusUltraMini),
      ("seedance_2p5_preview", CommonVideoModel::Seedance2p5Preview),
      ("seedance_2p5", CommonVideoModel::Seedance2p5),
      ("seedance_2p5_u", CommonVideoModel::Seedance2p5Ultra),
      ("sora_2", CommonVideoModel::Sora2),
      ("sora_2_pro", CommonVideoModel::Sora2Pro),
      ("veo_2", CommonVideoModel::Veo2),
      ("veo_3", CommonVideoModel::Veo3),
      ("veo_3_fast", CommonVideoModel::Veo3Fast),
      ("veo_3p1", CommonVideoModel::Veo3p1),
      ("veo_3p1_fast", CommonVideoModel::Veo3p1Fast),
      ("veo_3p1_lite", CommonVideoModel::Veo3p1Lite),
      ("vidu_q3", CommonVideoModel::ViduQ3),
      ("vidu_q3_turbo", CommonVideoModel::ViduQ3Turbo),
      ("preview_model", CommonVideoModel::PreviewModel),
      ("preview_model_fast", CommonVideoModel::PreviewModelFast),
    ];
    for (json_str, expected) in cases {
      let json = format!("\"{}\"", json_str);
      let deserialized: CommonVideoModel = serde_json::from_str(&json)
        .unwrap_or_else(|e| panic!("Failed to deserialize {:?}: {}", json_str, e));
      assert_eq!(deserialized, expected, "Failed for {:?}", json_str);
    }
  }

  #[test]
  fn test_round_trip() {
    let all = [
      CommonVideoModel::GrokVideo,
      CommonVideoModel::GrokImagineVideo,
      CommonVideoModel::GrokImagineVideo1p5,
      CommonVideoModel::Flux3,
      CommonVideoModel::Flux3Draft,
      CommonVideoModel::Kling16Pro,
      CommonVideoModel::Kling21Pro,
      CommonVideoModel::Kling21Master,
      CommonVideoModel::Kling2p5TurboPro,
      CommonVideoModel::Kling2p6Pro,
      CommonVideoModel::Kling3p0Standard,
      CommonVideoModel::Kling3p0Pro,
      CommonVideoModel::Kling4p0,
      CommonVideoModel::HappyWan1p0,
      CommonVideoModel::HappyHorse1p0,
      CommonVideoModel::Wan3p0,
      CommonVideoModel::Wan3p0Prime,
      CommonVideoModel::MinimaxH3,
      CommonVideoModel::MinimaxH3Turbo,
      CommonVideoModel::MinimaxH3Ultra,
      CommonVideoModel::Seedance10Lite,
      CommonVideoModel::Seedance1p5Pro,
      CommonVideoModel::Seedance2p0,
      CommonVideoModel::Seedance2p0Fast,
      CommonVideoModel::Seedance2p0BytePlus,
      CommonVideoModel::Seedance2p0BytePlusFast,
      CommonVideoModel::Seedance2p0Ultra,
      CommonVideoModel::Seedance2p0UltraFast,
      CommonVideoModel::Seedance2p0BytePlusUltra,
      CommonVideoModel::Seedance2p0BytePlusUltraFast,
      CommonVideoModel::Seedance2p0Mini,
      CommonVideoModel::Seedance2p0BytePlusMini,
      CommonVideoModel::Seedance2p0BytePlusUltraMini,
      CommonVideoModel::Seedance2p5Preview,
      CommonVideoModel::Seedance2p5,
      CommonVideoModel::Seedance2p5Ultra,
      CommonVideoModel::Sora2,
      CommonVideoModel::Sora2Pro,
      CommonVideoModel::Veo2,
      CommonVideoModel::Veo3,
      CommonVideoModel::Veo3Fast,
      CommonVideoModel::Veo3p1,
      CommonVideoModel::Veo3p1Fast,
      CommonVideoModel::Veo3p1Lite,
      CommonVideoModel::ViduQ3,
      CommonVideoModel::ViduQ3Turbo,
      CommonVideoModel::PreviewModel,
      CommonVideoModel::PreviewModelFast,
    ];
    for variant in all {
      let json = serde_json::to_string(&variant).unwrap();
      let deserialized: CommonVideoModel = serde_json::from_str(&json).unwrap();
      assert_eq!(variant, deserialized, "Round-trip failed for {:?}", variant);
    }
  }

  #[test]
  fn all_video_models_convert_to_common_model_type() {
    let models = [
      (CommonVideoModel::GrokVideo, CommonModelType::GrokVideo),
      (CommonVideoModel::GrokImagineVideo, CommonModelType::GrokImagineVideo),
      (CommonVideoModel::GrokImagineVideo1p5, CommonModelType::GrokImagineVideo1p5),
      (CommonVideoModel::Flux3, CommonModelType::Flux3),
      (CommonVideoModel::Flux3Draft, CommonModelType::Flux3Draft),
      (CommonVideoModel::Kling16Pro, CommonModelType::Kling16Pro),
      (CommonVideoModel::Kling21Pro, CommonModelType::Kling21Pro),
      (CommonVideoModel::Kling21Master, CommonModelType::Kling21Master),
      (CommonVideoModel::Kling2p5TurboPro, CommonModelType::Kling2p5TurboPro),
      (CommonVideoModel::Kling2p6Pro, CommonModelType::Kling2p6Pro),
      (CommonVideoModel::Kling3p0Standard, CommonModelType::Kling3p0Standard),
      (CommonVideoModel::Kling3p0Pro, CommonModelType::Kling3p0Pro),
      (CommonVideoModel::Kling4p0, CommonModelType::Kling4p0),
      (CommonVideoModel::HappyWan1p0, CommonModelType::HappyWan1p0),
      (CommonVideoModel::HappyHorse1p0, CommonModelType::HappyHorse1p0),
      (CommonVideoModel::Wan3p0, CommonModelType::Wan3p0),
      (CommonVideoModel::Wan3p0Prime, CommonModelType::Wan3p0Prime),
      (CommonVideoModel::MinimaxH3, CommonModelType::MinimaxH3),
      (CommonVideoModel::MinimaxH3Turbo, CommonModelType::MinimaxH3Turbo),
      (CommonVideoModel::MinimaxH3Ultra, CommonModelType::MinimaxH3Ultra),
      (CommonVideoModel::Seedance10Lite, CommonModelType::Seedance10Lite),
      (CommonVideoModel::Seedance1p5Pro, CommonModelType::Seedance1p5Pro),
      (CommonVideoModel::Seedance2p0, CommonModelType::Seedance2p0),
      (CommonVideoModel::Seedance2p0Fast, CommonModelType::Seedance2p0Fast),
      (CommonVideoModel::Seedance2p0BytePlus, CommonModelType::Seedance2p0BytePlus),
      (CommonVideoModel::Seedance2p0BytePlusFast, CommonModelType::Seedance2p0BytePlusFast),
      (CommonVideoModel::Seedance2p0Ultra, CommonModelType::Seedance2p0Ultra),
      (CommonVideoModel::Seedance2p0UltraFast, CommonModelType::Seedance2p0UltraFast),
      (CommonVideoModel::Seedance2p0BytePlusUltra, CommonModelType::Seedance2p0BytePlusUltra),
      (CommonVideoModel::Seedance2p0BytePlusUltraFast, CommonModelType::Seedance2p0BytePlusUltraFast),
      (CommonVideoModel::Seedance2p0Mini, CommonModelType::Seedance2p0Mini),
      (CommonVideoModel::Seedance2p0BytePlusMini, CommonModelType::Seedance2p0BytePlusMini),
      (CommonVideoModel::Seedance2p0BytePlusUltraMini, CommonModelType::Seedance2p0BytePlusUltraMini),
      (CommonVideoModel::Seedance2p5Preview, CommonModelType::Seedance2p5Preview),
      (CommonVideoModel::Seedance2p5, CommonModelType::Seedance2p5),
      (CommonVideoModel::Seedance2p5Ultra, CommonModelType::Seedance2p5Ultra),
      (CommonVideoModel::Sora2, CommonModelType::Sora2),
      (CommonVideoModel::Sora2Pro, CommonModelType::Sora2Pro),
      (CommonVideoModel::Veo2, CommonModelType::Veo2),
      (CommonVideoModel::Veo3, CommonModelType::Veo3),
      (CommonVideoModel::Veo3Fast, CommonModelType::Veo3Fast),
      (CommonVideoModel::Veo3p1, CommonModelType::Veo3p1),
      (CommonVideoModel::Veo3p1Fast, CommonModelType::Veo3p1Fast),
      (CommonVideoModel::Veo3p1Lite, CommonModelType::Veo3p1Lite),
      (CommonVideoModel::ViduQ3, CommonModelType::ViduQ3),
      (CommonVideoModel::ViduQ3Turbo, CommonModelType::ViduQ3Turbo),
      (CommonVideoModel::PreviewModel, CommonModelType::PreviewModel),
      (CommonVideoModel::PreviewModelFast, CommonModelType::PreviewModelFast),
    ];
    for (video_model, expected) in models {
      assert_eq!(video_model.to_common_model_type(), expected);
    }
  }
}
