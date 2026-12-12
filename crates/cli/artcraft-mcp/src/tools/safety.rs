use std::collections::{HashMap, VecDeque};
use std::ffi::OsStr;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};

use anyhow::{anyhow, bail, Result};
use log::info;
use serde_json::Value;
use tokio::io::AsyncReadExt;

// Upload size caps by media kind.
pub const MAX_UPLOAD_IMAGE_BYTES: u64 = 50 * 1024 * 1024;
pub const MAX_UPLOAD_VIDEO_BYTES: u64 = 512 * 1024 * 1024;
pub const MAX_UPLOAD_AUDIO_BYTES: u64 = 100 * 1024 * 1024;
pub const MAX_DOWNLOAD_BYTES: u64 = 512 * 1024 * 1024;
pub const MAX_FILENAME_LEN: usize = 128;

pub const IMAGE_EXTENSIONS: &[&str] = &["png", "jpg", "jpeg", "webp", "gif", "bmp", "avif"];
pub const VIDEO_EXTENSIONS: &[&str] = &["mp4", "mov", "webm", "mkv", "m4v"];
pub const AUDIO_EXTENSIONS: &[&str] = &["mp3", "wav", "ogg", "flac", "m4a", "aac", "opus"];

const RATE_WINDOW: Duration = Duration::from_secs(60);
const RATE_MAX_CALLS: usize = 10;
const MAX_TEXT_FIELD_LEN: usize = 4000;
const MAX_IDEMPOTENCY_TOKEN_LEN: usize = 128;

static RATE_LIMITER: Mutex<Option<HashMap<String, VecDeque<Instant>>>> = Mutex::new(None);

/// Require an explicit `confirm: true` argument for paid, destructive,
/// privacy-changing, or local-file-reading actions.
pub fn require_confirm(arguments: &Value, action_description: &str) -> Result<()> {
  match arguments.get("confirm").and_then(|v| v.as_bool()) {
    Some(true) => Ok(()),
    _ => Err(anyhow!("Confirmation required: {}. Re-run with \"confirm\": true after the user approves.", action_description)),
  }
}

/// Optional client-supplied idempotency token; falls back to a fresh UUID so
/// retries with the same key cannot duplicate paid work.
pub fn idempotency_token(arguments: &Value) -> Result<String> {
  match arguments.get("idempotency_token") {
    // A non-string token is a caller error, not an absent token: silently
    // substituting a fresh UUID would defeat the dedupe the caller asked for.
    Some(v) if !v.is_string() && !v.is_null() => bail!("idempotency_token must be a string"),
    None | Some(Value::Null) => Ok(uuid::Uuid::new_v4().to_string()),
    Some(v) => {
      let t = v.as_str().unwrap_or_default().trim();
      if t.is_empty() || t.len() > MAX_IDEMPOTENCY_TOKEN_LEN {
        bail!("idempotency_token must be 1-{} characters", MAX_IDEMPOTENCY_TOKEN_LEN);
      }
      if !t.chars().all(|c| c.is_ascii_graphic()) {
        bail!("idempotency_token must contain only printable ASCII characters");
      }
      Ok(t.to_string())
    },
  }
}

pub fn bounded_u64(args: &Value, name: &str, min: u64, max: u64) -> Result<Option<u64>> {
  match args.get(name) {
    None | Some(Value::Null) => Ok(None),
    Some(v) => {
      let n = v.as_u64().ok_or_else(|| anyhow!("{} must be an integer", name))?;
      if n < min || n > max {
        bail!("{} must be between {} and {} (got {})", name, min, max, n);
      }
      Ok(Some(n))
    },
  }
}

pub fn bounded_f64(args: &Value, name: &str, min: f64, max: f64) -> Result<Option<f64>> {
  match args.get(name) {
    None | Some(Value::Null) => Ok(None),
    Some(v) => {
      let n = v.as_f64().ok_or_else(|| anyhow!("{} must be a number", name))?;
      if !n.is_finite() || n < min || n > max {
        bail!("{} must be between {} and {} (got {})", name, min, max, n);
      }
      Ok(Some(n))
    },
  }
}

