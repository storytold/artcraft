use crate::core::events::generation_events::common::{GenerationAction, GenerationModel, GenerationServiceProvider};
use crate::core::state::task_database::TaskDatabase;
use enums::common::generation_provider::GenerationProvider;
use enums::tauri::tasks::task_model_type::TaskModelType;
use enums::tauri::tasks::task_status::TaskStatus;
use enums::tauri::tasks::task_type::TaskType;
use enums::tauri::ux::tauri_command_caller::TauriCommandCaller;
use sqlite_tasks::error::SqliteTasksError;
use sqlite_tasks::queries::create_task::{create_task, CreateTaskArgs};
use tokens::tokens::prompts::PromptToken;
use tokens::tokens::sqlite::tasks::TaskId;

pub struct TaskEnqueueSuccess {
  pub task_type: TaskType,
  pub model: Option<GenerationModel>,
  pub provider: GenerationProvider,
  pub provider_job_id: Option<String>,
  pub maybe_queue_status_url: Option<String>,
  pub maybe_queue_response_url: Option<String>,
  pub maybe_prompt_token: Option<PromptToken>,
}

impl TaskEnqueueSuccess{
  pub fn to_frontend_event_action(&self) -> GenerationAction {
    match self.task_type {
      TaskType::ImageGeneration => GenerationAction::GenerateImage,
      TaskType::GaussianGeneration => GenerationAction::GenerateGaussian,
      TaskType::VideoGeneration => GenerationAction::GenerateVideo,
      TaskType::AudioGeneration => GenerationAction::GenerateAudio,
      TaskType::BackgroundRemoval => GenerationAction::RemoveBackground,
      TaskType::ObjectGeneration => GenerationAction::ImageTo3d,
      TaskType::ImageInpaintEdit => GenerationAction::ImageInpaintEdit,
    }
  }
  
  pub fn to_frontend_event_service(&self) -> GenerationServiceProvider {
    match self.provider {
      GenerationProvider::Artcraft => GenerationServiceProvider::Artcraft,
      GenerationProvider::Fal => GenerationServiceProvider::Fal,
      GenerationProvider::Grok => GenerationServiceProvider::Grok,
      GenerationProvider::Midjourney => GenerationServiceProvider::Midjourney,
      GenerationProvider::Sora => GenerationServiceProvider::Sora,
      GenerationProvider::WorldLabs => GenerationServiceProvider::WorldLabs,
      GenerationProvider::Higgsfield => GenerationServiceProvider::Higgsfield,
      GenerationProvider::Krea => GenerationServiceProvider::Krea,
      GenerationProvider::Leonardo => GenerationServiceProvider::Leonardo,
      GenerationProvider::Magnific => GenerationServiceProvider::Magnific,
      GenerationProvider::Openart => GenerationServiceProvider::Openart,
      GenerationProvider::Picsart => GenerationServiceProvider::Picsart,
      GenerationProvider::Pixverse => GenerationServiceProvider::Pixverse,
      GenerationProvider::Runway => GenerationServiceProvider::Runway,
    }
  }
  
  pub async fn insert_into_task_database(&self, task_database: &TaskDatabase) -> Result<TaskId, SqliteTasksError> {
    self.insert_into_task_database_with_frontend_payload(
      task_database,
      None,
      None,
      None,
    ).await
  }

