use crate::core::state::data_dir::trait_data_subdir::DataSubdir;
use std::path::{Path, PathBuf};

#[derive(Clone)]
pub struct AppCredentialsDir {
  path: PathBuf,
}

impl DataSubdir for AppCredentialsDir {
  const DIRECTORY_NAME: &'static str = "credentials";

  fn new_from<P: AsRef<Path>> (dir: P) -> Self {
    Self {
      path: dir.as_ref().to_path_buf(),
    }
  }

  fn path(&self) -> &Path {
    &self.path
  }

  #[cfg(unix)]
  fn get_or_create_in_root_dir<P: AsRef<Path>>(root_dir: P) -> anyhow::Result<Self> {
    use anyhow::{ensure, Context};
    use std::fs::{DirBuilder, OpenOptions, Permissions};
    use std::io::ErrorKind;
    use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};

    const OWNER_ONLY: u32 = 0o700;
    let path = root_dir.as_ref().join(Self::DIRECTORY_NAME);
    if let Err(err) = DirBuilder::new().mode(OWNER_ONLY).create(&path) {
      if err.kind() != ErrorKind::AlreadyExists {
        return Err(err).context("Could not create the credentials directory");
      }
    }

    // The default DataSubdir implementation canonicalizes first. Open the directory
    // itself so a link cannot redirect a permissions change to another folder.
    let directory = OpenOptions::new()
      .read(true)
      .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW)
      .open(&path)
      .context("Could not open the credentials directory directly")?;
    let mode = || directory.metadata().map(|metadata| metadata.permissions().mode() & 0o7777);
    if mode()? != OWNER_ONLY {
      directory.set_permissions(Permissions::from_mode(OWNER_ONLY))?;
      ensure!(mode()? == OWNER_ONLY, "Could not restrict the credentials directory to its owner");
    }

    // Only attempt migration after securing the directory. A locked or
    // concurrently removed file must not prevent opening other accounts.
    for entry in std::fs::read_dir(&path)? {
      if let Err(error) = entry.and_then(Self::tighten_existing_file) {
        log::warn!("Could not restrict an existing credential file: {error}");
      }
    }
    Ok(Self::new_from(path))
  }
}

impl AppCredentialsDir {
  // Earlier versions could leave regular files readable through other links.
  #[cfg(unix)]
  fn tighten_existing_file(entry: std::fs::DirEntry) -> std::io::Result<()> {
    use std::fs::{OpenOptions, Permissions};
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};

    if !entry.file_type()?.is_file() || entry.metadata()?.permissions().mode() & 0o077 == 0 {
      return Ok(());
    }

    // Don't follow a link or block on a special file if an entry changed.
    let file = OpenOptions::new()
      .read(true)
      .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
      .open(entry.path())?;
    let metadata = file.metadata()?;
    if metadata.is_file() {
      // Preserve read-only files and never grant new owner permissions.
      let owner_mode = metadata.permissions().mode() & 0o600;
      file.set_permissions(Permissions::from_mode(owner_mode))?;
    }
    Ok(())
  }

  pub fn get_grok_state_path(&self) -> PathBuf {
    self.path.join("grok_state.json")
  }

  pub fn get_grok_cookies_path(&self) -> PathBuf {
    self.path.join("grok_cookies.txt")
  }
  
  pub fn get_sora_cookie_file_path(&self) -> PathBuf {
    self.path.join("sora_cookies.txt")
  }

  pub fn get_sora_bearer_token_file_path(&self) -> PathBuf {
    self.path.join("sora_bearer_token.txt")
  }

  #[deprecated(note="use the new sentinel token methods")]
  pub fn get_sora_legacy_sentinel_file_path(&self) -> PathBuf {
    self.path.join("sora_sentinel.txt")
  }

  pub fn get_sora_sentinel_token_file_path(&self) -> PathBuf {
    self.path.join("sora_sentinel_token_store.json")
  }

  pub fn get_storyteller_avt_cookie_file_path(&self) -> PathBuf {
    self.path.join("artcraft_avt.txt")
  }
  
  pub fn get_storyteller_session_cookie_file_path(&self) -> PathBuf {
    self.path.join("artcraft_session.txt")
  }

  pub fn get_fal_api_key_file_path(&self) -> PathBuf {
    self.path.join("fal_api_key.txt")
  }

  pub fn get_midjourney_credential_path(&self) -> PathBuf {
    self.path.join("midjourney_cookies.toml")
  }

  pub fn get_midjourney_state_path(&self) -> PathBuf {
    self.path.join("midjourney_state.json")
  }

  pub fn get_worldlabs_state_path(&self) -> PathBuf {
    self.path.join("worldlabs_state.json")
  }

  pub fn get_worldlabs_cookies_path(&self) -> PathBuf {
    self.path.join("worldlabs_cookies.txt")
  }

  pub fn get_worldlabs_bearer_path(&self) -> PathBuf {
    self.path.join("worldlabs_bearer.txt")
  }

  pub fn get_worldlabs_refresh_path(&self) -> PathBuf {
    self.path.join("worldlabs_refresh.txt")
  }
}

