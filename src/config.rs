//! User settings persisted between sessions (recent files, palette, view options).

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::core::onion_skin::OnionSkin;
use crate::core::palette::{self, Palette};
use crate::core::Rgba;
use crate::editor::CustomBrush;
use crate::export::ExportSettings;
use crate::file_io::{write_atomic, FileError};

/// How many recent projects are remembered.
pub const MAX_RECENT: usize = 10;
const MAX_CONFIG_BYTES: u64 = 1024 * 1024;
const MAX_PALETTE: usize = palette::MAX_PALETTE_COLORS;
/// Most palettes kept in the settings.
pub const MAX_PALETTES: usize = 64;
/// How many recently used colors are remembered.
pub const MAX_RECENT_COLORS: usize = 12;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub recent_files: Vec<PathBuf>,
    pub show_grid: bool,
    /// Kagero 0.1–0.2 single palette; migrated into `palettes` on load.
    #[serde(default, skip_serializing)]
    pub palette: Vec<Rgba>,
    pub palettes: Vec<Palette>,
    pub active_palette: usize,
    pub recent_colors: Vec<Rgba>,
    pub new_width: u32,
    pub new_height: u32,
    pub ui: UiSettings,
    pub onion: OnionSkin,
    pub playback: PlaybackSettings,
    pub updates: UpdateSettings,
    pub autosave: AutosaveSettings,
    /// Name of the color theme (built-in or from the themes folder).
    pub theme: String,
    pub plugins: PluginSettings,
    pub discord: DiscordSettings,
    pub export: ExportSettings,
    /// Shortcut changes: action id → key text (`""` = no key). See `ui::keymap`.
    pub shortcuts: std::collections::BTreeMap<String, String>,
    pub experimental: ExperimentalSettings,
    pub drawing: DrawingSettings,
    pub grid: CustomGrid,
    pub input: InputSettings,
    /// Brush tips the user saved. Unusable entries are dropped one by one.
    #[serde(deserialize_with = "lenient_brushes")]
    pub brushes: Vec<SavedBrush>,
}

/// Drawing options that are remembered between sessions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DrawingSettings {
    /// 1-px Pencil and Eraser strokes skip the doubled pixel in "L" corners.
    pub pixel_perfect: bool,
    /// A pen's pressure changes the size of the Pencil and the Eraser.
    pub pen_pressure: bool,
}

impl Default for DrawingSettings {
    fn default() -> Self {
        Self {
            pixel_perfect: false,
            pen_pressure: true,
        }
    }
}

/// A second grid with cells of any size, for tiles and sprite sheets. View only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomGrid {
    pub enabled: bool,
    pub width: u32,
    pub height: u32,
}

impl Default for CustomGrid {
    fn default() -> Self {
        Self {
            enabled: false,
            width: 16,
            height: 16,
        }
    }
}

/// Allowed cell sizes of the custom grid.
pub const GRID_CELLS: std::ops::RangeInclusive<u32> = 2..=512;

/// What scrolling over the canvas does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ScrollAction {
    /// A mouse wheel zooms, two fingers on a touchpad move the view.
    #[default]
    Auto,
    Zoom,
    Move,
}

impl ScrollAction {
    pub const ALL: [ScrollAction; 3] = [ScrollAction::Auto, ScrollAction::Zoom, ScrollAction::Move];

    pub fn name(self) -> &'static str {
        match self {
            ScrollAction::Auto => "Automatic",
            ScrollAction::Zoom => "Always zoom",
            ScrollAction::Move => "Always move the view",
        }
    }
}

/// Touchpads, pens and touchscreens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct InputSettings {
    pub scroll: ScrollAction,
    /// Tapping the canvas with two fingers undoes, with three redoes.
    pub tap_to_undo: bool,
    /// One finger moves the view, only a pen (or the mouse) draws.
    pub finger_moves_view: bool,
}

