//! The pages around the create tools: Home, the Library, and a placeholder for tools that are
//! still web-only.

use egui::{Color32, Id, Rect, Sense, Ui, pos2, vec2};

use crate::feed::grid::{self, FeedAction, FeedView};
use crate::feed::store::FeedStore;
use crate::feed::types::MediaKind;
use crate::i18n;
use crate::pages::common::{AppRequest, Env, FeedKey};
use crate::shell::{Page, WEB_APP_URL};
use crate::theme;
use crate::ui::icons::{self, Icon};
use crate::ui::widgets;

/// Home: what ArtCraft does and where to start. Returns a page to open.
pub fn home(ui: &mut Ui, signed_in: bool, requests: &mut Vec<AppRequest>) -> Option<Page> {
  let mut open = None;
  let rtl = i18n::is_rtl();
  let area = ui.max_rect();
  let width = (area.width() - 64.0).min(960.0);
  let layout = egui::Layout::top_down(i18n::align_for_text(rtl));
  let mut col = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(pos2(area.center().x - width / 2.0, area.top() + 56.0), vec2(width, area.height() - 56.0))).layout(layout));
  let ui = &mut col;
  widgets::hud(ui, "01 / ArtCraft", theme::FAINT);
  ui.add_space(10.0);
  widgets::heading_label(ui, i18n::t("Capable tools for artists."), 52.0);
  ui.add_space(10.0);
  i18n::wrapped_label(ui, "Generate images, videos and audio with the best models, steer them with references and keyframes, and keep everything in your library.", |r| r.size(17.0).color(theme::MUTED));
  ui.add_space(28.0);
  if let Some(page) = home_cards(ui, width, rtl).0 {
    open = Some(page);
  }
  if !signed_in {
    ui.add_space(24.0);
    if widgets::button(ui, Some(Icon::LogIn), i18n::t("Sign in to start"), widgets::Kind::Primary, 0.0, 44.0).clicked() {
      requests.push(AppRequest::SignIn);
    }
  }
  open
}

fn home_cards(ui: &mut Ui, width: f32, rtl: bool) -> (Option<Page>, Vec<Rect>) {
  let mut open = None;
  let mut rects = Vec::with_capacity(3);
  let row_layout = if rtl { egui::Layout::right_to_left(egui::Align::Min) } else { egui::Layout::left_to_right(egui::Align::Min) };
  ui.allocate_ui_with_layout(vec2(width, 180.0), row_layout, |ui| {
    ui.spacing_mut().item_spacing.x = 16.0;
    let cards = [(Page::CreateImage, Icon::Image, "Create Image", "Describe anything. See it in seconds."), (Page::CreateVideo, Icon::Video, "Create Video", "Describe a scene. See it in motion."), (Page::CreateAudio, Icon::Music, "Create Audio", "Describe a song, a sound, or a sample.")];
    let card_w = (width - 16.0 * (cards.len() - 1) as f32) / cards.len() as f32;
    for (page, icon, title, text) in cards {
      let (clicked, rect) = card(ui, card_w, icon, title, text);
      rects.push(rect);
      if clicked {
        open = Some(page);
      }
    }
  });
  (open, rects)
}

fn card(ui: &mut Ui, width: f32, icon: Icon, title: &str, text: &str) -> (bool, Rect) {
  let (rect, resp) = ui.allocate_exact_size(vec2(width, 180.0), Sense::click());
  let hovered = resp.hovered();
  let rtl = i18n::is_rtl();
  let p = ui.painter();
  p.rect(rect, 0.0, if hovered { Color32::from_rgba_unmultiplied(242, 241, 238, 8) } else { Color32::from_rgba_unmultiplied(242, 241, 238, 4) }, egui::Stroke::new(1.0, if hovered { theme::LINE_STRONG } else { theme::LINE }), egui::StrokeKind::Inside);
  widgets::corner_marks(p, rect);
  let icon_pos = if rtl { pos2(rect.right() - 24.0 - 26.0, rect.top() + 24.0) } else { rect.min + vec2(24.0, 24.0) };
  icons::paint(p, Rect::from_min_size(icon_pos, vec2(26.0, 26.0)), icon, theme::INK);
  let body = Rect::from_min_max(pos2(rect.left() + 24.0, rect.top() + 76.0), pos2(rect.right() - 24.0, rect.bottom() - 16.0));
  let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(body).layout(egui::Layout::top_down(i18n::align_for_text(rtl))));
  widgets::heading_label(&mut inner, i18n::t(title), 26.0);
  inner.add_space(4.0);
  i18n::wrapped_label(&mut inner, text, |r| r.size(14.0).color(theme::MUTED));
  let chev_x = if rtl { rect.left() + 28.0 } else { rect.right() - 28.0 };
  icons::paint(ui.painter(), Rect::from_center_size(pos2(chev_x, rect.top() + 36.0), vec2(16.0, 16.0)), if rtl { Icon::ChevronLeft } else { Icon::ChevronRight }, if hovered { theme::INK } else { theme::FAINT });
  (resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked(), rect)
}