  // TODO: This belongs somewhere else, not as a method of an event struct.
  pub async fn insert_into_task_database_with_frontend_payload(
    &self,
    task_database: &TaskDatabase,
    frontend_caller: Option<TauriCommandCaller>,
    frontend_subscriber_id: Option<&str>,
    frontend_subscriber_payload: Option<&str>,
  ) -> Result<TaskId, SqliteTasksError> {
    // TODO: Move this mapping elsewhere, or remove the other models.
    let model_type = match &self.model {
      None => None,
      Some(GenerationModel::Unknown(model)) => Some(TaskModelType::Unknown(model.clone())),
      Some(GenerationModel::Flux1Dev) => Some(TaskModelType::Flux1Dev),
      Some(GenerationModel::FluxDevJuggernaut) => Some(TaskModelType::FluxDevJuggernaut),
      Some(GenerationModel::Flux1Schnell) => Some(TaskModelType::Flux1Schnell),
      Some(GenerationModel::Flux3p1Image) => Some(TaskModelType::Flux3p1Image),
      Some(GenerationModel::FluxPro1) => Some(TaskModelType::FluxPro1), // NB: This is for inpainting.
      Some(GenerationModel::FluxPro11) => Some(TaskModelType::FluxPro11),
      Some(GenerationModel::FluxPro11Ultra) => Some(TaskModelType::FluxPro11Ultra),
      Some(GenerationModel::FluxProKontextMax) => Some(TaskModelType::FluxProKontextMax),
      Some(GenerationModel::Gemini25Flash) => Some(TaskModelType::Gemini25Flash),
      Some(GenerationModel::NanoBanana) => Some(TaskModelType::NanoBanana),
      Some(GenerationModel::NanoBanana2) => Some(TaskModelType::NanoBanana2),
      Some(GenerationModel::NanoBanana2p1) => Some(TaskModelType::NanoBanana2p1),
      Some(GenerationModel::NanoBanana3) => Some(TaskModelType::NanoBanana3),
      Some(GenerationModel::NanoBananaPro) => Some(TaskModelType::NanoBananaPro),
      Some(GenerationModel::GptImage1) => Some(TaskModelType::GptImage1),
      Some(GenerationModel::GptImage1p5) => Some(TaskModelType::GptImage1p5),
      Some(GenerationModel::GptImage2) => Some(TaskModelType::GptImage2),
      Some(GenerationModel::GptImage2p5Flare) => Some(TaskModelType::GptImage2p5Flare),
      Some(GenerationModel::GptImage2p5Sunburst) => Some(TaskModelType::GptImage2p5Sunburst),
      Some(GenerationModel::GptImage2p6Flare) => Some(TaskModelType::GptImage2p6Flare),
      Some(GenerationModel::GptImage2p6Sunburst) => Some(TaskModelType::GptImage2p6Sunburst),
      Some(GenerationModel::Seedream4) => Some(TaskModelType::Seedream4),
      Some(GenerationModel::Seedream4p5) => Some(TaskModelType::Seedream4p5),
      Some(GenerationModel::Seedream5Lite) => Some(TaskModelType::Seedream5Lite),
      Some(GenerationModel::Seedream5p5) => Some(TaskModelType::Seedream5p5),
      Some(GenerationModel::QwenEdit2511Angles) => Some(TaskModelType::QwenEdit2511Angles),
      Some(GenerationModel::Flux2LoraAngles) => Some(TaskModelType::Flux2LoraAngles),
      Some(GenerationModel::GrokImage) => Some(TaskModelType::GrokImage),
      Some(GenerationModel::Recraft3) => Some(TaskModelType::Recraft3),
      Some(GenerationModel::GrokVideo) => Some(TaskModelType::GrokVideo),
      Some(GenerationModel::GrokImagineVideo1p5) => Some(TaskModelType::GrokImagineVideo1p5),
      Some(GenerationModel::Kling21Pro) => Some(TaskModelType::Kling21Pro),
      Some(GenerationModel::Kling21Master) => Some(TaskModelType::Kling21Master),
      Some(GenerationModel::Kling2p5TurboPro) => Some(TaskModelType::Kling2p5TurboPro),
      Some(GenerationModel::Kling2p6Pro) => Some(TaskModelType::Kling2p6Pro),
      Some(GenerationModel::Kling3p0Standard) => Some(TaskModelType::Kling3p0Standard),
      Some(GenerationModel::Kling3p0Pro) => Some(TaskModelType::Kling3p0Pro),
      Some(GenerationModel::Kling4p0) => Some(TaskModelType::Kling4p0),
      Some(GenerationModel::HappyWan1p0) => Some(TaskModelType::HappyWan1p0),
      Some(GenerationModel::HappyHorse1p0) => Some(TaskModelType::HappyHorse1p0),
      Some(GenerationModel::Seedance10Lite) => Some(TaskModelType::Seedance10Lite),
      Some(GenerationModel::Seedance1p5Pro) => Some(TaskModelType::Seedance1p5Pro),
      Some(GenerationModel::Seedance2p0) => Some(TaskModelType::Seedance2p0),
      Some(GenerationModel::Seedance2p0Fast) => Some(TaskModelType::Seedance2p0Fast),
      Some(GenerationModel::Sora2) => Some(TaskModelType::Sora2),
      Some(GenerationModel::Sora2Pro) => Some(TaskModelType::Sora2Pro),
      Some(GenerationModel::Veo2) => Some(TaskModelType::Veo2),
      Some(GenerationModel::Veo3) => Some(TaskModelType::Veo3),
      Some(GenerationModel::Veo3p1) => Some(TaskModelType::Veo3p1),
      Some(GenerationModel::Veo3p1Fast) => Some(TaskModelType::Veo3p1Fast),
      Some(GenerationModel::Veo3Fast) => Some(TaskModelType::Veo3Fast),
      Some(GenerationModel::Hunyuan3d2_0) => Some(TaskModelType::Hunyuan3d2_0),
      Some(GenerationModel::Hunyuan3d2_1) => Some(TaskModelType::Hunyuan3d2_1),
      Some(GenerationModel::Hunyuan3d3) => Some(TaskModelType::Hunyuan3d3),
      Some(GenerationModel::WorldlabsMarble) => Some(TaskModelType::WorldlabsMarble),
      Some(GenerationModel::WorldlabsMarble0p1Mini) => Some(TaskModelType::WorldlabsMarble0p1Mini),
      Some(GenerationModel::WorldlabsMarble0p1Plus) => Some(TaskModelType::WorldlabsMarble0p1Plus),
      Some(GenerationModel::Midjourney) => Some(TaskModelType::Midjourney), // NB: This is a generic Midjourney model, version unknown.
      Some(GenerationModel::Midjourney7) => Some(TaskModelType::Midjourney7),
      Some(GenerationModel::Midjourney7Niji) => Some(TaskModelType::Midjourney7Niji),
      Some(GenerationModel::Midjourney8) => Some(TaskModelType::Midjourney8),

      // TODO: These seem wrong -
      Some(GenerationModel::Kling1_6) => Some(TaskModelType::Kling16Pro), // NB: `VideoModel::Kling16Pro`.
      Some(GenerationModel::Kling2_0) => None, // TODO: unused elsewhere?
      Some(GenerationModel::Sora) => None, // TODO: unused elsewhere?
    };

    create_task(CreateTaskArgs {
      db: task_database.get_connection(),
      status: TaskStatus::Pending,
      task_type: self.task_type,
      model_type,
      provider: self.provider,
      provider_job_id: self.provider_job_id.as_deref(),
      queue_status_url: self.maybe_queue_status_url.as_deref(),
      queue_response_url: self.maybe_queue_response_url.as_deref(),
      prompt_token: self.maybe_prompt_token.as_ref(),
      frontend_caller,
      frontend_subscriber_id,
      frontend_subscriber_payload,
    }).await
  }
}