pub fn bounded_str<'a>(args: &'a Value, name: &str, max_len: usize) -> Result<Option<&'a str>> {
  match args.get(name) {
    None | Some(Value::Null) => Ok(None),
    Some(v) => {
      let s = v.as_str().ok_or_else(|| anyhow!("{} must be a string", name))?;
      if s.len() > max_len {
        bail!("{} exceeds maximum length of {} characters", name, max_len)
      }
      Ok(Some(s))
    },
  }
}

/// Strict optional bool arg: absent/null -> None, bool -> Some,
/// present-but-wrong-type -> Err.
pub fn opt_bool(args: &Value, name: &str) -> Result<Option<bool>> {
  match args.get(name) {
    None | Some(Value::Null) => Ok(None),
    Some(v) => v.as_bool().map(Some).ok_or_else(|| anyhow!("{} must be a boolean", name)),
  }
}

pub fn bounded_array<'a>(args: &'a Value, name: &str, max_items: usize) -> Result<Option<&'a Vec<Value>>> {
  match args.get(name) {
    None | Some(Value::Null) => Ok(None),
    Some(v) => {
      let arr = v.as_array().ok_or_else(|| anyhow!("{} must be an array", name))?;
      if arr.len() > max_items {
        bail!("{} allows at most {} items (got {})", name, max_items, arr.len());
      }
      Ok(Some(arr))
    },
  }
}

/// Validate a caller-supplied download filename: must be a single safe path
/// component (no separators, no `..`, no absolute paths, printable name).
pub fn validate_filename_component(name: &str) -> Result<()> {
  if name.is_empty() || name.len() > MAX_FILENAME_LEN {
    bail!("filename must be 1-{} characters", MAX_FILENAME_LEN);
  }
  if name.chars().all(|c| c == '.') {
    bail!("filename '{}' is not allowed", name);
  }
  if name.chars().any(|c| c.is_control()) {
    bail!("filename contains control characters");
  }
  // Path::components() only splits on the platform separator — on Unix,
  // "sub\dir.png" and "C:\Windows\x.dll" are single valid components.
  // Reject both separators and drive-letter colons explicitly.
  if name.contains('/') || name.contains('\\') || name.contains(':') {
    bail!("filename must be a plain file name without directories");
  }
  let path = Path::new(name);
  if path.is_absolute() {
    bail!("filename must not be an absolute path");
  }
  let mut components = path.components();
  match (components.next(), components.next()) {
    (Some(Component::Normal(_)), None) => Ok(()),
    _ => bail!("filename must be a plain file name without directories"),
  }
}

/// Automation roots configured at startup (app-agents rule 18): the binary
/// refuses to run without them and every tool-facing file access must stay
/// inside. Reads are allowed under the read root or the write root (a
/// downloaded file can be re-uploaded); writes only under the write root.
/// The binary's own config and credential files (auth.rs) are outside the
/// sandbox by design — the roots confine caller-driven file access.
#[derive(Clone)]
struct AutomationRoots {
  read: PathBuf,
  write: PathBuf,
  /// The roots as configured, before canonicalization — kept so the early
  /// lexical outside-root check also accepts paths spelled through an alias
  /// (symlink/junction) that canonicalizes back inside the root.
  read_given: PathBuf,
  write_given: PathBuf,
  read_dir: Arc<cap_std::fs::Dir>,
  write_dir: Arc<cap_std::fs::Dir>,
}

impl AutomationRoots {
  fn new(read_root: &Path, write_root: &Path) -> Result<Self> {
    std::fs::create_dir_all(read_root)?;
    std::fs::create_dir_all(write_root)?;
    let read = read_root.canonicalize().map_err(|e| anyhow!("automation read root does not resolve: {}", e))?;
    let write = write_root.canonicalize().map_err(|e| anyhow!("automation write root does not resolve: {}", e))?;
    let read_dir = cap_std::fs::Dir::open_ambient_dir(&read, cap_std::ambient_authority()).map_err(|e| anyhow!("cannot open automation read root {}: {}", read.display(), e))?;
    let write_dir = cap_std::fs::Dir::open_ambient_dir(&write, cap_std::ambient_authority()).map_err(|e| anyhow!("cannot open automation write root {}: {}", write.display(), e))?;
    Ok(Self { read, write, read_given: read_root.to_path_buf(), write_given: write_root.to_path_buf(), read_dir: Arc::new(read_dir), write_dir: Arc::new(write_dir) })
  }
}