/// The Library: everything generated, newest first.
pub fn library(ui: &mut Ui, env: &mut Env<'_>, feed: &mut FeedStore) {
  let area = ui.max_rect();
  if !env.signed_in {
    placeholder(ui, area, "Library", "Sign in to see everything you've generated.", None);
    return;
  }
  if !feed.library_started() {
    env.requests.push(AppRequest::LoadMoreLibrary(FeedKey::Library));
  }
  if !feed.has_content() && !feed.loading {
    placeholder(ui, area, "Library", "Your generations will appear here.", None);
    return;
  }
  let view = FeedView { id: Id::new("library-feed"), mode: env.view_mode, pending: &[], failed: &[], items: &feed.items, has_more: feed.has_more, loading: feed.loading, selecting: feed.selecting, selected: &feed.selected, last_viewed: feed.last_viewed.as_deref(), prompts: env.prompts, make_video: true, autoplay: env.autoplay, bottom_padding: 24.0 };
  let mut child = ui.new_child(egui::UiBuilder::new().max_rect(area.shrink2(vec2(12.0, 0.0)).with_min_y(area.top() + 2.0)));
  for action in grid::show(&mut child, &view, env.cache, env.ratios, env.audio, env.catalog) {
    match action {
      FeedAction::Open(token) => {
        let kind = feed.find(&token).map_or(MediaKind::Image, |i| i.kind);
        feed.last_viewed = Some(token.clone());
        env.requests.push(AppRequest::Open { kind, token });
      },
      FeedAction::ToggleSelect(token) => {
        if !feed.selected.remove(&token) {
          feed.selected.insert(token);
        }
      },
      FeedAction::LoadMore => env.requests.push(AppRequest::LoadMoreLibrary(FeedKey::Library)),
      FeedAction::Recreate(token) => {
        let kind = feed.find(&token).map_or(MediaKind::Image, |i| i.kind);
        env.requests.push(AppRequest::Recreate { kind, token });
      },
      FeedAction::MakeVideo(token) => env.requests.push(AppRequest::MakeVideo { token }),
      FeedAction::Share(token) => env.requests.push(AppRequest::Share(token)),
      FeedAction::Download(token) => env.requests.push(AppRequest::Download(vec![token])),
      FeedAction::CopyPrompt(text) => env.requests.push(AppRequest::CopyText(text)),
      FeedAction::DismissFailed(_) => {},
    }
  }
  if feed.selecting {
    crate::pages::common::selection_bar(ui, area, 24.0, feed, MediaKind::Image, env.requests);
  }
}

/// A tool that hasn't come to the native app yet.
pub fn coming_soon(ui: &mut Ui, page: Page) {
  let area = ui.max_rect();
  placeholder(ui, area, page.label(), "This tool is coming to the native app. You can use it in the ArtCraft web app in the meantime.", Some(format!("{WEB_APP_URL}{}", page.web_path())));
}

/// The bordered, corner-marked splash used for empty and placeholder pages.
fn placeholder(ui: &mut Ui, area: Rect, title: &str, text: &str, web_url: Option<String>) {
  let width = (area.width() - 64.0).min(768.0);
  let section = Rect::from_center_size(area.center(), vec2(width, if web_url.is_some() { 240.0 } else { 180.0 }));
  ui.painter().rect(section, 0.0, Color32::from_rgba_unmultiplied(242, 241, 238, 4), egui::Stroke::new(1.0, Color32::from_rgba_unmultiplied(242, 241, 238, 51)), egui::StrokeKind::Inside);
  widgets::corner_marks(ui.painter(), section);
  let mut child = ui.new_child(egui::UiBuilder::new().max_rect(section.shrink2(vec2(40.0, 44.0))).layout(egui::Layout::top_down(i18n::align_for_text(i18n::is_rtl()))));
  widgets::heading_label(&mut child, i18n::t(title), 44.0);
  child.add_space(10.0);
  i18n::wrapped_label(&mut child, text, |r| r.size(15.0).color(theme::MUTED));
  if let Some(url) = web_url {
    child.add_space(20.0);
    if widgets::button(&mut child, Some(Icon::ExternalLink), i18n::t("Open in web app"), widgets::Kind::Primary, 0.0, 40.0).clicked() {
      child.ctx().open_url(egui::OpenUrl::new_tab(url));
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn card_rects_for_lang(lang: i18n::Lang) -> Vec<Rect> {
    let ctx = egui::Context::default();
    theme::apply(&ctx);
    let before = i18n::current();
    i18n::set_current(lang);
    let mut rects = Vec::new();
    let mut out = ctx.run_ui(egui::RawInput { screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1200.0, 800.0))), ..Default::default() }, |ui| {
      egui::CentralPanel::default().show_inside(ui, |ui| {
        let rtl = i18n::is_rtl();
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(pos2(120.0, 56.0), vec2(960.0, 400.0))).layout(egui::Layout::top_down(i18n::align_for_text(rtl))));
        rects = home_cards(&mut child, 960.0, rtl).1;
      });
    });
    out.textures_delta.clear();
    i18n::set_current(before);
    rects
  }

  #[test]
  fn home_cards_mirror_order_in_rtl() {
    let ltr = card_rects_for_lang(i18n::Lang::English);
    assert_eq!(ltr.len(), 3);
    assert!(ltr[0].left() < ltr[1].left() && ltr[1].left() < ltr[2].left(), "expected LTR order Image < Video < Audio, got {ltr:?}");

    let rtl = card_rects_for_lang(i18n::Lang::Hebrew);
    assert_eq!(rtl.len(), 3);
    assert!(rtl[0].left() > rtl[1].left() && rtl[1].left() > rtl[2].left(), "expected RTL order Image > Video > Audio, got {rtl:?}");
  }
}