impl Default for InputSettings {
    fn default() -> Self {
        Self {
            scroll: ScrollAction::Auto,
            tap_to_undo: true,
            finger_moves_view: false,
        }
    }
}

/// Most brushes kept in the settings.
pub const MAX_BRUSHES: usize = 64;

/// A named brush tip, stored compactly: one bit per pixel, as hex digits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedBrush {
    pub name: String,
    width: u32,
    height: u32,
    bits: String,
}

impl SavedBrush {
    pub fn new(name: &str, brush: &CustomBrush) -> Self {
        let mut bits = String::new();
        for eight in brush.bits().chunks(8) {
            let byte = eight
                .iter()
                .enumerate()
                .fold(0u8, |b, (i, on)| b | (u8::from(*on) << (7 - i)));
            bits.push_str(&format!("{byte:02x}"));
        }
        Self {
            name: palette::sanitize_name(name),
            width: brush.width,
            height: brush.height,
            bits,
        }
    }

    /// The tip, or `None` if the stored data doesn't describe one.
    pub fn brush(&self) -> Option<CustomBrush> {
        let count = (self.width as usize).checked_mul(self.height as usize)?;
        if !self.bits.is_ascii()
            || count > (crate::editor::MAX_BRUSH_SIDE as usize).pow(2)
            || self.bits.len() != count.div_ceil(8) * 2
        {
            return None;
        }
        let mut bits = Vec::with_capacity(count + 7);
        for i in (0..self.bits.len()).step_by(2) {
            let byte = u8::from_str_radix(&self.bits[i..i + 2], 16).ok()?;
            bits.extend((0..8).map(|b| byte & (0x80 >> b) != 0));
        }
        bits.truncate(count);
        CustomBrush::from_bits(self.width, self.height, &bits)
    }
}

/// Reads the brushes that can be used, so a damaged one costs only itself.
fn lenient_brushes<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<SavedBrush>, D::Error> {
    let entries = Vec::<serde_json::Value>::deserialize(d)?;
    Ok(entries
        .into_iter()
        .filter_map(|v| serde_json::from_value::<SavedBrush>(v).ok())
        .filter(|b| b.brush().is_some())
        .take(MAX_BRUSHES)
        .collect())
}

/// Features still being tested, marked "Experimental" in Settings.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ExperimentalSettings {
    /// Kagero Pixel as the interface font.
    pub pixel_font: bool,
    /// Kagero 0.4 kept the pixel-perfect pencil here; moved to `drawing`.
    #[serde(default, skip_serializing)]
    pub pixel_perfect: bool,
    /// How strongly Pencil and Eraser strokes are smoothed (0 = off).
    pub smoothing: u32,
    /// A window with the image at a fixed size.
    pub preview_window: bool,
    /// Its enlargement; 0 = the default.
    pub preview_scale: u32,
    /// A window with a reference picture.
    pub reference_window: bool,
    /// Show the image repeated around itself (for seamless tiles).
    pub tiled_view: bool,
}

/// Most shortcut changes kept (there are fewer actions; this only bounds bad files).
const MAX_SHORTCUT_OVERRIDES: usize = 256;

impl Default for Config {
    fn default() -> Self {
        Self {
            recent_files: Vec::new(),
            show_grid: true,
            palette: Vec::new(),
            palettes: palette::builtins(),
            active_palette: 0,
            recent_colors: Vec::new(),
            new_width: 32,
            new_height: 32,
            ui: UiSettings::default(),
            onion: OnionSkin::default(),
            playback: PlaybackSettings::default(),
            updates: UpdateSettings::default(),
            autosave: AutosaveSettings::default(),
            theme: crate::themes::DEFAULT_THEME.to_owned(),
            plugins: PluginSettings::default(),
            discord: DiscordSettings::default(),
            export: ExportSettings::default(),
            shortcuts: Default::default(),
            experimental: ExperimentalSettings::default(),
            drawing: DrawingSettings::default(),
            grid: CustomGrid::default(),
            input: InputSettings::default(),
            brushes: Vec::new(),
        }
    }
}