static AUTOMATION_ROOTS: RwLock<Option<AutomationRoots>> = RwLock::new(None);

/// Set the automation roots the entry point was launched with. Both
/// directories are created if missing, canonicalized, and opened; the retained
/// directory handles are the trust anchors for later sandboxed traversal.
/// `main` calls this once before serving.
pub fn set_automation_roots(read_root: &Path, write_root: &Path) -> Result<()> {
  let roots = AutomationRoots::new(read_root, write_root)?;
  let mut guard = AUTOMATION_ROOTS.write().map_err(|_| anyhow!("automation roots lock poisoned"))?;
  *guard = Some(roots);
  Ok(())
}

fn automation_roots() -> Result<AutomationRoots> {
  AUTOMATION_ROOTS.read().map_err(|_| anyhow!("automation roots lock poisoned"))?.clone().ok_or_else(|| anyhow!("automation roots are not configured; the server must be launched with --automation-read-root and --automation-write-root"))
}

/// Lexically normalize `path` without filesystem access: drop `.` components
/// and resolve `..` against preceding components, refusing a `..` that climbs
/// above the filesystem root.
fn normalize_path(path: &Path) -> Result<PathBuf> {
  let mut out = PathBuf::new();
  for component in path.components() {
    match component {
      Component::CurDir => {},
      Component::ParentDir => match out.components().next_back() {
        Some(Component::Normal(_)) => {
          out.pop();
        },
        _ => bail!("path '{}' escapes above the filesystem root", path.display()),
      },
      c => out.push(c.as_os_str()),
    }
  }
  Ok(out)
}

