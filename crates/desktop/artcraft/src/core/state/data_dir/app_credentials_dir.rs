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
  fn get_or_create_dir<P: AsRef<Path>>(dir: P) -> anyhow::Result<Self> {
    use anyhow::{ensure, Context};
    use std::fs::{DirBuilder, OpenOptions, Permissions};
    use std::io::ErrorKind;
    use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};

    const OWNER_ONLY: u32 = 0o700;
    let path = dir.as_ref();
    if let Err(err) = DirBuilder::new().mode(OWNER_ONLY).create(path) {
      if err.kind() != ErrorKind::AlreadyExists {
        return Err(err).context("Could not create the credentials directory");
      }
    }

    // The default DataSubdir implementation canonicalizes first. Open the directory
    // itself so a link cannot redirect a permissions change to another folder.
    let directory = OpenOptions::new()
      .read(true)
      .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW)
      .open(path)
      .context("Could not open the credentials directory directly")?;
    let mode = || directory.metadata().map(|metadata| metadata.permissions().mode() & 0o7777);
    if mode()? != OWNER_ONLY {
      directory.set_permissions(Permissions::from_mode(OWNER_ONLY))?;
      ensure!(mode()? == OWNER_ONLY, "Could not restrict the credentials directory to its owner");
    }

    Ok(Self::new_from(path))
  }
}

impl AppCredentialsDir {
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

  fn mode(path: &Path) -> u32 {
    fs::metadata(path).unwrap().permissions().mode() & 0o7777
  }
}
