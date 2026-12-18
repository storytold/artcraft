//! Contributor profiles from this application's bundled suite snapshot.
use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Deserialize)]
struct Snapshot {
  contributors: Vec<Account>,
}

#[derive(Deserialize)]
struct Account {
  login: String,
}

static SNAPSHOT: LazyLock<Result<Snapshot, serde_json::Error>> = LazyLock::new(|| serde_json::from_str(include_str!("../../contributors/contributors.json")));

pub(crate) fn show(ui: &mut egui::Ui, unavailable: &str) {
  let Ok(snapshot) = &*SNAPSHOT else {
    ui.label(unavailable);
    return;
  };
  egui::ScrollArea::vertical().max_height(ui.spacing().interact_size.y * 8.0).show(ui, |ui| {
    for account in &snapshot.contributors {
      ui.hyperlink_to(format!("@{}", account.login), format!("https://github.com/{}", account.login));
    }
  });
}