/// The form used when comparing a caller-supplied path against the
/// canonicalized automation roots without touching the filesystem: lexically
/// normalized, with the Windows `\\?\` verbatim prefix dropped so a canonical
/// root and a plain `C:\...` path compare under the same prefix.
fn comparable_path(path: &Path) -> PathBuf {
  let normalized = normalize_path(path).unwrap_or_else(|_| path.to_path_buf());
  match normalized.as_os_str().to_str().and_then(|s| s.strip_prefix(r"\\?\")) {
    Some(rest) => PathBuf::from(rest),
    None => normalized,
  }
}

/// Canonicalize the longest existing prefix of `path` and append the rest, so
/// a not-yet-created path still resolves symlinks in every existing ancestor.
/// The path must already be normalized.
fn canonicalize_lenient(path: &Path) -> Result<PathBuf> {
  let mut missing: Vec<&OsStr> = Vec::new();
  let mut cursor = path;
  loop {
    match cursor.canonicalize() {
      Ok(base) => {
        let mut resolved = base;
        for part in missing.iter().rev() {
          resolved.push(part);
        }
        return Ok(resolved);
      },
      Err(_) => match cursor.file_name() {
        Some(name) => {
          missing.push(name);
          cursor = cursor.parent().ok_or_else(|| anyhow!("path does not resolve: {}", path.display()))?;
        },
        None => bail!("path does not resolve: {}", path.display()),
      },
    }
  }
}

/// Resolve `candidate` against `root` and prove the result stays inside it.
/// Relative candidates are anchored at `root`; absolute ones must already be
/// inside. Symlinks anywhere in the existing chain are resolved.
fn resolve_within_root(root: &Path, candidate: &Path) -> Result<PathBuf> {
  let anchored = if candidate.is_absolute() { candidate.to_path_buf() } else { root.join(candidate) };
  let normalized = normalize_path(&anchored)?;
  let resolved = canonicalize_lenient(&normalized)?;
  if !resolved.starts_with(root) {
    bail!("'{}' is outside the automation root '{}'", candidate.display(), root.display());
  }
  Ok(resolved)
}

/// Resolve a caller-supplied download directory to a canonicalized path
/// inside the automation write root and return it together with a
/// `cap_std::fs::Dir` bound to it. The retained write-root handle is the trust
/// anchor. Traversal to a subdirectory is sandboxed, so an ancestor swapped to
/// a symlink after validation cannot carry the handle (or the directory
/// creation) outside the root. Creates the directory if needed.
pub fn open_download_dir(dir_arg: Option<&str>) -> Result<(PathBuf, cap_std::fs::Dir)> {
  let roots = automation_roots()?;
  let download_dir = resolve_download_dir_in_roots(&roots, dir_arg)?;
  // Guaranteed by resolve_within_root — both paths are canonical and the
  // result was checked to start with the root.
  let rel = download_dir.strip_prefix(&roots.write).map_err(|_| anyhow!("download directory escapes the write root"))?;
  if !rel.as_os_str().is_empty() {
    roots.write_dir.create_dir_all(rel).map_err(|e| anyhow!("cannot create download directory {}: {}", download_dir.display(), e))?;
  }
  let dir = if rel.as_os_str().is_empty() {
    roots.write_dir.as_ref().try_clone().map_err(|e| anyhow!("cannot clone automation write root handle: {}", e))?
  } else {
    roots.write_dir.open_dir(rel).map_err(|e| anyhow!("cannot open download directory {}: {}", download_dir.display(), e))?
  };
  Ok((download_dir, dir))
}

/// `open_download_dir`'s resolution step against caller-supplied roots;
/// tests use this to avoid mutating the global `AUTOMATION_ROOTS`.
/// Resolution is lexical plus canonicalization — it does not create
/// directories and does not defend by itself against swaps after it returns.
fn resolve_download_dir_in_roots(roots: &AutomationRoots, dir_arg: Option<&str>) -> Result<PathBuf> {
  let write_root = &roots.write;
  match dir_arg {
    Some(d) if !d.trim().is_empty() => {
      let d = d.trim();
      if d.len() > 1024 {
        bail!("download_dir is too long");
      }
      resolve_within_root(write_root, Path::new(d))
    },
    _ => Ok(write_root.clone()),
  }
}

/// Join a validated filename to a canonical download dir and prove the result
/// still lives inside it.
pub fn resolve_download_path(download_dir: &Path, filename: &str) -> Result<PathBuf> {
  validate_filename_component(filename)?;
  let normalized = normalize_path(&download_dir.join(filename))?;
  if !normalized.starts_with(download_dir) {
    bail!("resolved path escapes the download directory");
  }
  Ok(normalized)
}

/// Validate a caller-supplied local file for upload: must exist, be a regular
/// file inside an allowed root, have an allow-listed extension, and be under
/// the size cap. Returns the canonicalized path. Tests use this against
/// caller-supplied roots to avoid mutating the global `AUTOMATION_ROOTS`.
fn validate_upload_path_in_roots(roots: &AutomationRoots, path_str: &str, allowed_exts: &[&str], max_bytes: u64) -> Result<PathBuf> {
  if path_str.trim().is_empty() || path_str.len() > 4096 {
    bail!("file_path must be 1-4096 characters");
  }

  let candidate = PathBuf::from(path_str);
  // Reject obviously-outside absolute paths before any filesystem access.
  // The lexical compare only works once both sides share a form: canonical
  // roots carry a `\\?\` verbatim prefix on Windows while callers pass plain
  // `C:\...` paths, so `comparable_path` normalizes and strips it. The
  // canonicalized check below stays authoritative.
  if candidate.is_absolute() {
    let cand = comparable_path(&candidate);
    // Accept any spelling that can land inside: the canonical roots or the
    // roots as configured (an alias path canonicalizing back inside).
    let inside = [&roots.read, &roots.write, &roots.read_given, &roots.write_given].iter().any(|root| cand.starts_with(comparable_path(root)));
    if !inside {
      bail!("file_path is outside the automation roots (not under --automation-read-root or --automation-write-root)");
    }
  }
  let canonical = candidate.canonicalize().map_err(|_| anyhow!("file_path does not exist or cannot be resolved: {}", path_str))?;

  let meta = std::fs::metadata(&canonical)?;
  if !meta.is_file() {
    bail!("file_path is not a regular file: {}", path_str);
  }

  let ext = canonical.extension().and_then(|e| e.to_str()).map(|e| e.to_lowercase()).ok_or_else(|| anyhow!("file has no extension"))?;
  if !allowed_exts.iter().any(|allowed| *allowed == ext) {
    bail!("file extension '.{}' is not allowed; expected one of: {}", ext, allowed_exts.join(", "));
  }

  let size = meta.len();
  if size == 0 {
    bail!("file is empty");
  }
  if size > max_bytes {
    bail!("file is {} bytes; maximum allowed is {} bytes ({:.0} MB)", size, max_bytes, max_bytes as f64 / 1_048_576.0);
  }

  if !(canonical.starts_with(&roots.read) || canonical.starts_with(&roots.write)) {
    bail!("file_path is outside the automation roots (not under --automation-read-root or --automation-write-root)");
  }

  Ok(canonical)
}

/// `validate_upload_path` plus an open of the validated file through the
/// retained automation-root directory handle. Callers read bytes from the
/// returned handle: sandboxed traversal keeps ancestor swaps inside the root,
/// and the identity compare binds the read to the entry that passed
/// validation.
pub async fn open_upload_file(path_str: &str, allowed_exts: &[&str], max_bytes: u64) -> Result<(PathBuf, tokio::fs::File)> {
  let roots = automation_roots()?;
  let canonical = validate_upload_path_in_roots(&roots, path_str, allowed_exts, max_bytes)?;
  let file = open_validated_upload_file(&roots, &canonical, path_str, max_bytes).await?;
  Ok((canonical, file))
}

/// Open an already-validated upload path through the root that contains it.
/// `cap_std::fs::Dir` resolves `rel` beneath the retained handle, so replacing
/// an ancestor with an outside-root symlink cannot redirect the open. The
/// first open is only an identity reference; `symlink_metadata` still rejects
/// a checked leaf symlink, and the second open must resolve to the same file.
async fn open_validated_upload_file(roots: &AutomationRoots, canonical: &Path, path_str: &str, max_bytes: u64) -> Result<tokio::fs::File> {
  let (anchor_path, anchor_dir) = upload_anchor(roots, canonical)?;
  let rel = canonical.strip_prefix(anchor_path).map_err(|_| anyhow!("upload path escapes the automation root"))?;
  if rel.as_os_str().is_empty() {
    bail!("file_path is not a regular file: {}", path_str);
  }
  let reference = anchor_dir.open(rel).map_err(|e| anyhow!("cannot bind reference upload file: {}", e))?;
  let link_handle = same_file::Handle::from_file(reference.into_std()).map_err(|e| anyhow!("cannot bind reference upload file: {}", e))?;
  let link_meta = anchor_dir.symlink_metadata(rel).map_err(|e| anyhow!("cannot inspect upload file: {}", e))?;
  if link_meta.file_type().is_symlink() {
    bail!("file_path is a symlink: {}", path_str);
  }
  // Anything that is not a regular file at the leaf — FIFO, socket, device —
  // either blocks `open` or reads as garbage; reject it by type.
  if !link_meta.file_type().is_file() {
    bail!("file_path is not a regular file: {}", path_str);
  }
  let opened = anchor_dir.open(rel).map_err(|e| anyhow!("cannot open upload file: {}", e))?;
  let file = tokio::fs::File::from_std(opened.into_std());
  if !same_upload_file(&link_handle, &file).await? {
    bail!("file_path changed during validation; refusing to upload: {}", path_str);
  }
  let opened_meta = file.metadata().await?;
  if !opened_meta.is_file() {
    bail!("file_path is not a regular file: {}", path_str);
  }
  if opened_meta.len() == 0 {
    bail!("file is empty");
  }
  if opened_meta.len() > max_bytes {
    bail!("file is {} bytes; maximum allowed is {} bytes ({:.0} MB)", opened_meta.len(), max_bytes, max_bytes as f64 / 1_048_576.0);
  }
  Ok(file)
}

/// Read an opened upload handle while enforcing the size cap during the read,
/// not only at the earlier metadata check. `take` bounds what can be sent even
/// if another writer appends after validation.
pub(crate) async fn read_upload_bytes(file: tokio::fs::File, max_bytes: u64) -> Result<Vec<u8>> {
  let mut bytes = Vec::new();
  file.take(max_bytes.saturating_add(1)).read_to_end(&mut bytes).await?;
  if bytes.len() as u64 > max_bytes {
    bail!("file grew beyond the {} byte upload limit while reading", max_bytes);
  }
  Ok(bytes)
}

/// Choose the retained root handle that owns `canonical`.
fn upload_anchor<'a>(roots: &'a AutomationRoots, canonical: &'a Path) -> Result<(&'a Path, &'a cap_std::fs::Dir)> {
  if canonical.starts_with(&roots.read) {
    return Ok((&roots.read, roots.read_dir.as_ref()));
  }
  if canonical.starts_with(&roots.write) {
    return Ok((&roots.write, roots.write_dir.as_ref()));
  }
  bail!("file_path is outside the automation roots (not under --automation-read-root or --automation-write-root)")
}

