macro_rules! define_generation_model_type {
  (
    $(#[$enum_attr:meta])*
    $name:ident {
      $($(#[$extra_attr:meta])* $extra:ident = $extra_value:literal,)*
    }
  ) => {
    define_generation_model_type!(@define
      $(#[$enum_attr])*
      $name {
        $($(#[$extra_attr])* $extra = $extra_value,)*
        // Image models
        Flux1Dev = "flux_1_dev",
        Flux1Schnell = "flux_1_schnell",
        FluxDevJuggernaut = "flux_dev_juggernaut",
        FluxPro1 = "flux_pro_1",
        FluxPro11 = "flux_pro_1p1",
        FluxPro11Ultra = "flux_pro_1p1_ultra",
        FluxProKontextMax = "flux_pro_kontext_max",
        Flux2LoraAngles = "flux_2_lora_angles",
        GptImage1 = "gpt_image_1",
        GptImage1p5 = "gpt_image_1p5",
        GptImage2 = "gpt_image_2",
        GptImage2p5Flare = "gpt_image_2p5_flare",
        GptImage2p5Sunburst = "gpt_image_2p5_sunburst",
        GptImage2p6Flare = "gpt_image_2p6_flare",
        GptImage2p6Sunburst = "gpt_image_2p6_sunburst",
        // Generic grok image model without a version
        GrokImage = "grok_image",
        // xAI's Grok Imagine image model (grok-imagine-image), standard tier.
        GrokImagineImage = "grok_imagine_image",
        // xAI's Grok Imagine image model (grok-imagine-image-quality), high-quality tier.
        GrokImagineImageQuality = "grok_imagine_image_q",
        Recraft3 = "recraft_3",
        SeedEdit3 = "seededit_3",
        Qwen = "qwen",
        QwenEdit2511Angles = "qwen_edit_2511_angles",
        /// Gemini 2.5 Flash, AKA "Nano Banana"
        Gemini25Flash = "gemini_25_flash",
        NanoBanana = "nano_banana",
        NanoBanana2 = "nano_banana_2",
        NanoBanana2p1 = "nano_banana_2p1",
        NanoBanana3 = "nano_banana_3",
        NanoBananaPro = "nano_banana_pro",
        Seedream4 = "seedream_4",
        Seedream4p5 = "seedream_4p5",
        Seedream5Lite = "seedream_5_lite",
        Seedream5p5 = "seedream_5p5",
        /// Seedream 5.0 Pro as routed via kinovi
        Seedream5p0Pro = "seedream_5p0_pro",
        /// Seedream 5.0 Pro as routed via the kinovi ultra account
        Seedream5p0ProUltra = "seedream_5p0_pro_u",

        /// Ideogram 3 through its own API (text in image, character reference)
        Ideogram3 = "ideogram_3",

        /// Midjourney without distinguishing a model type or version
        Midjourney = "midjourney",
        MidjourneyV6 = "midjourney_v6",
        MidjourneyV6p1 = "midjourney_v6p1",
        MidjourneyV6p1Raw = "midjourney_v6p1_raw",
        MidjourneyV7 = "midjourney_v7",
        MidjourneyV7Draft = "midjourney_v7_draft",
        MidjourneyV7DraftRaw = "midjourney_v7_draft_raw",
        MidjourneyV7Raw = "midjourney_v7_raw",
        /// Midjourney v7 as routed via kinovi
        Midjourney7 = "midjourney_7",
        /// Midjourney v7 niji as routed via kinovi
        Midjourney7Niji = "midjourney_7_niji",
        /// Midjourney v8 as routed via kinovi
        Midjourney8 = "midjourney_8",

        //// Image Infill models
        //#[serde(rename = "flux_pro_1_infill")]
        //FluxPro1Infill,

        // Video models

        /// Generic grok video model without a version
        /// NB: This was for the consumer web login API
        #[deprecated(note = "use GrokImagineVideo instead")]
        GrokVideo = "grok_video",
        /// xAI's Grok Imagine video model (grok-imagine-video).
        /// This is for the API-based version.
        /// No version is specified.
        GrokImagineVideo = "grok_imagine_video",
        /// xAI's Grok Imagine video 1.5 preview model (grok-imagine-video-1.5-preview).
        GrokImagineVideo1p5 = "grok_imagine_video_1p5",
        Flux3 = "flux_3",
        Flux3Draft = "flux_3_draft",
        Kling16Pro = "kling_1p6_pro",
        Kling21Pro = "kling_2p1_pro",
        Kling21Master = "kling_2p1_master",
        Kling2p5TurboPro = "kling_2p5_turbo_pro",
        Kling2p6Pro = "kling_2p6_pro",
        Kling3p0Standard = "kling_3p0_standard",
        Kling3p0Pro = "kling_3p0_pro",
        Kling4p0 = "kling_4p0",

        HappyWan1p0 = "happy_wan_1p0",
        HappyHorse1p0 = "happy_horse_1p0",

        Wan3p0 = "wan_3p0",

        Wan3p0Prime = "wan_3p0_prime",
        MinimaxH3 = "minimax_h3",
        MinimaxH3Turbo = "minimax_h3_turbo",
        MinimaxH3Ultra = "minimax_h3_ultra",
        Seedance10Lite = "seedance_1p0_lite",
        Seedance10Pro = "seedance_1p0_pro",
        Seedance1p5Pro = "seedance_1p5_pro",
        Seedance2p0 = "seedance_2p0",
        Seedance2p0Fast = "seedance_2p0_fast",
        Seedance2p0BytePlus = "seedance_2p0_bp",
        Seedance2p0BytePlusFast = "seedance_2p0_bp_fast",
        #[deprecated(note = "Never launched and unroutable; kept only so historical database rows keep decoding")]
        Seedance2p0Ultra = "seedance_2p0_u",
        #[deprecated(note = "Never launched and unroutable; kept only so historical database rows keep decoding")]
        Seedance2p0UltraFast = "seedance_2p0_u_fast",
        Seedance2p0BytePlusUltra = "seedance_2p0_bpu",
        Seedance2p0BytePlusUltraFast = "seedance_2p0_bpu_fast",
        Seedance2p0Mini = "seedance_2p0_mini",
        Seedance2p0BytePlusMini = "seedance_2p0_bp_mini",
        Seedance2p0BytePlusUltraMini = "seedance_2p0_bpu_mini",
        Seedance2p5Preview = "seedance_2p5_preview",
        Seedance2p5 = "seedance_2p5",
        Seedance2p5Ultra = "seedance_2p5_u",
        Sora2 = "sora_2",
        Sora2Pro = "sora_2_pro",
        Veo2 = "veo_2",
        Veo3 = "veo_3",
        Veo3Fast = "veo_3_fast",
        Veo3p1 = "veo_3p1",
        Veo3p1Fast = "veo_3p1_fast",
        Veo3p1Lite = "veo_3p1_lite",
        ViduQ3 = "vidu_q3",
        ViduQ3Turbo = "vidu_q3_turbo",

        // Audio models
        SunoMusic = "suno_music",
        SunoRemix = "suno_remix",
        SunoSounds = "suno_sounds",
        SunoSample = "suno_sample",
        SeedAudio1p0 = "seed_audio_1p0",

        PreviewModel = "preview_model",
        PreviewModelFast = "preview_model_fast",
        SwitchX = "switch_x",

        // 3D Object generation models
        Hunyuan3d2_0 = "hunyuan_3d_2p0",
        Hunyuan3d2_1 = "hunyuan_3d_2p1",
        Hunyuan3d3 = "hunyuan_3d_3",
        Hunyuan3d3_1Pro = "hunyuan_3d_3p1_pro",
        Hunyuan3d3_1Rapid = "hunyuan_3d_3p1_rapid",
        Hunyuan3d3_1Part = "hunyuan_3d_3p1_part",
        Hunyuan3d3_1SmartTopology = "hunyuan_3d_3p1_topology",
        Tripo3dH3_1 = "tripo3d_h3p1",
        MeshyV6 = "meshy_v6",
        Rodin2_5Fast = "rodin_2p5_fast",

        // Splat generation models (World Labs)
        Marble0p1Mini = "marble_0p1_mini",
        Marble0p1Plus = "marble_0p1_plus",
        Marble1p0 = "marble_1p0",
        Marble1p0Draft = "marble_1p0_draft",
        Marble1p1 = "marble_1p1",
        Marble1p1Plus = "marble_1p1_plus",
        TripoSplat = "triposplat",
      }
    );
  };
  (
    @define
    $(#[$enum_attr:meta])*
    $name:ident {
      $($(#[$attr:meta])* $variant:ident = $value:literal,)*
    }
  ) => {
    $(#[$enum_attr])*
    pub enum $name {
      $(
        #[serde(rename = $value)]
        $(#[$attr])*
        $variant,
      )*
    }

    impl $name {
      pub fn to_str(&self) -> &'static str {
        match self {
          $(Self::$variant => $value,)*
        }
      }
    }
  };
}
