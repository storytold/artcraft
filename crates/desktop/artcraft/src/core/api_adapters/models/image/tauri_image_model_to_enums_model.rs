use enums::common::generation::common_image_model::CommonImageModel;

use crate::core::commands::generate::generate_image::tauri_image_model::TauriImageModel;

/// Map TauriImageModel to the omni endpoint's CommonImageModel (enums crate).
/// Returns None for models not yet supported by the omni endpoint.
pub fn tauri_image_model_to_enums_model(model: TauriImageModel) -> Option<CommonImageModel> {
  match model {
    TauriImageModel::Flux1Dev => Some(CommonImageModel::Flux1Dev),
    TauriImageModel::Flux1Schnell => Some(CommonImageModel::Flux1Schnell),
    TauriImageModel::Flux3p1Image => Some(CommonImageModel::Flux3p1Image),
    TauriImageModel::FluxPro1 => Some(CommonImageModel::FluxPro11), // TODO: Might be a slight mismatch
    TauriImageModel::FluxPro11 => Some(CommonImageModel::FluxPro11),
    TauriImageModel::FluxPro11Ultra => Some(CommonImageModel::FluxPro11Ultra),
    TauriImageModel::GptImage1 => Some(CommonImageModel::GptImage1),
    TauriImageModel::GptImage1p5 => Some(CommonImageModel::GptImage1p5),
    TauriImageModel::GptImage2 => Some(CommonImageModel::GptImage2),
    TauriImageModel::GptImage2p5Flare => Some(CommonImageModel::GptImage2p5Flare),
    TauriImageModel::GptImage2p5Sunburst => Some(CommonImageModel::GptImage2p5Sunburst),
    TauriImageModel::GptImage2p6Flare => Some(CommonImageModel::GptImage2p6Flare),
    TauriImageModel::GptImage2p6Sunburst => Some(CommonImageModel::GptImage2p6Sunburst),
    TauriImageModel::NanoBanana => Some(CommonImageModel::NanoBanana),
    TauriImageModel::NanoBanana2 => Some(CommonImageModel::NanoBanana2),
    TauriImageModel::NanoBanana2p1 => Some(CommonImageModel::NanoBanana2p1),
    TauriImageModel::NanoBanana3 => Some(CommonImageModel::NanoBanana3),
    TauriImageModel::NanoBananaPro => Some(CommonImageModel::NanoBananaPro),
    TauriImageModel::Gemini25Flash => Some(CommonImageModel::NanoBanana),
    TauriImageModel::Seedream4 => Some(CommonImageModel::Seedream4),
    TauriImageModel::Seedream4p5 => Some(CommonImageModel::Seedream4p5),
    TauriImageModel::Seedream5Lite => Some(CommonImageModel::Seedream5Lite),
    TauriImageModel::Seedream5p5 => Some(CommonImageModel::Seedream5p5),
    TauriImageModel::QwenEdit2511Angles => Some(CommonImageModel::QwenEdit2511Angles),
    TauriImageModel::Flux2LoraAngles => Some(CommonImageModel::Flux2LoraAngles),
    TauriImageModel::Midjourney7 => Some(CommonImageModel::Midjourney7),
    TauriImageModel::Midjourney7Niji => Some(CommonImageModel::Midjourney7Niji),
    TauriImageModel::Midjourney8 => Some(CommonImageModel::Midjourney8),
    // Not accounted for yet
    TauriImageModel::GrokImage => None,
    TauriImageModel::Recraft3 => None,
    TauriImageModel::Midjourney => None, // NB: Generic Midjourney is served by the native Midjourney provider.
    TauriImageModel::FluxProKontextMax => None,
    TauriImageModel::FluxDevJuggernaut => None,
  }
}