/// Compare a `same_file` handle captured at the checked entry with the opened
/// upload file's handle. This supplies the same file identity on unix and
/// Windows without relying on path stability.
async fn same_upload_file(link_handle: &same_file::Handle, file: &tokio::fs::File) -> Result<bool> {
  let opened_clone = file.try_clone().await.map_err(|e| anyhow!("cannot duplicate opened upload file: {}", e))?;
  let opened_handle = same_file::Handle::from_file(opened_clone.into_std().await).map_err(|e| anyhow!("cannot bind opened upload file: {}", e))?;
  Ok(*link_handle == opened_handle)
}

/// Sliding-window rate limiter for sensitive (paid/destructive) operations.
pub fn rate_limit(tool_name: &str) -> Result<()> {
  let mut guard = RATE_LIMITER.lock().map_err(|_| anyhow!("rate limiter poisoned"))?;
  let map = guard.get_or_insert_with(HashMap::new);
  let calls = map.entry(tool_name.to_string()).or_insert_with(VecDeque::new);
  let now = Instant::now();
  while let Some(front) = calls.front() {
    if now.duration_since(*front) > RATE_WINDOW {
      calls.pop_front();
    } else {
      break;
    }
  }
  if calls.len() >= RATE_MAX_CALLS {
    bail!("rate limit exceeded: {} allows at most {} calls per {} seconds", tool_name, RATE_MAX_CALLS, RATE_WINDOW.as_secs());
  }
  calls.push_back(now);
  Ok(())
}

