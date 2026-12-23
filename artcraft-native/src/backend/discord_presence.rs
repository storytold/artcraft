//! Discord Rich Presence integration for `artcraft-native`.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use discord_rich_presence::activity::{Activity, ActivityType, Assets, Timestamps};
use discord_rich_presence::{DiscordIpc, DiscordIpcClient};
use log::{debug, info};
use tokio::runtime::Handle;
use tokio::sync::{oneshot, watch};

use crate::shell::Page;

const DISCORD_APP_ID: &str = "1366596912593113138";
const DISCORD_ARTCRAFT_LOGO_SPIN: &str = "https://getartcraft.com/discord-status-icons/artcraft-a-spin-512x512.webp";
const IPC_TIMEOUT: Duration = Duration::from_secs(5);
const RECONNECT_DELAY: Duration = Duration::from_secs(10);
const REFRESH_INTERVAL: Duration = Duration::from_secs(60);
const NAV_DEBOUNCE: Duration = Duration::from_secs(1);
const MAX_IN_FLIGHT: usize = 2;

static IN_FLIGHT: AtomicUsize = AtomicUsize::new(0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PresenceState {
  pub enabled: bool,
  pub page: Page,
  pub started_at_ms: i64,
}

impl PresenceState {
  pub fn new(enabled: bool, page: Page) -> Self {
    Self { enabled, page, started_at_ms: now_unix_millis() }
  }
}

pub struct DiscordPresence {
  tx: watch::Sender<PresenceState>,
}

impl DiscordPresence {
  pub fn spawn(rt: &Handle, initial: PresenceState) -> Self {
    Self::spawn_with(rt, initial, || Box::new(DiscordIpcClient::new(DISCORD_APP_ID)), IPC_TIMEOUT, RECONNECT_DELAY, NAV_DEBOUNCE, None)
  }

  fn spawn_with<F>(
    rt: &Handle,
    initial: PresenceState,
    make_client: F,
    ipc_timeout: Duration,
    reconnect_delay: Duration,
    nav_debounce: Duration,
    disabled_tx: Option<std::sync::mpsc::Sender<()>>,
  ) -> Self
  where
    F: Fn() -> Box<dyn IpcClient> + Send + Sync + 'static,
  {
    let (tx, rx) = watch::channel(initial);
    rt.spawn(run_loop(rx, make_client, ipc_timeout, reconnect_delay, nav_debounce, disabled_tx));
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

trait IpcClient: Send {
  fn connect(&mut self) -> Result<(), String>;
  fn set_activity(&mut self, state: PresenceState) -> Result<(), String>;
  fn clear_and_close(&mut self);
}

impl IpcClient for DiscordIpcClient {
  fn connect(&mut self) -> Result<(), String> {
    DiscordIpc::connect(self).map_err(|err| format!("{err:?}"))
  }

  fn set_activity(&mut self, state: PresenceState) -> Result<(), String> {
    let details = page_details(state.page);
    let assets = Assets::new().large_image(DISCORD_ARTCRAFT_LOGO_SPIN).large_text("https://GetArtCraft.com");
    let activity = Activity::new()
      .state("GetArtCraft.com")
      .details(details)
      .activity_type(ActivityType::Playing)
      .timestamps(Timestamps::new().start(state.started_at_ms))
      .assets(assets);
    DiscordIpc::set_activity(self, activity).map_err(|err| format!("{err:?}"))
  }

  fn clear_and_close(&mut self) {
    let _ = DiscordIpc::clear_activity(self);
    let _ = DiscordIpc::close(self);
  }
}

struct InFlightGuard;

impl InFlightGuard {
  fn try_acquire() -> Option<Self> {
    IN_FLIGHT
      .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| (n < MAX_IN_FLIGHT).then_some(n + 1))
      .ok()
      .map(|_| Self)
  }
}

impl Drop for InFlightGuard {
  fn drop(&mut self) {
    IN_FLIGHT.fetch_sub(1, Ordering::Relaxed);
  }
}

fn now_unix_millis() -> i64 {
  chrono::Utc::now().timestamp_millis()
}

/// Runs a blocking Discord IPC operation on a detached OS thread so a stalled
/// handshake or socket read never blocks Tokio's blocking pool or runtime shutdown.
fn spawn_ipc<T, F>(op: F) -> Option<oneshot::Receiver<T>>
where
  T: Send + 'static,
  F: FnOnce() -> T + Send + 'static,
{
  let guard = InFlightGuard::try_acquire()?;
  let (tx, rx) = oneshot::channel();
  if let Err(err) = std::thread::Builder::new().name("discord-ipc".into()).spawn(move || {
    let _guard = guard;
    let _ = tx.send(op());
  }) {
    debug!("Failed to spawn Discord IPC thread: {err}");
    return None;
  }
  Some(rx)
}

async fn connect_with_cancel<F>(rx: &watch::Receiver<PresenceState>, make_client: &F, ipc_timeout: Duration) -> Option<Box<dyn IpcClient>>
where
  F: Fn() -> Box<dyn IpcClient> + Send + Sync + 'static,
{
  let mut client = make_client();
  let ipc_rx = spawn_ipc(move || client.connect().map(|()| client))?;
  let mut disable_rx = rx.clone();

  tokio::select! {
    res = tokio::time::timeout(ipc_timeout, ipc_rx) => match res {
      Ok(Ok(Ok(client))) => {
        info!("Connected to Discord IPC");
        Some(client)
      },
      Ok(Ok(Err(err))) => {
        debug!("Discord IPC not available: {err}");
        None
      },
      Ok(Err(_)) => None,
      Err(_) => {
        debug!("Discord IPC connect timed out");
        None
      },
    },
    _ = disable_rx.wait_for(|s| !s.enabled) => None,
  }
}

async fn update_activity_with_cancel(
  rx: &watch::Receiver<PresenceState>,
  mut client: Box<dyn IpcClient>,
  state: PresenceState,
  ipc_timeout: Duration,
) -> Result<Box<dyn IpcClient>, String> {
  let Some(ipc_rx) = spawn_ipc(move || {
    let res = client.set_activity(state);
    res.map(|()| client)
  }) else {
    return Err("Discord IPC thread limit reached".into());
  };
  let mut disable_rx = rx.clone();

  tokio::select! {
    res = tokio::time::timeout(ipc_timeout, ipc_rx) => match res {
      Ok(Ok(Ok(client))) => Ok(client),
      Ok(Ok(Err(err))) => Err(err),
      Ok(Err(_)) => Err("IPC thread exited".into()),
      Err(_) => Err("Discord IPC update timed out".into()),
    },
    _ = disable_rx.wait_for(|s| !s.enabled) => Err("Discord Rich Presence disabled".into()),
  }
}

fn close_client_detached(mut client: Box<dyn IpcClient>) {
  let _ = spawn_ipc(move || client.clear_and_close());
}

async fn run_loop<F>(
  mut rx: watch::Receiver<PresenceState>,
  make_client: F,
  ipc_timeout: Duration,
  reconnect_delay: Duration,
  nav_debounce: Duration,
  disabled_tx: Option<std::sync::mpsc::Sender<()>>,
)
where
  F: Fn() -> Box<dyn IpcClient> + Send + Sync + 'static,
{
  loop {
    let state = *rx.borrow_and_update();
    if !state.enabled {
      if let Some(tx) = &disabled_tx {
        let _ = tx.send(());
      }
      if rx.changed().await.is_err() {
        return;
      }
      continue;
    }

    let Some(mut client) = connect_with_cancel(&rx, &make_client, ipc_timeout).await else {
      if !rx.borrow().enabled {
        continue;
      }
      tokio::select! {
        res = rx.changed() => {
          if res.is_err() { return; }
        }
        () = tokio::time::sleep(reconnect_delay) => {}
      }
      continue;
    };

    loop {
      let state = *rx.borrow_and_update();
      if !state.enabled {
        close_client_detached(client);
        break;
      }

      match update_activity_with_cancel(&rx, client, state, ipc_timeout).await {
        Ok(returned_client) => {
          client = returned_client;
        },
        Err(err) => {
          debug!("Discord IPC update failed: {err}");
          if !rx.borrow().enabled {
            break;
          }
          tokio::select! {
            res = rx.changed() => {
              if res.is_err() { return; }
            }
            () = tokio::time::sleep(reconnect_delay) => {}
          }
          break;
        },
      }

      tokio::select! {
        res = rx.changed() => {
          if res.is_err() {
            close_client_detached(client);
            return;
          }
          // Debounce rapid page switches unless the user disabled Rich Presence.
          if rx.borrow().enabled && !nav_debounce.is_zero() {
            tokio::select! {
              _ = rx.wait_for(|s| !s.enabled) => {}
              () = tokio::time::sleep(nav_debounce) => {}
            }
          }
        }
        () = tokio::time::sleep(REFRESH_INTERVAL) => {}
      }
    }
  }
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
  use std::sync::mpsc;
  use std::sync::{Arc, Condvar, Mutex};
  use std::time::Instant;

  use super::*;

  struct HangingIpc {
    entered_tx: mpsc::Sender<()>,
    gate: Arc<(Mutex<bool>, Condvar)>,
  }

  impl IpcClient for HangingIpc {
    fn connect(&mut self) -> Result<(), String> {
      let _ = self.entered_tx.send(());
      let (lock, cvar) = &*self.gate;
      let mut released = lock.lock().expect("lock");
      while !*released {
        released = cvar.wait(released).expect("wait");
      }
      Err("released".into())
    }

    fn set_activity(&mut self, _state: PresenceState) -> Result<(), String> {
      Ok(())
    }

    fn clear_and_close(&mut self) {}
  }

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

  #[test]
  fn presence_state_uses_millisecond_timestamp() {
    let state = PresenceState::new(true, Page::CreateImage);
    // Millisecond Unix timestamps since 2020 are > 1.5e12 (seconds are ~1.7e9).
    assert!(state.started_at_ms > 1_500_000_000_000);
  }

  #[test]
  fn stalled_handshake_does_not_block_disable_or_runtime_shutdown() {
    let gate = Arc::new((Mutex::new(false), Condvar::new()));
    let (entered_tx, entered_rx) = mpsc::channel();
    let (disabled_tx, disabled_rx) = mpsc::channel();
    let gate_clone = gate.clone();

    let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(1).enable_all().build().expect("runtime");
    let presence = DiscordPresence::spawn_with(
      rt.handle(),
      PresenceState::new(true, Page::CreateImage),
      move || Box::new(HangingIpc { entered_tx: entered_tx.clone(), gate: gate_clone.clone() }),
      Duration::from_secs(30),
      Duration::from_secs(30),
      Duration::ZERO,
      Some(disabled_tx),
    );

    entered_rx.recv_timeout(Duration::from_secs(2)).expect("connect should enter");

    // Disabling must cancel the stalled 30s connect immediately while the runtime stays alive.
    presence.update(false, Page::Library);
    disabled_rx.recv_timeout(Duration::from_secs(2)).expect("loop should process disablement");

    let start = Instant::now();
    drop(presence);
    drop(rt);
    assert!(start.elapsed() < Duration::from_secs(2), "shutdown hung on stalled handshake");

    // Release the detached thread so the test process exits cleanly.
    let (lock, cvar) = &*gate;
    *lock.lock().expect("lock") = true;
    cvar.notify_all();
  }
}
