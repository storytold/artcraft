//! One create page's feed (`useDesktopGenerationFeed` + `useGalleryData`): jobs in flight and
//! failures from the session's job list, results as they land, and the library underneath.

use std::collections::{HashMap, HashSet};

use crate::backend::EnqueueMeta;
use crate::backend::providers::Provider;
use crate::backend::providers::jobs::ProviderJob;
use crate::backend::wire::{Job, JobPhase, MediaFile, unix_secs};
use crate::feed::types::{FailedJob, FeedItem, MediaKind, PendingJob};
use crate::models::{self, Catalog};

/// Failures older than this are history, not news.
const FAILURE_WINDOW_SECS: i64 = 24 * 60 * 60;
/// Thumbnails are requested at this width (`getMediaThumbnail(@512)`).
pub const THUMBNAIL_WIDTH: u32 = 512;
/// Animated previews are requested smaller: every frame becomes a texture.
const ANIMATED_WIDTH: u32 = 320;

/// Something the store wants the app to do or say after an update.
#[derive(Debug, PartialEq)]
pub enum FeedNotice {
  Completed,
  Failed(String),
  /// Expand a finished batch job into all of its files.
  LoadBatch {
    job_token: String,
    batch_token: String,
  },
}

#[derive(Default)]
pub struct FeedStore {
  pub pending: Vec<PendingJob>,
  pub failed: Vec<FailedJob>,
  pub items: Vec<FeedItem>,
  pub has_more: bool,
  pub loading: bool,
  pub selecting: bool,
  pub selected: HashSet<String>,
  pub last_viewed: Option<String>,
  next_page: u32,
  library_started: bool,
  /// Files a library page has listed (batches add to `items` too, without the ones around them).
  listed: HashSet<String>,
  /// A refresh asked for while a page was loading, due after it.
  refresh_queued: bool,
  /// Counts the resets, to tell answers to requests from before the last one.
  generation: u64,
  /// Jobs seen finished (so only new ones announce themselves).
  seen_complete: HashSet<String>,
  /// Jobs seen running in this session (so their outcome gets a toast).
  seen_running: HashSet<String>,
  first_poll_done: bool,
  dismissed: HashSet<String>,
  meta: HashMap<String, EnqueueMeta>,
}

impl FeedStore {
  pub fn has_content(&self) -> bool {
    !self.pending.is_empty() || !self.failed.is_empty() || !self.items.is_empty()
  }

  /// Shows the jobs a generate call just started, before the next poll catches up.
  pub fn add_enqueued(&mut self, kind: MediaKind, job_tokens: &[String], meta: &EnqueueMeta, catalog: &Catalog) {
    let now = chrono::Utc::now().timestamp();
    let expected = catalog.find(&meta.model_id).map_or_else(|| models::expected_secs(&meta.model_id, kind), |m| m.expected_secs);
    for token in job_tokens {
      self.meta.insert(token.clone(), meta.clone());
      self.seen_running.insert(token.clone());
      if !self.pending.iter().any(|p| &p.job_token == token) {
        self.pending.insert(0, PendingJob { job_token: token.clone(), kind, prompt: meta.prompt.clone(), model_id: Some(meta.model_id.clone()), created_at: now, server_progress: None, expected_secs: expected, batch_count: meta.batch_count, local: meta.provider != Provider::Artcraft });
      }
    }
  }