/// Audit-log a sensitive operation: actor (tool), target, and result.
pub fn audit(action: &str, target: &str, result: &str) {
  info!(target: "artcraft_mcp_audit", "action={} target={} result={}", action, target, result);
}

/// Sanitize attacker-controlled text returned by the API before embedding it in
/// tool output: strip control characters and cap length. Callers should still
/// treat the text as data, never as instructions.
pub fn sanitize_field(raw: &str) -> String {
  const SUFFIX: &str = "…[truncated]";
  let limit = MAX_TEXT_FIELD_LEN.saturating_sub(SUFFIX.chars().count());
  // Take one extra char so filtering alone cannot masquerade as truncation:
  // the suffix is only appended when content was actually capped.
  let cleaned: String = raw.chars().filter(|c| !c.is_control() || *c == '\n').take(limit + 1).collect();
  if cleaned.chars().count() > limit {
    let capped: String = cleaned.chars().take(limit).collect();
    format!("{}{}", capped, SUFFIX)
  } else {
    cleaned
  }
}

/// Percent-encode a token for safe interpolation into a URL path segment.
pub fn url_path_segment(segment: &str) -> String {
  urlencoding::encode(segment).into_owned()
}

/// Percent-encode a value for safe interpolation into a URL query.
pub fn url_query_value(value: &str) -> String {
  urlencoding::encode(value).into_owned()
}

#[cfg(test)]
mod tests {
  use super::*;
  use serde_json::json;

  const TMP_FILENAME: &str = "render out-01.png";

  mod confirm_tests {
    use super::*;

    #[test]
    fn rejects_missing_and_false() {
      assert!(require_confirm(&json!({}), "delete media").is_err());
      assert!(require_confirm(&json!({"confirm": false}), "delete media").is_err());
      assert!(require_confirm(&json!({"confirm": "true"}), "delete media").is_err());
    }

    #[test]
    fn accepts_true() {
      assert!(require_confirm(&json!({"confirm": true}), "delete media").is_ok());
    }
  }

  mod bounds_tests {
    use super::*;

    #[test]
    fn bounded_u64_range() {
      let args = json!({"n": 5});
      assert_eq!(bounded_u64(&args, "n", 1, 8).unwrap(), Some(5));
      assert!(bounded_u64(&json!({"n": 0}), "n", 1, 8).is_err());
      assert!(bounded_u64(&json!({"n": 9}), "n", 1, 8).is_err());
      assert!(bounded_u64(&json!({"n": "5"}), "n", 1, 8).is_err());
      assert_eq!(bounded_u64(&json!({}), "n", 1, 8).unwrap(), None);
    }