/// Workspace layout, remembered between launches.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiSettings {
    pub timeline_visible: bool,
    pub timeline_height: f32,
    pub side_panel_visible: bool,
    /// Turns off decorative motion (pulsing indicators, eased panel changes).
    pub reduce_motion: bool,
    /// Open the main window maximized (remembered from the last session).
    pub window_maximized: bool,
    /// Size of the whole interface, in percent.
    pub scale_percent: u32,
    /// Kagero 0.3.6–0.3.7 kept the pixel-font switch here; moved to `experimental`.
    #[serde(default, skip_serializing)]
    pub pixel_font: bool,
}

impl Default for UiSettings {
    fn default() -> Self {
        Self {
            timeline_visible: true,
            timeline_height: 176.0,
            side_panel_visible: true,
            reduce_motion: false,
            window_maximized: true,
            scale_percent: 100,
            pixel_font: false,
        }
    }
}

/// Largest enlargement in the preview window.
pub const MAX_PREVIEW_SCALE: u32 = 8;
/// Strongest stroke smoothing.
pub const MAX_SMOOTHING: u32 = 10;
/// Sizes the interface can have, in percent.
pub const INTERFACE_SCALES: [u32; 5] = [100, 125, 150, 175, 200];

pub const TIMELINE_MIN_HEIGHT: f32 = 160.0;
pub const TIMELINE_MAX_HEIGHT: f32 = 360.0;

/// How the animation preview is timed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlaybackTiming {
    /// Each frame stays on screen for its own duration.
    FrameDurations,
    /// Every frame lasts `1000 / fps` ms, ignoring stored durations.
    FixedFps,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlaybackSettings {
    pub timing: PlaybackTiming,
    pub fps: u32,
}

impl Default for PlaybackSettings {
    fn default() -> Self {
        Self {
            timing: PlaybackTiming::FrameDurations,
            fps: 12,
        }
    }
}

pub const FPS_RANGE: std::ops::RangeInclusive<u32> = 1..=60;

/// Plugins the user turned on (by id). New plugins start turned off.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PluginSettings {
    pub enabled: Vec<String>,
}

/// Autosave to the recovery folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AutosaveSettings {
    pub enabled: bool,
    /// Minutes between copies while there are unsaved changes.
    pub interval_minutes: u32,
}

impl Default for AutosaveSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            interval_minutes: 2,
        }
    }
}

/// Allowed autosave interval, in minutes.
pub const AUTOSAVE_MINUTES: std::ops::RangeInclusive<u32> = 1..=60;

/// GitHub updater preferences.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct UpdateSettings {
    pub check_on_startup: bool,
    pub periodic_check: bool,
    pub interval_hours: u32,
    pub include_prereleases: bool,
    pub notify: bool,
    /// Unix time (seconds) of the last successful check.
    pub last_check_unix: Option<u64>,
}

impl Default for UpdateSettings {
    fn default() -> Self {
        Self {
            check_on_startup: true,
            periodic_check: true,
            interval_hours: 24,
            include_prereleases: false,
            notify: true,
            last_check_unix: None,
        }
    }
}

pub const UPDATE_INTERVALS_HOURS: [u32; 4] = [6, 12, 24, 72];

/// Discord Rich Presence preferences. By default only the general activity is shared.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DiscordSettings {
    pub enabled: bool,
    pub show_mode: bool,
    pub show_project_name: bool,
    pub show_timer: bool,
    pub auto_reconnect: bool,
    pub clear_on_disable: bool,
    /// A "Get Kagero" button on the profile card, linking to the releases page.
    pub show_button: bool,
}

impl Default for DiscordSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            show_mode: true,
            show_project_name: false,
            show_timer: true,
            auto_reconnect: true,
            clear_on_disable: true,
            show_button: true,
        }
    }
}

/// Colors of Kagero's default palette (Kagero Ember).
pub fn default_palette() -> Vec<Rgba> {
    palette::kagero_ember().colors
}