  /// Applies a poll of the session's jobs, keeping only `kind`'s.
  pub fn apply_jobs(&mut self, kind: MediaKind, jobs: &[Job], catalog: &Catalog) -> Vec<FeedNotice> {
    let now = chrono::Utc::now().timestamp();
    let mut notices = Vec::new();
    let mut pending = Vec::new();
    let mut failed = Vec::new();
    let relevant: Vec<&Job> = jobs.iter().filter(|j| job_kind(j, catalog) == Some(kind) && !self.dismissed.contains(&j.job_token)).collect();
    for job in relevant {
      let meta = self.meta.get(&job.job_token).cloned();
      let meta = meta.as_ref();
      let model_id = meta.map(|m| m.model_id.clone()).or_else(|| job.request.maybe_model_type.clone());
      let prompt = meta.map(|m| m.prompt.clone()).or_else(|| job.request.maybe_raw_inference_text.clone()).unwrap_or_default();
      match job.status.phase() {
        JobPhase::Running => {
          self.seen_running.insert(job.job_token.clone());
          let expected = model_id.as_deref().and_then(|id| catalog.find(id)).map_or_else(|| models::expected_secs(model_id.as_deref().unwrap_or_default(), kind), |m| m.expected_secs);
          pending.push(PendingJob { job_token: job.job_token.clone(), kind, prompt, model_id, created_at: unix_secs(&job.created_at), server_progress: Some(job.status.progress_percentage), expected_secs: expected, batch_count: meta.map_or(1, |m| m.batch_count), local: false });
        },
        JobPhase::Failed => {
          let updated = unix_secs(&job.updated_at);
          if self.seen_running.remove(&job.job_token) {
            notices.push(FeedNotice::Failed(job.status.maybe_failure_message.clone().unwrap_or_else(|| job.status.failure_reason())));
          }
          if now - updated <= FAILURE_WINDOW_SECS {
            failed.push(FailedJob { job_token: job.job_token.clone(), prompt, model_id, updated_at: updated, reason: job.status.failure_reason(), message: job.status.maybe_failure_message.clone().filter(|_| job.status.maybe_failure_category_updated.as_deref() != Some("unknown")), ref_image: meta.and_then(|m| m.ref_image.clone()), local: false });
          }
        },
        JobPhase::Succeeded => {
          if !self.seen_complete.insert(job.job_token.clone()) || !self.first_poll_done {
            continue;
          }
          if self.seen_running.remove(&job.job_token) {
            notices.push(FeedNotice::Completed);
          }
          let Some(result) = &job.maybe_result else {
            continue;
          };
          // The finished card takes the pending card's place: date it by the job.
          let created_at = unix_secs(&job.created_at);
          let thumbnail = result.media_links.thumbnail(THUMBNAIL_WIDTH).filter(|_| kind != MediaKind::Audio);
          self.push_item(FeedItem { token: result.entity_token.clone(), kind, title: None, thumbnail, full_url: result.media_links.cdn_url.clone(), created_at, model_id: model_id.clone(), prompt_token: job.request.maybe_prompt_token.clone(), batch_token: result.maybe_batch_token.clone(), duration_secs: None, animated: result.media_links.animated_preview(ANIMATED_WIDTH) });
          if let Some(batch) = &result.maybe_batch_token {
            notices.push(FeedNotice::LoadBatch { job_token: job.job_token.clone(), batch_token: batch.clone() });
          }
        },
      }
    }
    // Jobs started a moment ago may not be in the list yet, and other providers' never are: keep
    // them.
    for p in self.pending.drain(..) {
      let listed = jobs.iter().any(|j| j.job_token == p.job_token);
      if (p.local || (!listed && now - p.created_at < 60)) && !pending.iter().any(|q: &PendingJob| q.job_token == p.job_token) {
        pending.push(p);
      }
    }
    failed.extend(self.failed.drain(..).filter(|f| f.local));
    // Everything finished before the first poll comes from the library instead.
    self.first_poll_done = true;
    pending.sort_by_key(|p| std::cmp::Reverse(p.created_at));
    failed.sort_by_key(|f| std::cmp::Reverse(f.updated_at));
    self.pending = pending;
    self.failed = failed;
    notices
  }

  /// Adds every file of a finished batch, dated like the batch's first card.
  pub fn apply_batch(&mut self, kind: MediaKind, files: &[MediaFile]) {
    for file in files {
      let mut item = feed_item(kind, file);
      if let Some(first) = self.items.iter().find(|i| i.batch_token.is_some() && i.batch_token == file.maybe_batch_token) {
        item.created_at = first.created_at;
      }
      self.push_item(item);
    }
  }