#[cfg(all(test, unix))]
mod tests {
  use super::AppCredentialsDir;
  use crate::core::state::data_dir::trait_data_subdir::DataSubdir;
  use std::fs;
  use std::os::unix::fs::{symlink, PermissionsExt};
  use std::path::Path;

  #[test]
  fn creates_a_private_credentials_directory() {
    let root = tempfile::tempdir().unwrap();
    let dir = AppCredentialsDir::get_or_create_in_root_dir(root.path()).unwrap();
    assert_eq!(mode(dir.path()), 0o700);
  }

  #[test]
  fn tightens_an_existing_directory_without_replacing_its_contents() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join(AppCredentialsDir::DIRECTORY_NAME);
    fs::create_dir(&dir).unwrap();
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).unwrap();
    let marker = dir.join("marker");
    fs::write(&marker, b"keep").unwrap();

    let reopened = AppCredentialsDir::get_or_create_in_root_dir(root.path()).unwrap();
    assert_eq!(mode(reopened.path()), 0o700);
    assert_eq!(fs::read(marker).unwrap(), b"keep");
  }

  #[test]
  fn refuses_a_redirected_credentials_directory_without_changing_its_target() {
    let root = tempfile::tempdir().unwrap();
    let target = root.path().join("other");
    fs::create_dir(&target).unwrap();
    fs::set_permissions(&target, fs::Permissions::from_mode(0o755)).unwrap();
    symlink(&target, root.path().join(AppCredentialsDir::DIRECTORY_NAME)).unwrap();

    assert!(AppCredentialsDir::get_or_create_in_root_dir(root.path()).is_err());
    assert_eq!(mode(&target), 0o755);
  }

  #[test]
  fn refuses_a_file_in_place_of_the_credentials_directory() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join(AppCredentialsDir::DIRECTORY_NAME), b"keep").unwrap();
    assert!(AppCredentialsDir::get_or_create_in_root_dir(root.path()).is_err());
  }

  #[test]
  fn upgrades_existing_files_without_following_links_or_granting_write_access() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join(AppCredentialsDir::DIRECTORY_NAME);
    fs::create_dir(&dir).unwrap();
    let existing = dir.join("existing");
    let read_only = dir.join("read-only");
    let outside = root.path().join("outside");
    for (path, permissions) in [(&existing, 0o644), (&read_only, 0o444), (&outside, 0o644)] {
      fs::write(path, b"unchanged").unwrap();
      fs::set_permissions(path, fs::Permissions::from_mode(permissions)).unwrap();
    }
    let alias = root.path().join("alias");
    fs::hard_link(&existing, &alias).unwrap();
    fs::create_dir(dir.join("nested")).unwrap();
    symlink(&outside, dir.join("link")).unwrap();

    AppCredentialsDir::get_or_create_in_root_dir(root.path()).unwrap();
    assert_eq!(mode(&existing), 0o600);
    assert_eq!(mode(&alias), 0o600);
    assert_eq!(mode(&read_only), 0o400);
    assert_eq!(mode(&outside), 0o644);
    assert_eq!(fs::read(existing).unwrap(), b"unchanged");
  }

  #[test]
  fn an_unreadable_legacy_entry_does_not_block_startup() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join(AppCredentialsDir::DIRECTORY_NAME);
    fs::create_dir(&dir).unwrap();
    let file = dir.join("unreadable");
    fs::write(&file, b"marker").unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o004)).unwrap();

    let reopened = AppCredentialsDir::get_or_create_in_root_dir(root.path()).unwrap();
    assert_eq!(mode(reopened.path()), 0o700);
  }

  fn mode(path: &Path) -> u32 {
    fs::metadata(path).unwrap().permissions().mode() & 0o7777
  }
}