/// The studio folder in `%APPDATA%`, and the one Kagero 0.4.3 and older used.
const STUDIO_DIR: &str = "KagiStudio";
const OLD_STUDIO_DIR: &str = "OnibiLab";

impl Config {
    /// `%APPDATA%\KagiStudio\Kagero` on Windows, `$XDG_CONFIG_HOME/kagero` or `~/.config/kagero` elsewhere.
    pub fn default_dir() -> Option<PathBuf> {
        if let Some(appdata) = std::env::var_os("APPDATA") {
            return Some(Self::data_dir_in(Path::new(&appdata)));
        }
        if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME") {
            return Some(PathBuf::from(xdg).join("kagero"));
        }
        std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config").join("kagero"))
    }

    /// Kagero's folder inside `appdata`. Until the data of Kagero 0.4.3 and older has
    /// been moved (see [`Config::move_old_data`]), the old `OnibiLab\Kagero` folder is
    /// used, so nothing seems to disappear.
    pub fn data_dir_in(appdata: &Path) -> PathBuf {
        let new = appdata.join(STUDIO_DIR).join("Kagero");
        let old = appdata.join(OLD_STUDIO_DIR).join("Kagero");
        if !new.exists() && old.exists() {
            old
        } else {
            new
        }
    }

    /// Moves the data of Kagero 0.4.3 and older from `OnibiLab\Kagero` to
    /// `KagiStudio\Kagero`, once, at start-up before anything opens a file there.
    /// Returns the new folder if something was moved. If moving fails (an older Kagero
    /// is still running, for example), the old folder stays in use and the move is tried
    /// again at the next start.
    pub fn move_old_data(appdata: &Path) -> std::io::Result<Option<PathBuf>> {
        let new = appdata.join(STUDIO_DIR).join("Kagero");
        let old = appdata.join(OLD_STUDIO_DIR).join("Kagero");
        if new.exists() || !old.exists() {
            return Ok(None);
        }
        std::fs::create_dir_all(appdata.join(STUDIO_DIR))?;
        std::fs::rename(&old, &new)?;
        // Only removed when empty: anything else in it isn't Kagero's.
        let _ = std::fs::remove_dir(appdata.join(OLD_STUDIO_DIR));
        Ok(Some(new))
    }

    pub fn default_path() -> Option<PathBuf> {
        Self::default_dir().map(|d| d.join("config.json"))
    }

    /// Loads the settings; a missing or damaged file yields defaults. A damaged file is
    /// kept as `config.json.bad`, because the next save would overwrite it and with it
    /// the user's palettes and shortcuts.
    pub fn load(path: &Path) -> Self {
        match Self::try_load(path) {
            Ok(cfg) => cfg,
            Err(FileError::Io(e)) if e.kind() == std::io::ErrorKind::NotFound => Self::default(),
            Err(e) => {
                let kept = path.with_extension("json.bad");
                match std::fs::copy(path, &kept) {
                    Ok(_) => tracing::warn!(
                        "settings file is damaged ({e}); using defaults, the old file is {}",
                        kept.display()
                    ),
                    Err(copy) => tracing::warn!(
                        "ignoring settings file {}: {e} (and it couldn't be kept: {copy})",
                        path.display()
                    ),
                }
                Self::default()
            }
        }
    }

    fn try_load(path: &Path) -> Result<Self, FileError> {
        let len = std::fs::metadata(path)?.len();
        if len > MAX_CONFIG_BYTES {
            return Err(FileError::TooLarge("settings file".to_owned()));
        }
        let mut cfg: Config = serde_json::from_slice(&std::fs::read(path)?)?;
        cfg.sanitize();
        Ok(cfg)
    }

    fn sanitize(&mut self) {
        self.autosave.interval_minutes = self
            .autosave
            .interval_minutes
            .clamp(*AUTOSAVE_MINUTES.start(), *AUTOSAVE_MINUTES.end());
        if std::mem::take(&mut self.ui.pixel_font) {
            self.experimental.pixel_font = true;
        }
        if std::mem::take(&mut self.experimental.pixel_perfect) {
            self.drawing.pixel_perfect = true;
        }
        let x = &mut self.experimental;
        x.smoothing = x.smoothing.min(MAX_SMOOTHING);
        x.preview_scale = x.preview_scale.min(MAX_PREVIEW_SCALE);
        self.grid.width = self
            .grid
            .width
            .clamp(*GRID_CELLS.start(), *GRID_CELLS.end());
        self.grid.height = self
            .grid
            .height
            .clamp(*GRID_CELLS.start(), *GRID_CELLS.end());
        self.ui.scale_percent = INTERFACE_SCALES
            .into_iter()
            .min_by_key(|s| s.abs_diff(self.ui.scale_percent))
            .unwrap_or(100);
        for b in &mut self.brushes {
            b.name = palette::sanitize_name(&b.name);
        }
        if self.shortcuts.len() > MAX_SHORTCUT_OVERRIDES {
            self.shortcuts.clear();
        }
        self.recent_files.truncate(MAX_RECENT);
        // Kagero 0.1–0.2 kept one palette: keep a customized one as "My Palette".
        let legacy = std::mem::take(&mut self.palette);
        if !legacy.is_empty() && legacy != default_palette() {
            let mut colors = legacy;
            colors.truncate(MAX_PALETTE);
            self.palettes.insert(
                0,
                Palette {
                    name: "My Palette".to_owned(),
                    colors,
                },
            );
            self.active_palette = 0;
        }
        self.palettes.truncate(MAX_PALETTES);
        for p in &mut self.palettes {
            p.name = palette::sanitize_name(&p.name);
            p.colors.truncate(MAX_PALETTE);
        }
        self.palettes.retain(|p| !p.colors.is_empty());
        if self.palettes.is_empty() {
            self.palettes = palette::builtins();
        }
        self.active_palette = self.active_palette.min(self.palettes.len() - 1);
        self.recent_colors.truncate(MAX_RECENT_COLORS);
        self.export.sanitize();
        self.new_width = self.new_width.clamp(1, crate::core::MAX_CANVAS_SIZE);
        self.new_height = self.new_height.clamp(1, crate::core::MAX_CANVAS_SIZE);
        let h = self.ui.timeline_height;
        self.ui.timeline_height = if h.is_finite() {
            h.clamp(TIMELINE_MIN_HEIGHT, TIMELINE_MAX_HEIGHT)
        } else {
            UiSettings::default().timeline_height
        };
        self.onion.opacity = self.onion.clamped_opacity();
        self.playback.fps = self
            .playback
            .fps
            .clamp(*FPS_RANGE.start(), *FPS_RANGE.end());
        if !UPDATE_INTERVALS_HOURS.contains(&self.updates.interval_hours) {
            self.updates.interval_hours = UpdateSettings::default().interval_hours;
        }
    }

    pub fn save(&self, path: &Path) -> Result<(), FileError> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        write_atomic(path, |w| {
            serde_json::to_writer_pretty(w, self)?;
            Ok(())
        })
    }

    /// Moves `path` to the top of the recent list.
    pub fn add_recent(&mut self, path: &Path) {
        self.recent_files.retain(|p| p != path);
        self.recent_files.insert(0, path.to_path_buf());
        self.recent_files.truncate(MAX_RECENT);
    }

    pub fn remove_recent(&mut self, path: &Path) {
        self.recent_files.retain(|p| p != path);
    }

    /// The palette shown in the colors panel.
    pub fn active_palette(&self) -> &Palette {
        // `sanitize` and every mutator keep at least one palette and a valid index.
        &self.palettes[self.active_palette.min(self.palettes.len() - 1)]
    }

    pub fn active_palette_mut(&mut self) -> &mut Palette {
        let i = self.active_palette.min(self.palettes.len() - 1);
        &mut self.palettes[i]
    }

    /// Adds a color to the active palette (no duplicates, at most 256 colors).
    pub fn add_palette_color(&mut self, color: Rgba) -> bool {
        let p = self.active_palette_mut();
        if p.colors.len() >= MAX_PALETTE || p.colors.contains(&color) {
            return false;
        }
        p.colors.push(color);
        true
    }

    /// Removes a color from the active palette; a palette keeps at least one color.
    pub fn remove_palette_color(&mut self, index: usize) -> bool {
        let p = self.active_palette_mut();
        if index < p.colors.len() && p.colors.len() > 1 {
            p.colors.remove(index);
            true
        } else {
            false
        }
    }

    /// Moves a color of the active palette by `delta` positions.
    pub fn move_palette_color(&mut self, index: usize, delta: isize) -> bool {
        let p = self.active_palette_mut();
        let target = index as isize + delta;
        if index >= p.colors.len() || target < 0 || target as usize >= p.colors.len() {
            return false;
        }
        let c = p.colors.remove(index);
        p.colors.insert(target as usize, c);
        true
    }

    /// Adds a palette (name made unique) and selects it.
    pub fn add_palette(&mut self, mut palette: Palette) -> bool {
        if self.palettes.len() >= MAX_PALETTES {
            return false;
        }
        palette.name = self.unique_palette_name(&palette.name);
        palette.colors.truncate(MAX_PALETTE);
        self.palettes.push(palette);
        self.active_palette = self.palettes.len() - 1;
        true
    }

    /// Deletes the active palette; the last one can't be deleted.
    pub fn delete_active_palette(&mut self) -> bool {
        if self.palettes.len() <= 1 {
            return false;
        }
        self.palettes
            .remove(self.active_palette.min(self.palettes.len() - 1));
        self.active_palette = self.active_palette.min(self.palettes.len() - 1);
        true
    }

    /// Restores the built-in palettes that are missing (custom palettes are kept).
    pub fn restore_builtin_palettes(&mut self) {
        for b in palette::builtins() {
            if let Some(existing) = self.palettes.iter_mut().find(|p| p.name == b.name) {
                *existing = b;
            } else if self.palettes.len() < MAX_PALETTES {
                self.palettes.push(b);
            }
        }
    }

    /// Adds a brush to the library, unless the same tip is already there. Returns its
    /// place, or `None` when the library is full.
    pub fn add_brush(&mut self, brush: &CustomBrush) -> Option<usize> {
        if let Some(i) = self.find_brush(brush) {
            return Some(i);
        }
        if self.brushes.len() >= MAX_BRUSHES {
            return None;
        }
        let name = (1..)
            .map(|n| format!("Brush {n}"))
            .find(|name| !self.brushes.iter().any(|b| &b.name == name))?;
        self.brushes.push(SavedBrush::new(&name, brush));
        Some(self.brushes.len() - 1)
    }

    /// Where `brush` is in the library.
    pub fn find_brush(&self, brush: &CustomBrush) -> Option<usize> {
        let wanted = SavedBrush::new("", brush);
        self.brushes.iter().position(|b| {
            (b.width, b.height, &b.bits) == (wanted.width, wanted.height, &wanted.bits)
        })
    }

    pub fn unique_palette_name(&self, base: &str) -> String {
        let base = palette::sanitize_name(base);
        if !self.palettes.iter().any(|p| p.name == base) {
            return base;
        }
        (2..)
            .map(|n| format!("{base} {n}"))
            .find(|name| !self.palettes.iter().any(|p| &p.name == name))
            .unwrap_or(base)
    }

    /// Remembers a color as recently used (most recent first, no duplicates).
    pub fn remember_color(&mut self, color: Rgba) -> bool {
        if self.recent_colors.first() == Some(&color) {
            return false;
        }
        self.recent_colors.retain(|c| *c != color);
        self.recent_colors.insert(0, color);
        self.recent_colors.truncate(MAX_RECENT_COLORS);
        true
    }
}