  /// Pending cards for the Midjourney and fal jobs still running (after a restart).
  pub fn restore_local(&mut self, jobs: &[ProviderJob], catalog: &Catalog) {
    for job in jobs {
      if !self.pending.iter().any(|p| p.job_token == job.id) {
        let expected = catalog.find(&job.model_id).map_or_else(|| models::expected_secs(&job.model_id, MediaKind::Image), |m| m.expected_secs);
        self.pending.push(PendingJob { job_token: job.id.clone(), kind: MediaKind::Image, prompt: job.prompt.clone(), model_id: Some(job.model_id.clone()), created_at: job.created_at, server_progress: None, expected_secs: expected, batch_count: job.batch_count, local: true });
      }
    }
    self.pending.sort_by_key(|p| std::cmp::Reverse(p.created_at));
  }

  /// A Midjourney or fal job's results are in: its card goes (the batch brings the images).
  /// Returns whether it was this feed's.
  pub fn finish_local(&mut self, job_id: &str) -> bool {
    let before = self.pending.len();
    self.pending.retain(|p| p.job_token != job_id);
    self.pending.len() != before
  }

  /// A Midjourney or fal job failed: its card shows the reason until dismissed.
  pub fn fail_local(&mut self, job_id: &str, reason: &str) -> bool {
    let Some(i) = self.pending.iter().position(|p| p.job_token == job_id) else {
      return false;
    };
    let p = self.pending.remove(i);
    self.failed.insert(0, FailedJob { job_token: p.job_token, prompt: p.prompt, model_id: p.model_id, updated_at: chrono::Utc::now().timestamp(), reason: "Generation failed".to_owned(), message: Some(reason.to_owned()), ref_image: self.meta.get(job_id).and_then(|m| m.ref_image.clone()), local: true });
    true
  }

  pub fn library_started(&self) -> bool {
    self.library_started
  }

  /// The next library page to fetch, if one is due.
  pub fn next_library_page(&mut self) -> Option<u32> {
    if self.loading || (self.library_started && !self.has_more) {
      return None;
    }
    self.loading = true;
    self.library_started = true;
    Some(self.next_page)
  }

  /// Whether to fetch the first page again, for what was made since it loaded. Items and the place
  /// in the library are kept. While a page is loading, it's queued instead (see
  /// [`Self::take_queued_refresh`]).
  pub fn refresh_library(&mut self) -> bool {
    self.refresh_queued = self.loading;
    if self.loading || self.next_page == 0 {
      return false;
    }
    self.loading = true;
    true
  }

  /// Whether a refresh is due, now that the page it waited for has loaded or failed.
  pub fn take_queued_refresh(&mut self) -> bool {
    !self.loading && std::mem::take(&mut self.refresh_queued)
  }

  /// Goes out with each library request and comes back with its answer.
  pub fn generation(&self) -> u64 {
    self.generation
  }

  pub fn apply_library_page(&mut self, kind: MediaKind, generation: u64, page: u32, files: &[MediaFile], total_pages: u32) {
    if generation != self.generation {
      return;
    }
    self.loading = false;
    let refresh = page == 0 && self.next_page > 0;
    if page != self.next_page && !refresh {
      return;
    }
    let caught_up = files.iter().any(|f| self.listed.contains(&f.token));
    for file in files {
      self.listed.insert(file.token.clone());
      self.push_item(feed_item(kind, file));
    }
    // More than a page is new: read on from here, so nothing between is skipped.
    if refresh && caught_up {
      return;
    }
    self.next_page = page + 1;
    self.has_more = self.next_page < total_pages;
  }

  /// Returns whether the failed request was this library's, not one from before a reset.
  pub fn library_failed(&mut self, generation: u64) -> bool {
    if generation != self.generation {
      return false;
    }
    self.loading = false;
    true
  }

  /// Starts the library over (after signing in or out).
  pub fn reset(&mut self) {
    *self = Self { dismissed: std::mem::take(&mut self.dismissed), generation: self.generation + 1, ..Self::default() };
  }

  pub fn dismiss(&mut self, job_token: &str) {
    self.dismissed.insert(job_token.to_owned());
    self.failed.retain(|f| f.job_token != job_token);
  }

