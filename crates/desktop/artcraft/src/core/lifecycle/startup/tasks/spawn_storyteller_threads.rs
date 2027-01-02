use crate::core::state::app_env_configs::app_env_configs::AppEnvConfigs;
use crate::core::state::task_database::TaskDatabase;
use crate::services::storyteller::state::storyteller_credential_manager::StorytellerCredentialManager;
use crate::services::storyteller::threads::storyteller_task_polling_thread::storyteller_task_polling_thread::storyteller_task_polling_thread;
use errors::AnyhowResult;
use tauri::AppHandle;

pub fn spawn_storyteller_threads(
  app: &AppHandle,
  app_env_configs: &AppEnvConfigs,
  task_database: &TaskDatabase,
  storyteller_creds_manager: &StorytellerCredentialManager,
) -> AnyhowResult<()> {
  // Poll pending jobs without starting the separate signed-in activity reporter.
  tauri::async_runtime::spawn(storyteller_task_polling_thread(
    app.clone(),
    app_env_configs.clone(),
    task_database.clone(),
    storyteller_creds_manager.clone(),
  ));

  Ok(())
}
