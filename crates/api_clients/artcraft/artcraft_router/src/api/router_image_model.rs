pub use enums::common::generation::common_image_model::CommonImageModel as RouterImageModel;

#[cfg(test)]
mod tests {
  use super::*;

  fn assert_round_trip(model: RouterImageModel, expected_wire: &str) {
    let json = serde_json::to_string(&model).unwrap();
    let unquoted = json.trim_matches('"');
    assert_eq!(unquoted, expected_wire, "serialize {:?}", model);
    let back: RouterImageModel = serde_json::from_str(&json).unwrap();
    assert_eq!(back, model, "deserialize round-trip for {:?}", model);
  }

  #[test]
  fn midjourney_7_serializes_to_midjourney_7() {
    assert_round_trip(RouterImageModel::Midjourney7, "midjourney_7");
  }

  #[test]
  fn midjourney_7_niji_serializes_to_midjourney_7_niji() {
    assert_round_trip(RouterImageModel::Midjourney7Niji, "midjourney_7_niji");
  }

  #[test]
  fn midjourney_8_serializes_to_midjourney_8() {
    assert_round_trip(RouterImageModel::Midjourney8, "midjourney_8");
  }

  #[test]
  fn seedream_5p0_pro_serializes_to_seedream_5p0_pro() {
    assert_round_trip(RouterImageModel::Seedream5p0Pro, "seedream_5p0_pro");
  }

  #[test]
  fn seedream_5p0_pro_ultra_serializes_to_seedream_5p0_pro_u() {
    assert_round_trip(RouterImageModel::Seedream5p0ProUltra, "seedream_5p0_pro_u");
  }

  #[test]
  fn gpt_image_2p5_flare_serializes_to_gpt_image_2p5_flare() {
    assert_round_trip(RouterImageModel::GptImage2p5Flare, "gpt_image_2p5_flare");
  }

  #[test]
  fn gpt_image_2p5_sunburst_serializes_to_gpt_image_2p5_sunburst() {
    assert_round_trip(RouterImageModel::GptImage2p5Sunburst, "gpt_image_2p5_sunburst");
    assert_round_trip(RouterImageModel::GptImage2p6Flare, "gpt_image_2p6_flare");
    assert_round_trip(RouterImageModel::GptImage2p6Sunburst, "gpt_image_2p6_sunburst");
  }
}