  pub fn remove_item(&mut self, token: &str) {
    self.items.retain(|i| i.token != token);
    self.selected.remove(token);
  }

  pub fn find(&self, token: &str) -> Option<&FeedItem> {
    self.items.iter().find(|i| i.token == token)
  }

  /// Finished items newest first (the lightbox's prev/next order).
  pub fn ordered_tokens(&self) -> Vec<String> {
    let mut items: Vec<&FeedItem> = self.items.iter().collect();
    items.sort_by_key(|i| std::cmp::Reverse(i.created_at));
    items.into_iter().map(|i| i.token.clone()).collect()
  }

  fn push_item(&mut self, item: FeedItem) {
    if !item.token.is_empty() && !self.items.iter().any(|i| i.token == item.token) {
      self.items.push(item);
    }
  }
}

/// Builds a feed item from a library or batch file.
pub fn feed_item(kind: MediaKind, file: &MediaFile) -> FeedItem {
  FeedItem {
    token: file.token.clone(),
    kind: match file.media_class.as_deref() {
      Some("video") => MediaKind::Video,
      Some("image") => MediaKind::Image,
      Some("audio") => MediaKind::Audio,
      _ => kind,
    },
    title: file.maybe_title.clone().filter(|t| !t.is_empty()),
    thumbnail: file.thumbnail(THUMBNAIL_WIDTH),
    full_url: file.media_links.cdn_url.clone(),
    created_at: unix_secs(&file.created_at),
    model_id: file.maybe_model_type.clone().or_else(|| file.maybe_origin_model_type.clone()),
    prompt_token: file.maybe_prompt_token.clone(),
    batch_token: file.maybe_batch_token.clone(),
    duration_secs: file.maybe_duration_millis.map(|ms| ms as f32 / 1000.0),
    animated: file.media_links.animated_preview(ANIMATED_WIDTH),
  }
}