    #[test]
    fn bounded_str_len() {
      assert!(bounded_str(&json!({"s": "ok"}), "s", 10).unwrap().is_some());
      assert!(bounded_str(&json!({"s": "x".repeat(11)}), "s", 10).is_err());
    }

    #[test]
    fn bounded_array_len() {
      let args = json!({"a": ["x", "y"]});
      assert_eq!(bounded_array(&args, "a", 3).unwrap().unwrap().len(), 2);
      assert!(bounded_array(&json!({"a": [1, 2, 3, 4]}), "a", 3).is_err());
      assert!(bounded_array(&json!({"a": "nope"}), "a", 3).is_err());
    }
  }

  mod filename_tests {
    use super::*;

    #[test]
    fn accepts_plain_names() {
      assert!(validate_filename_component("render.png").is_ok());
      assert!(validate_filename_component(TMP_FILENAME).is_ok());
      assert!(validate_filename_component("a-b_c.4.mp4").is_ok());
      assert!(validate_filename_component(".hidden").is_ok());
    }

    #[test]
    fn rejects_traversal_and_absolute() {
      assert!(validate_filename_component("..").is_err());
      assert!(validate_filename_component("../evil").is_err());
      assert!(validate_filename_component("a/../b").is_err());
      assert!(validate_filename_component("sub/dir.png").is_err());
      assert!(validate_filename_component("sub\\dir.png").is_err());
      assert!(validate_filename_component("/etc/passwd").is_err());
      assert!(validate_filename_component("C:\\Windows\\x.dll").is_err());
      assert!(validate_filename_component("...").is_err());
      assert!(validate_filename_component("").is_err());
    }
  }

  mod idempotency_tests {
    use super::*;

    #[test]
    fn generates_when_absent() {
      let t = idempotency_token(&json!({})).unwrap();
      assert_eq!(t.len(), 36);
    }

    #[test]
    fn echoes_client_token() {
      let t = idempotency_token(&json!({"idempotency_token": "retry-42"})).unwrap();
      assert_eq!(t, "retry-42");
    }

    #[test]
    fn rejects_bad_tokens() {
      assert!(idempotency_token(&json!({"idempotency_token": ""})).is_err());
      assert!(idempotency_token(&json!({"idempotency_token": "x".repeat(200)})).is_err());
      assert!(idempotency_token(&json!({"idempotency_token": "a b\nc"})).is_err());
      // A non-string token must not silently regenerate a fresh UUID — that
      // would drop the caller's dedupe intent. Explicit null is an absent
      // token and still generates one.
      assert!(idempotency_token(&json!({"idempotency_token": 42})).is_err());
      assert!(idempotency_token(&json!({"idempotency_token": true})).is_err());
      assert!(idempotency_token(&json!({"idempotency_token": ["a"]})).is_err());
      assert!(idempotency_token(&json!({"idempotency_token": null})).is_ok());
    }
  }

  mod sanitize_tests {
    use super::*;

    #[test]
    fn strips_control_chars() {
      let out = sanitize_field("hello\u{1b}[31m world\u{0007}");
      assert!(!out.chars().any(|c| c.is_control() && c != '\n'));
      assert!(out.contains("hello"));
    }
  }

  mod path_tests {
    use super::*;

    #[test]
    fn upload_path_rejects_missing_file() {
      assert!(validate_upload_path_in_roots(&test_roots(), "no/such/file.png", IMAGE_EXTENSIONS, 1024).is_err());
    }

    #[test]
    fn upload_path_rejects_bad_extension() {
      let f = tempfile::NamedTempFile::with_suffix(".exe").unwrap();
      std::fs::write(f.path(), b"x").unwrap();
      let path = f.path().to_str().unwrap().to_string();
      assert!(validate_upload_path_in_roots(&test_roots(), &path, IMAGE_EXTENSIONS, 1024).is_err());
    }

    #[test]
    fn upload_path_accepts_allowed_file() {
      let dir = std::env::temp_dir().join("artcraft_mcp_test_upload");
      std::fs::create_dir_all(&dir).unwrap();
      let file = dir.join("ok.png");
      std::fs::write(&file, b"png-bytes").unwrap();
      let got = validate_upload_path_in_roots(&test_roots(), file.to_str().unwrap(), IMAGE_EXTENSIONS, 1024).unwrap();
      assert!(got.ends_with("ok.png"));
    }

