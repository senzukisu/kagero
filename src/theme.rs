//! Kagero's visual system: pixel-drawn widgets in switchable color themes (the
//! default is a dark workshop lit by warm amber; see [`crate::themes`]).
//!
//! Text uses egui's fonts by default ("Classic", as in Kagero 0.3.0). The optional
//! Kagero Pixel font (`assets/fonts`, Settings → Experimental) is sized in whole multiples
//! of one font pixel in *device* pixels, so it stays as sharp as the canvas at every
//! display scale. Corners are square and shadows are hard offsets instead of blurs.

use std::sync::atomic::{AtomicU32, AtomicU8, Ordering};

use egui::{Color32, CornerRadius, FontFamily, FontId, Margin, Shadow, Stroke, TextStyle, Visuals};

/// The interface colors of a theme. Kagero draws with the current ones
/// ([`colors`]); [`set_colors`] switches themes at runtime.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemeColors {
    /// Light themes start from egui's light style, dark ones from its dark style.
    pub dark: bool,
    pub background: Color32,
    pub panel: Color32,
    pub surface: Color32,
    pub surface_hover: Color32,
    pub border: Color32,
    pub bevel_light: Color32,
    pub bevel_dark: Color32,
    pub text_secondary: Color32,
    pub text_primary: Color32,
    pub accent: Color32,
    pub accent_pressed: Color32,
    pub success: Color32,
    pub ember_deep: Color32,
    pub error: Color32,
    pub on_accent: Color32,
    pub checker_light: Color32,
    pub checker_dark: Color32,
}

/// Kagero Ember: a dark workshop lit by warm amber (the default).
pub const EMBER: ThemeColors = ThemeColors {
    dark: true,
    background: Color32::from_rgb(0x17, 0x19, 0x1F),
    panel: Color32::from_rgb(0x20, 0x23, 0x2B),
    surface: Color32::from_rgb(0x2C, 0x30, 0x3A),
    surface_hover: Color32::from_rgb(0x37, 0x3C, 0x48),
    border: Color32::from_rgb(0x34, 0x38, 0x43),
    bevel_light: Color32::from_rgb(0x4A, 0x4F, 0x5C),
    bevel_dark: Color32::from_rgb(0x0E, 0x0F, 0x13),
    text_secondary: Color32::from_rgb(0xA5, 0xA9, 0xB5),
    text_primary: Color32::from_rgb(0xF0, 0xEE, 0xE8),
    accent: Color32::from_rgb(0xFF, 0x9D, 0x42),
    accent_pressed: Color32::from_rgb(0xF0, 0x6B, 0x35),
    success: Color32::from_rgb(0x75, 0xC7, 0xB5),
    ember_deep: Color32::from_rgb(0x6B, 0x36, 0x1C),
    error: Color32::from_rgb(0xE8, 0x5D, 0x5D),
    on_accent: Color32::from_rgb(0x1A, 0x14, 0x10),
    checker_light: Color32::from_rgb(0x4A, 0x4E, 0x58),
    checker_dark: Color32::from_rgb(0x3A, 0x3D, 0x46),
};

static CURRENT: std::sync::RwLock<ThemeColors> = std::sync::RwLock::new(EMBER);