/// Whether a job made an image, a video or audio: by its model, else by its category
/// (`useGenerationJobs` checks video before image before audio).
fn job_kind(job: &Job, catalog: &Catalog) -> Option<MediaKind> {
  if let Some(model) = job.request.maybe_model_type.as_deref() {
    if catalog.image.iter().any(|m| m.id == model) {
      return Some(MediaKind::Image);
    }
    if catalog.video.iter().any(|m| m.id == model) {
      return Some(MediaKind::Video);
    }
    if catalog.audio.iter().any(|m| m.id == model) {
      return Some(MediaKind::Audio);
    }
  }
  let category = job.request.inference_category.as_str();
  if category.contains("video") {
    Some(MediaKind::Video)
  } else if category.contains("image") {
    Some(MediaKind::Image)
  } else if category.contains("audio") {
    Some(MediaKind::Audio)
  } else {
    None
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::backend::providers::Provider;
  use crate::models::ModelInfo;

  fn catalog() -> Catalog {
    let mut c = Catalog::default();
    c.set_image(vec![ModelInfo { id: "nano_banana_pro".into(), name: "Nano Banana Pro".into(), prompt_supported: true, ..Default::default() }]);
    c.set_video(vec![ModelInfo { id: "seedance_2p0".into(), name: "Seedance 2.0".into(), ..Default::default() }]);
    c
  }

  fn job(token: &str, model: &str, status: &str, created: &str) -> Job {
    serde_json::from_value(serde_json::json!({
      "job_token": token,
      "request": { "inference_category": "image_generation", "maybe_model_type": model, "maybe_raw_inference_text": "a red knight" },
      "status": { "status": status, "progress_percentage": 40, "maybe_failure_message": "Too spicy", "maybe_failure_category_updated": "rule_bans_user_text_prompt" },
      "maybe_result": { "entity_token": format!("m_{token}"), "media_links": { "cdn_url": "https://cdn/x.png", "maybe_thumbnail_template": "https://cdn/w={WIDTH}/x.png" } },
      "created_at": created,
      "updated_at": created,
    }))
    .expect("job json")
  }

  fn file(token: &str) -> MediaFile {
    MediaFile { token: token.into(), ..Default::default() }
  }

  fn now_rfc3339() -> String {
    chrono::Utc::now().to_rfc3339()
  }

  #[test]
  fn first_poll_leaves_old_results_to_the_library() {
    let (c, mut store) = (catalog(), FeedStore::default());
    let notices = store.apply_jobs(MediaKind::Image, &[job("j1", "nano_banana_pro", "complete_success", &now_rfc3339())], &c);
    assert!(notices.is_empty());
    assert!(store.items.is_empty());
  }

  #[test]
  fn running_jobs_become_pending_then_announce_their_result() {
    let (c, mut store) = (catalog(), FeedStore::default());
    let t = now_rfc3339();
    store.apply_jobs(MediaKind::Image, &[], &c);
    store.apply_jobs(MediaKind::Image, &[job("j1", "nano_banana_pro", "started", &t)], &c);
    assert_eq!(store.pending.len(), 1);
    assert_eq!(store.pending[0].prompt, "a red knight");
    assert_eq!(store.pending[0].server_progress, Some(40));

    let notices = store.apply_jobs(MediaKind::Image, &[job("j1", "nano_banana_pro", "complete_success", &t)], &c);
    assert_eq!(notices, vec![FeedNotice::Completed]);
    assert!(store.pending.is_empty());
    assert_eq!(store.items[0].token, "m_j1");
    assert_eq!(store.items[0].thumbnail.as_deref(), Some("https://cdn/w=512/x.png"));
  }

  #[test]
  fn failures_show_with_their_reason_and_can_be_dismissed() {
    let (c, mut store) = (catalog(), FeedStore::default());
    let t = now_rfc3339();
    store.apply_jobs(MediaKind::Image, &[job("j2", "nano_banana_pro", "pending", &t)], &c);
    let notices = store.apply_jobs(MediaKind::Image, &[job("j2", "nano_banana_pro", "complete_failure", &t)], &c);
    assert_eq!(notices, vec![FeedNotice::Failed("Too spicy".into())]);
    assert_eq!(store.failed[0].reason, "Text prompt violates content policy");
    store.dismiss("j2");
    store.apply_jobs(MediaKind::Image, &[job("j2", "nano_banana_pro", "complete_failure", &t)], &c);
    assert!(store.failed.is_empty());
  }

  #[test]
  fn jobs_go_to_the_feed_of_their_model() {
    let (c, mut store) = (catalog(), FeedStore::default());
    store.apply_jobs(MediaKind::Video, &[job("j3", "nano_banana_pro", "started", &now_rfc3339())], &c);
    assert!(store.pending.is_empty());
    store.apply_jobs(MediaKind::Video, &[job("j4", "seedance_2p0", "started", &now_rfc3339())], &c);
    assert_eq!(store.pending.len(), 1);
  }

  #[test]
  fn provider_jobs_outlive_polls_until_they_finish_or_fail() {
    let (c, mut store) = (catalog(), FeedStore::default());
    let meta = EnqueueMeta { prompt: "p".into(), model_id: "midjourney_7".into(), batch_count: 4, ref_image: None, provider: Provider::Midjourney };
    store.add_enqueued(MediaKind::Image, &["local_a".into(), "local_b".into()], &meta, &c);
    store.pending.iter_mut().for_each(|p| p.created_at -= 3600);
    store.apply_jobs(MediaKind::Image, &[], &c);
    assert_eq!(store.pending.len(), 2, "the server never lists them");
    assert!(store.finish_local("local_a"));
    assert!(store.fail_local("local_b", "Midjourney didn't finish this job"));
    store.apply_jobs(MediaKind::Image, &[], &c);
    assert!(store.pending.is_empty());
    assert_eq!(store.failed[0].message.as_deref(), Some("Midjourney didn't finish this job"), "the failure stays until dismissed");
    store.dismiss("local_b");
    assert!(store.failed.is_empty());
  }

  #[test]
  fn refreshing_the_library_adds_new_files_and_keeps_its_place() {
    let mut store = FeedStore::default();
    assert!(!store.refresh_library(), "nothing to refresh before the first page");
    for (page, tokens) in [(0, ["m4", "m3"]), (1, ["m2", "m1"])] {
      assert_eq!(store.next_library_page(), Some(page));
      store.apply_library_page(MediaKind::Image, 0, page, &tokens.map(file), 5);
    }

    assert!(store.refresh_library());
    assert_eq!(store.next_library_page(), None, "one request at a time");
    store.apply_library_page(MediaKind::Image, 0, 0, &["m5", "m4"].map(file), 5);
    let tokens = |store: &FeedStore| store.items.iter().map(|i| i.token.clone()).collect::<Vec<_>>();
    assert_eq!(tokens(&store), ["m4", "m3", "m2", "m1", "m5"], "only the new file is added (the feed sorts by date)");
    assert_eq!(store.next_library_page(), Some(2), "scrolling goes on where it was");
    store.library_failed(0);

    // A whole page of new files: the one after it may hold more of them.
    assert!(store.refresh_library());
    store.apply_library_page(MediaKind::Image, 0, 0, &["m9", "m8"].map(file), 6);
    assert_eq!(store.next_library_page(), Some(1));
  }

  #[test]
  fn library_answers_from_before_a_reset_are_ignored() {
    let mut store = FeedStore::default();
    let before = store.generation();
    assert_eq!(store.next_library_page(), Some(0));
    store.reset(); // Another account signs in while the page is on its way.
    assert_eq!(store.next_library_page(), Some(0));

    store.apply_library_page(MediaKind::Image, before, 0, &["theirs"].map(file), 5);
    assert!(!store.library_failed(before));
    assert!(store.items.is_empty(), "not in this account's library");
    assert!(store.loading, "its own request is still running");
    store.apply_library_page(MediaKind::Image, store.generation(), 0, &["mine"].map(file), 5);
    assert_eq!(store.ordered_tokens(), ["mine"]);
  }

  #[test]
  fn a_refresh_asked_for_while_a_page_loads_runs_once_after_it() {
    let mut store = FeedStore::default();
    assert_eq!(store.next_library_page(), Some(0));
    store.apply_library_page(MediaKind::Image, 0, 0, &["m1"].map(file), 5);

    assert_eq!(store.next_library_page(), Some(1));
    assert!(!store.refresh_library(), "one request at a time");
    assert!(!store.take_queued_refresh(), "not before the page is there");
    store.library_failed(0);
    assert!(store.take_queued_refresh(), "due whether the page loaded or not");
    assert!(store.refresh_library());
    store.library_failed(0);
    assert!(!store.take_queued_refresh(), "a failed refresh isn't repeated");
  }

  #[test]
  fn a_refresh_reads_on_when_only_a_batch_overlaps() {
    let mut store = FeedStore::default();
    for (page, tokens) in [(0, ["m4", "m3"]), (1, ["m2", "m1"])] {
      assert_eq!(store.next_library_page(), Some(page));
      store.apply_library_page(MediaKind::Image, 0, page, &tokens.map(file), 5);
    }
    // The batch adds its own files, not the ones made between it and m4.
    store.apply_batch(MediaKind::Image, &["m9"].map(file));

    assert!(store.refresh_library());
    store.apply_library_page(MediaKind::Image, 0, 0, &["m9", "m8"].map(file), 6);
    assert_eq!(store.next_library_page(), Some(1), "m7 to m5 may be on the next page");
  }

  #[test]
  fn just_enqueued_jobs_survive_a_poll_that_predates_them() {
    let (c, mut store) = (catalog(), FeedStore::default());
    let meta = EnqueueMeta { prompt: "p".into(), model_id: "nano_banana_pro".into(), batch_count: 2, ref_image: None, provider: Provider::Artcraft };
    store.add_enqueued(MediaKind::Image, &["fresh".into()], &meta, &c);
    store.apply_jobs(MediaKind::Image, &[], &c);
    assert_eq!(store.pending.len(), 1);
    assert_eq!(store.pending[0].batch_count, 2);
  }
}
