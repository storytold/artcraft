//! Probes `CRAFT_FONTS_DIR` at compile time for an optional Hebrew UI font (`NotoSansHebrew-Regular.ttf`
//! or `NotoSansHebrew[wdth,wght].ttf`) without embedding third-party binary font assets into the repository.

use std::path::{Path, PathBuf};

const HEBREW_FONT_NAMES: &[&str] = &["NotoSansHebrew-Regular.ttf", "NotoSansHebrew[wdth,wght].ttf"];

fn absolutize(path: &Path) -> PathBuf {
  if path.is_absolute() {
    path.to_path_buf()
  } else {
    std::env::current_dir().map(|cwd| cwd.join(path)).unwrap_or_else(|_| path.to_path_buf())
  }
}

fn main() {
  println!("cargo::rustc-check-cfg=cfg(has_hebrew_craft_font)");
  println!("cargo::rerun-if-env-changed=CRAFT_FONTS_DIR");
  let Ok(dir) = std::env::var("CRAFT_FONTS_DIR") else {
    return;
  };
  let dir = dir.trim();
  if dir.is_empty() {
    return;
  }
  let abs_dir = absolutize(Path::new(dir));
  println!("cargo::rerun-if-changed={}", abs_dir.display());
  let search_dirs = [abs_dir.clone(), abs_dir.join("fonts/noto-sans-hebrew"), abs_dir.join("noto-sans-hebrew")];
  for sub_dir in search_dirs.iter().skip(1) {
    if sub_dir.is_dir() {
      println!("cargo::rerun-if-changed={}", sub_dir.display());
    }
  }
  let found = search_dirs.iter().flat_map(|base| HEBREW_FONT_NAMES.iter().map(move |name| base.join(name))).find(|p| p.is_file());
  if let Some(found) = found {
    let abs = std::fs::canonicalize(&found).unwrap_or(found);
    println!("cargo::rerun-if-changed={}", abs.display());
    println!("cargo::rustc-env=HEBREW_CRAFT_FONT_PATH={}", abs.display());
    println!("cargo::rustc-cfg=has_hebrew_craft_font");
  }
}