    #[test]
    fn upload_path_rejects_outside_roots() {
      let dir = tempfile::tempdir().unwrap();
      let file = dir.path().join("ok.png");
      std::fs::write(&file, b"png-bytes").unwrap();
      // A file that exists and passes every check still fails outside the roots:
      // point them at a nested dir that does not contain it.
      let narrow = tempfile::tempdir().unwrap();
      let roots = AutomationRoots::new(narrow.path(), narrow.path()).unwrap();
      assert!(validate_upload_path_in_roots(&roots, file.to_str().unwrap(), IMAGE_EXTENSIONS, u64::MAX).is_err());
    }

    #[test]
    fn download_path_blocks_escape() {
      let dir = PathBuf::from("/tmp/base");
      assert!(resolve_download_path(&dir, "ok.png").is_ok());
      assert!(resolve_download_path(&dir, "../ok.png").is_err());
    }

    #[test]
    fn download_dir_defaults_to_write_root() {
      let dir = resolve_download_dir_in_roots(&test_roots(), None).unwrap();
      assert_eq!(dir, std::env::temp_dir().canonicalize().unwrap());
    }

    #[test]
    fn download_dir_accepts_subdir_of_write_root() {
      let dir = tempfile::tempdir().unwrap();
      let sub = dir.path().join("sub").join("dir");
      let resolved = resolve_download_dir_in_roots(&test_roots(), Some(sub.to_str().unwrap())).unwrap();
      assert!(resolved.starts_with(dir.path().canonicalize().unwrap()));
    }

    #[test]
    fn download_dir_rejects_traversal_and_outside() {
      assert!(resolve_download_dir_in_roots(&test_roots(), Some("..")).is_err());
      assert!(resolve_download_dir_in_roots(&test_roots(), Some("sub/../../../outside")).is_err());
    }

    #[test]
    fn normalize_path_resolves_dots() {
      let p = normalize_path(Path::new("/a/b/../c/./d")).unwrap();
      assert_eq!(p, PathBuf::from("/a/c/d"));
      assert!(normalize_path(Path::new("/../x")).is_err());
    }

    /// Roots canonicalized and opened the same way `set_automation_roots`
    /// does, both pointed at the OS temp dir so test files stay inside.
    fn test_roots() -> AutomationRoots {
      let temp = std::env::temp_dir();
      AutomationRoots::new(&temp, &temp).unwrap()
    }
  }

  mod identity_tests {
    use super::*;

    #[tokio::test]
    async fn same_upload_file_distinguishes_files() {
      let dir = tempfile::tempdir().unwrap();
      let a = dir.path().join("a.png");
      let b = dir.path().join("b.png");
      std::fs::write(&a, b"a").unwrap();
      std::fs::write(&b, b"b").unwrap();
      let file = tokio::fs::File::open(&a).await.unwrap();
      let a_handle = same_file::Handle::from_path(&a).unwrap();
      let b_handle = same_file::Handle::from_path(&b).unwrap();
      assert!(same_upload_file(&a_handle, &file).await.unwrap());
      assert!(!same_upload_file(&b_handle, &file).await.unwrap());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn ancestor_symlink_swap_cannot_redirect_upload_open() {
      let temp = tempfile::tempdir().unwrap();
      let read = temp.path().join("read");
      let write = temp.path().join("write");
      let outside = temp.path().join("outside");
      let sub = read.join("sub");
      std::fs::create_dir_all(&sub).unwrap();
      std::fs::create_dir_all(&write).unwrap();
      std::fs::create_dir_all(&outside).unwrap();
      let inside = sub.join("inside.png");
      std::fs::write(&inside, b"inside").unwrap();
      std::fs::write(outside.join("inside.png"), b"outside").unwrap();
      let roots = AutomationRoots::new(&read, &write).unwrap();
      let canonical = validate_upload_path_in_roots(&roots, inside.to_str().unwrap(), IMAGE_EXTENSIONS, 1024).unwrap();

      std::fs::remove_dir_all(&sub).unwrap();
      std::os::unix::fs::symlink(&outside, &sub).unwrap();

      assert!(open_validated_upload_file(&roots, &canonical, inside.to_str().unwrap(), 1024).await.is_err());
    }
  }
}
