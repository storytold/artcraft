//! Discord Rich Presence integration for `artcraft-native`.

use std::time::Duration;

use discord_rich_presence::activity::{Activity, ActivityType, Assets, Timestamps};
use discord_rich_presence::{DiscordIpc, DiscordIpcClient};
use log::{debug, info};
use tokio::runtime::Handle;
use tokio::sync::watch;

use crate::shell::Page;

const DISCORD_APP_ID: &str = "1366596912593113138";
const DISCORD_ARTCRAFT_LOGO_SPIN: &str = "https://getartcraft.com/discord-status-icons/artcraft-a-spin-512x512.webp";
const RECONNECT_DELAY: Duration = Duration::from_secs(10);
const REFRESH_INTERVAL: Duration = Duration::from_secs(60);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PresenceState {
  pub enabled: bool,
  pub page: Page,
  pub started_at: i64,
}

impl PresenceState {
  pub fn new(enabled: bool, page: Page) -> Self {
    Self { enabled, page, started_at: chrono::Utc::now().timestamp() }
  }
}

pub struct DiscordPresence {
  tx: watch::Sender<PresenceState>,
}

impl DiscordPresence {
  pub fn spawn(rt: &Handle, initial: PresenceState) -> Self {
    let (tx, rx) = watch::channel(initial);
    rt.spawn(run_loop(rx));
    Self { tx }
  }

  pub fn update(&self, enabled: bool, page: Page) {
    self.tx.send_if_modified(|state| {
      if state.enabled == enabled && state.page == page {
        return false;
      }
      state.enabled = enabled;
      state.page = page;
      true
    });
  }
}

async fn run_loop(mut rx: watch::Receiver<PresenceState>) {
  loop {
    let state = *rx.borrow_and_update();
    if !state.enabled {
      if rx.changed().await.is_err() {
        return;
      }
      continue;
    }

    let connect_result = tokio::task::spawn_blocking(|| {
      let mut client = DiscordIpcClient::new(DISCORD_APP_ID);
      client.connect().map(|()| client)
    })
    .await;

    let mut client = match connect_result {
      Ok(Ok(client)) => {
        info!("Connected to Discord IPC");
        client
      },
      Ok(Err(err)) => {
        debug!("Discord IPC not available: {err:?}");
        tokio::select! {
          res = rx.changed() => {
            if res.is_err() { return; }
          }
          () = tokio::time::sleep(RECONNECT_DELAY) => {}
        }
        continue;
      },
      Err(_) => return,
    };

    loop {
      let state = *rx.borrow_and_update();
      if !state.enabled {
        let _ = tokio::task::spawn_blocking(move || {
          let _ = client.clear_activity();
          let _ = client.close();
        })
        .await;
        break;
      }

      let update_result = tokio::task::spawn_blocking(move || {
        let res = apply_activity(&mut client, state);
        (client, res)
      })
      .await;

      match update_result {
        Ok((returned_client, Ok(()))) => {
          client = returned_client;
        },
        Ok((mut returned_client, Err(err))) => {
          debug!("Discord IPC update failed: {err:?}");
          let _ = tokio::task::spawn_blocking(move || {
            let _ = returned_client.close();
          })
          .await;
          tokio::time::sleep(RECONNECT_DELAY).await;
          break;
        },
        Err(_) => return,
      }

      tokio::select! {
        res = rx.changed() => {
          if res.is_err() {
            let _ = tokio::task::spawn_blocking(move || {
              let _ = client.clear_activity();
              let _ = client.close();
            }).await;
            return;
          }
        }
        () = tokio::time::sleep(REFRESH_INTERVAL) => {}
      }
    }
  }
}

fn apply_activity(client: &mut DiscordIpcClient, state: PresenceState) -> Result<(), discord_rich_presence::error::Error> {
  let details = page_details(state.page);
  let assets = Assets::new().large_image(DISCORD_ARTCRAFT_LOGO_SPIN).large_text("https://GetArtCraft.com");
  let activity = Activity::new()
    .state("GetArtCraft.com")
    .details(details)
    .activity_type(ActivityType::Playing)
    .timestamps(Timestamps::new().start(state.started_at))
    .assets(assets);
  client.set_activity(activity)
}

fn page_details(page: Page) -> &'static str {
  match page {
    Page::Home => "Browsing Home",
    Page::CreateImage => "Creating Images",
    Page::CreateVideo => "Creating Videos",
    Page::CreateAudio => "Creating Audio",
    Page::Object3d => "Creating 3D Objects",
    Page::World3d => "Creating 3D Worlds",
    Page::EditImage => "Editing Images",
    Page::Stage3d => "Staging 3D Scene",
    Page::VideoEditor => "Editing Video",
    Page::RemoveBackground => "Removing Backgrounds",
    Page::FrameExtractor => "Extracting Frames",
    Page::Library => "Browsing Library",
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn every_page_has_non_empty_details() {
    let pages = [
      Page::Home,
      Page::CreateImage,
      Page::CreateVideo,
      Page::CreateAudio,
      Page::Object3d,
      Page::World3d,
      Page::EditImage,
      Page::Stage3d,
      Page::VideoEditor,
      Page::RemoveBackground,
      Page::FrameExtractor,
      Page::Library,
    ];
    for page in pages {
      assert!(!page_details(page).is_empty());
    }
  }
}