/// The colors of the current theme.
pub fn colors() -> ThemeColors {
    *CURRENT
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Switches the colors (call [`apply`] afterwards to restyle egui's widgets).
pub fn set_colors(colors: ThemeColors) {
    *CURRENT
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = colors;
}

pub fn background() -> Color32 {
    colors().background
}

pub fn panel() -> Color32 {
    colors().panel
}

pub fn surface() -> Color32 {
    colors().surface
}

pub fn surface_hover() -> Color32 {
    colors().surface_hover
}

pub fn border() -> Color32 {
    colors().border
}

pub fn bevel_light() -> Color32 {
    colors().bevel_light
}

pub fn bevel_dark() -> Color32 {
    colors().bevel_dark
}

pub fn text_secondary() -> Color32 {
    colors().text_secondary
}

pub fn text_primary() -> Color32 {
    colors().text_primary
}

pub fn accent() -> Color32 {
    colors().accent
}

pub fn accent_pressed() -> Color32 {
    colors().accent_pressed
}

pub fn success() -> Color32 {
    colors().success
}

pub fn ember_deep() -> Color32 {
    colors().ember_deep
}

pub fn error() -> Color32 {
    colors().error
}

pub fn on_accent() -> Color32 {
    colors().on_accent
}

pub fn checker_light() -> Color32 {
    colors().checker_light
}

pub fn checker_dark() -> Color32 {
    colors().checker_dark
}

/// Corner radius of every frame: square, like pixels.
pub const RADIUS: u8 = 0;

/// Kagero Pixel, generated from `kagero-pixel.txt`.
const PIXEL_FONT: &[u8] = include_bytes!("../assets/fonts/KageroPixel.ttf");
/// Font size (points) at which one font pixel is one point: ascent 12 + descent 2.
const FONT_PIXELS: f32 = 14.0;

/// Size of one font pixel in points (f32 bits); see [`sync_fonts`].
static FONT_UNIT_BITS: AtomicU32 = AtomicU32::new(0x3F80_0000); // 1.0
/// Installed font set: 0 = none yet, 1 = classic, 2 = Kagero Pixel.
static FONT_MODE: AtomicU8 = AtomicU8::new(0);

/// Classic (egui) text sizes, as in Kagero 0.3.0: body, heading, title.
const CLASSIC_SIZES: [f32; 3] = [14.0, 20.0, 34.0];

/// One font pixel, in points, for `pixels_per_point`: a whole number of device
/// pixels (at least one), as close to one point as possible.
pub fn font_unit(pixels_per_point: f32) -> f32 {
    let ppp = if pixels_per_point.is_finite() && pixels_per_point > 0.0 {
        pixels_per_point
    } else {
        1.0
    };
    ppp.round().max(1.0) / ppp
}

/// The interface font at `scale` (1 = body text, 2 = headings, 3 = big titles).
pub fn font(scale: u32) -> FontId {
    let scale = scale.clamp(1, 3);
    let size = if FONT_MODE.load(Ordering::Relaxed) == 2 {
        let unit = f32::from_bits(FONT_UNIT_BITS.load(Ordering::Relaxed));
        FONT_PIXELS * unit * scale as f32
    } else {
        CLASSIC_SIZES[scale as usize - 1]
    };
    FontId::new(size, FontFamily::Proportional)
}

/// Applies the Kagero style to an egui context.
pub fn apply(ctx: &egui::Context) {
    let c = colors();
    let mut visuals = if c.dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    visuals.override_text_color = None;
    visuals.panel_fill = c.panel;
    visuals.window_fill = c.panel;
    visuals.extreme_bg_color = c.background;
    visuals.faint_bg_color = c.surface;
    visuals.code_bg_color = c.surface;
    visuals.window_stroke = Stroke::new(1.0_f32, c.bevel_light);
    visuals.window_corner_radius = CornerRadius::ZERO;
    visuals.menu_corner_radius = CornerRadius::ZERO;
    // Hard pixel shadows: offset, no blur.
    visuals.window_shadow = Shadow {
        offset: [4, 4],
        blur: 0,
        spread: 0,
        color: Color32::from_black_alpha(if c.dark { 150 } else { 60 }),
    };
    visuals.popup_shadow = Shadow {
        offset: [3, 3],
        blur: 0,
        spread: 0,
        color: Color32::from_black_alpha(if c.dark { 150 } else { 60 }),
    };
    visuals.handle_shape = egui::style::HandleShape::Rect { aspect_ratio: 0.6 };
    visuals.hyperlink_color = c.accent;
    visuals.selection.bg_fill = c.ember_deep;
    visuals.selection.stroke = Stroke::new(1.0_f32, c.accent);
    visuals.error_fg_color = c.error;
    visuals.warn_fg_color = c.accent;
    visuals.slider_trailing_fill = true;

    let radius = CornerRadius::same(RADIUS);
    let w = &mut visuals.widgets;
    w.noninteractive.bg_fill = c.panel;
    w.noninteractive.weak_bg_fill = c.panel;
    w.noninteractive.bg_stroke = Stroke::new(1.0_f32, c.border);
    w.noninteractive.fg_stroke = Stroke::new(1.0_f32, c.text_secondary);
    w.noninteractive.corner_radius = radius;

    // Buttons sit in a dark pixel outline, like keys on a keyboard.
    w.inactive.bg_fill = c.surface;
    w.inactive.weak_bg_fill = c.surface;
    w.inactive.bg_stroke = Stroke::new(1.0_f32, c.bevel_dark);
    w.inactive.fg_stroke = Stroke::new(1.0_f32, c.text_primary);
    w.inactive.corner_radius = radius;

    w.hovered.bg_fill = c.surface_hover;
    w.hovered.weak_bg_fill = c.surface_hover;
    w.hovered.bg_stroke = Stroke::new(1.0_f32, c.accent);
    w.hovered.fg_stroke = Stroke::new(1.0_f32, c.text_primary);
    w.hovered.corner_radius = radius;
    w.hovered.expansion = 0.0;

    w.active.bg_fill = c.ember_deep;
    w.active.weak_bg_fill = c.ember_deep;
    w.active.bg_stroke = Stroke::new(1.0_f32, c.accent);
    // egui also uses this color for `strong()` text, so it must stay light.
    w.active.fg_stroke = Stroke::new(1.0_f32, c.text_primary);
    w.active.corner_radius = radius;
    w.active.expansion = 0.0;

    w.open.bg_fill = c.surface_hover;
    w.open.weak_bg_fill = c.surface_hover;
    w.open.bg_stroke = Stroke::new(1.0_f32, c.bevel_dark);
    w.open.fg_stroke = Stroke::new(1.0_f32, c.text_primary);
    w.open.corner_radius = radius;

    ctx.set_visuals(visuals);

    ctx.style_mut(|style| {
        style.spacing.item_spacing = egui::vec2(6.0, 6.0);
        style.spacing.button_padding = egui::vec2(8.0, 4.0);
        style.spacing.menu_margin = Margin::same(4);
        style.spacing.window_margin = Margin::same(12);
        style.spacing.interact_size.y = 22.0;
        style.spacing.icon_width = 12.0;
        style.spacing.icon_width_inner = 6.0;
        style.spacing.scroll = egui::style::ScrollStyle::solid();
        style.spacing.scroll.bar_width = 8.0;
        style.spacing.scroll.handle_min_length = 16.0;
    });
}

/// Installs the chosen interface font and keeps text sizes right: the pixel font is
/// re-snapped when the display scale changes (e.g. the window moved to another
/// monitor). Cheap when nothing changed; call it every frame.
pub fn sync_fonts(ctx: &egui::Context, pixel_font: bool) {
    let mode = if pixel_font { 2 } else { 1 };
    if FONT_MODE.swap(mode, Ordering::Relaxed) != mode {
        install_fonts(ctx, pixel_font);
    }
    let unit = font_unit(ctx.pixels_per_point());
    FONT_UNIT_BITS.store(unit.to_bits(), Ordering::Relaxed);
    let [body, heading, small, mono] = if pixel_font {
        let px = FONT_PIXELS * unit;
        [px, px * 2.0, px, px]
    } else {
        [CLASSIC_SIZES[0], CLASSIC_SIZES[1], 11.5, 13.0]
    };
    if ctx
        .style()
        .text_styles
        .get(&TextStyle::Body)
        .map(|f| f.size)
        == Some(body)
        && ctx
            .style()
            .text_styles
            .get(&TextStyle::Small)
            .map(|f| f.size)
            == Some(small)
    {
        return;
    }
    ctx.style_mut(|style| {
        style.text_styles = [
            (
                TextStyle::Heading,
                FontId::new(heading, FontFamily::Proportional),
            ),
            (TextStyle::Body, FontId::new(body, FontFamily::Proportional)),
            (
                TextStyle::Button,
                FontId::new(body, FontFamily::Proportional),
            ),
            (
                TextStyle::Small,
                FontId::new(small, FontFamily::Proportional),
            ),
            (
                TextStyle::Monospace,
                FontId::new(mono, FontFamily::Monospace),
            ),
        ]
        .into();
    });
}

/// egui's default fonts (with Kagero Pixel in front when `pixel_font` is on) and a
/// system Japanese font as a fallback for "陽炎" (read from the local Windows
/// installation and never redistributed).
fn install_fonts(ctx: &egui::Context, pixel_font: bool) {
    let mut fonts = egui::FontDefinitions::default();
    if pixel_font {
        fonts.font_data.insert(
            "kagero-pixel".to_owned(),
            std::sync::Arc::new(egui::FontData::from_static(PIXEL_FONT)),
        );
        for family in [FontFamily::Proportional, FontFamily::Monospace] {
            fonts
                .families
                .entry(family)
                .or_default()
                .insert(0, "kagero-pixel".to_owned());
        }
    }
    let candidates = [
        r"C:\Windows\Fonts\YuGothM.ttc",
        r"C:\Windows\Fonts\msgothic.ttc",
        r"C:\Windows\Fonts\meiryo.ttc",
    ];
    for path in candidates {
        let Ok(meta) = std::fs::metadata(path) else {
            continue;
        };
        if meta.len() > 64 * 1024 * 1024 {
            continue;
        }
        match std::fs::read(path) {
            Ok(bytes) => {
                fonts.font_data.insert(
                    "jp-fallback".to_owned(),
                    std::sync::Arc::new(egui::FontData::from_owned(bytes).tweak(
                        // Its glyphs sit too high next to the interface font.
                        egui::FontTweak {
                            y_offset_factor: 0.18,
                            ..Default::default()
                        },
                    )),
                );
                for family in [FontFamily::Proportional, FontFamily::Monospace] {
                    fonts
                        .families
                        .entry(family)
                        .or_default()
                        .push("jp-fallback".to_owned());
                }
                break;
            }
            Err(e) => tracing::debug!("font {path} not loaded: {e}"),
        }
    }
    ctx.set_fonts(fonts);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn font_pixels_are_whole_device_pixels() {
        for ppp in [1.0_f32, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0, 0.8] {
            let device = font_unit(ppp) * ppp;
            assert!((device - device.round()).abs() < 1e-4, "{ppp}: {device}");
            assert!(device >= 1.0);
        }
        assert_eq!(font_unit(1.0), 1.0);
        assert_eq!(font_unit(f32::NAN), 1.0);
    }

    #[test]
    fn the_pixel_font_parses_and_covers_the_interface() {
        let face = ab_glyph::FontRef::try_from_slice(PIXEL_FONT).expect("valid font");
        use ab_glyph::Font as _;
        for ch in (' '..='~').chain(
            "·×…—–°“”→←·АБВГДЕЁЖЗИЙКЛМНОПРСТУФХЦЧШЩЪЫЬЭЮЯабвгдеёжзийклмнопрстуфхцчшщъыьэюя".chars(),
        ) {
            assert_ne!(face.glyph_id(ch).0, 0, "missing {ch:?}");
        }
    }
}
