//! Fonts of the Text tool: Kagero's own and the ones the user added.
//!
//! Added fonts are copied into `fonts` in Kagero's data folder, so text keeps working
//! when the original file moves.

use std::path::{Path, PathBuf};

use crate::core::text::{builtin_fonts, TextFont};

/// Largest font file Kagero reads.
const MAX_FONT_BYTES: u64 = 16 * 1024 * 1024;
/// Most fonts kept in the folder.
const MAX_FONTS: usize = 64;

#[derive(Debug, Default)]
pub struct FontStore {
    dir: Option<PathBuf>,
    fonts: Vec<TextFont>,
    loaded: bool,
}

fn is_font(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("ttf") || e.eq_ignore_ascii_case("otf"))
}

fn read_font(path: &Path) -> Result<TextFont, String> {
    let size = std::fs::metadata(path).map_err(|e| e.to_string())?.len();
    if size > MAX_FONT_BYTES {
        return Err("font files can be at most 16 MB".into());
    }
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let name = path
        .file_stem()
        .map_or("Font".to_owned(), |n| n.to_string_lossy().into_owned());
    TextFont::from_bytes(name, bytes)
}

impl FontStore {
    pub fn new(dir: Option<PathBuf>) -> Self {
        Self {
            dir,
            ..Default::default()
        }
    }

    /// Every font, Kagero's own first. The files are read on the first call.
    pub fn all(&mut self) -> &[TextFont] {
        if !self.loaded {
            self.loaded = true;
            self.fonts = builtin_fonts();
            let mut files: Vec<PathBuf> = self
                .dir
                .as_deref()
                .and_then(|d| std::fs::read_dir(d).ok())
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.is_file() && is_font(p))
                .collect();
            files.sort();
            for path in files.into_iter().take(MAX_FONTS) {
                match read_font(&path) {
                    Ok(font) => self.fonts.push(font),
                    Err(e) => tracing::warn!("font {} not used: {e}", path.display()),
                }
            }
        }
        &self.fonts
    }

    /// Checks the font at `path` and copies it into the fonts folder. Returns its place
    /// in [`FontStore::all`].
    pub fn add(&mut self, path: &Path) -> Result<usize, String> {
        if !is_font(path) {
            return Err("Kagero uses .ttf and .otf fonts".into());
        }
        let font = read_font(path)?;
        if let Some(i) = self.all().iter().position(|f| f.name == font.name) {
            return Ok(i);
        }
        let dir = self.dir.clone().ok_or("there is no data folder")?;
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let count = std::fs::read_dir(&dir).map_err(|e| e.to_string())?.count();
        if count >= MAX_FONTS {
            return Err(format!("the fonts folder already has {MAX_FONTS} fonts"));
        }
        let name = path.file_name().ok_or("the file has no name")?;
        std::fs::copy(path, dir.join(name)).map_err(|e| e.to_string())?;
        self.fonts.push(font);
        Ok(self.fonts.len() - 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn added_fonts_are_checked_copied_and_found_again() {
        let dir = std::env::temp_dir().join(format!("kagero-fonts-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("dir");
        let store_dir = dir.join("store");
        let good = dir.join("Mine.TTF");
        std::fs::write(&good, include_bytes!("../assets/fonts/KageroTiny.ttf")).expect("write");
        let mut store = FontStore::new(Some(store_dir.clone()));
        let own = store.all().len();
        assert_eq!(store.add(&good), Ok(own));
        assert_eq!(store.add(&good), Ok(own), "added once");
        assert!(store.all()[own].has_free_height());
        let bad = dir.join("bad.ttf");
        std::fs::write(&bad, b"nonsense").expect("write");
        assert!(store.add(&bad).is_err());
        assert!(store.add(&dir.join("notes.txt")).is_err());
        // A new session finds it; a damaged file in the folder is skipped.
        std::fs::copy(&bad, store_dir.join("bad.ttf")).expect("copy");
        let mut again = FontStore::new(Some(store_dir));
        assert_eq!(again.all().len(), own + 1);
        assert_eq!(again.all()[own].name, "Mine");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
