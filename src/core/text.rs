//! Pixel text: turns a string into a mask of whole pixels.
//!
//! Glyphs are rasterized without anti-aliasing at the size where one font pixel is one
//! image pixel, then enlarged by a whole number, so text always looks hand-placed.
//! Ordinary (non-pixel) fonts work too; their outlines are rounded to pixels.

use ab_glyph::{Font as _, FontArc, FontVec, PxScale, ScaleFont as _};

/// Most characters one text may have.
pub const MAX_TEXT_CHARS: usize = 2000;
/// Largest width or height of rendered text, in pixels. The rest is cut off.
pub const MAX_TEXT_SIDE: usize = 4096;
/// Largest enlargement.
pub const MAX_TEXT_SCALE: u32 = 16;
/// Pixel heights a font from a file can be drawn at.
pub const FONT_HEIGHTS: std::ops::RangeInclusive<u32> = 4..=128;

/// Most pixels looked at for one text, over all glyphs.
const MAX_RASTER_AREA: f32 = 64.0 * 1024.0 * 1024.0;

/// A font for the Text tool.
#[derive(Clone)]
pub struct TextFont {
    pub name: String,
    font: FontArc,
    /// Height (ascent + descent) at which one font pixel is one image pixel, for
    /// Kagero's own fonts. `None`: the user chooses the height.
    native: Option<f32>,
}

impl std::fmt::Debug for TextFont {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "TextFont({})", self.name)
    }
}

const PIXEL: &[u8] = include_bytes!("../../assets/fonts/KageroPixel.ttf");
const SMALL: &[u8] = include_bytes!("../../assets/fonts/KageroSmall.ttf");
const TINY: &[u8] = include_bytes!("../../assets/fonts/KageroTiny.ttf");

/// Kagero's own fonts, smallest last.
pub fn builtin_fonts() -> Vec<TextFont> {
    [
        ("Kagero Pixel · 11 px", PIXEL),
        ("Kagero Small · 8 px", SMALL),
        ("Kagero Tiny · 5 px", TINY),
    ]
    .into_iter()
    .filter_map(|(name, bytes)| {
        let font = FontArc::try_from_slice(bytes).ok()?;
        // Kagero's fonts have 100 units per pixel.
        let native = font.height_unscaled() / 100.0;
        Some(TextFont {
            name: name.to_owned(),
            font,
            native: Some(native),
        })
    })
    .collect()
}

impl TextFont {
    /// A `.ttf` or `.otf` font from its bytes.
    pub fn from_bytes(name: String, bytes: Vec<u8>) -> Result<Self, String> {
        let font = FontVec::try_from_vec(bytes).map_err(|_| "not a usable font file".to_owned())?;
        let height = font.height_unscaled();
        if !height.is_finite() || height <= 0.0 {
            return Err("the font has no usable size".into());
        }
        // A damaged file can still open; it just has nothing to draw.
        if !font
            .codepoint_ids()
            .any(|(id, _)| font.outline(id).is_some())
        {
            return Err("the font has no letters".into());
        }
        Ok(Self {
            name,
            font: FontArc::new(font),
            native: None,
        })
    }

    /// Whether the height can be chosen (fonts from files).
    pub fn has_free_height(&self) -> bool {
        self.native.is_none()
    }

    /// The glyph for `c`, or for its other case (Kagero Tiny has capitals only), or `?`.
    fn glyph(&self, c: char) -> ab_glyph::GlyphId {
        let missing = ab_glyph::GlyphId(0);
        let single = |mut it: Box<dyn Iterator<Item = char>>| it.next();
        [
            Some(c),
            single(Box::new(c.to_uppercase())),
            single(Box::new(c.to_lowercase())),
            Some('?'),
        ]
        .into_iter()
        .flatten()
        .map(|c| self.font.glyph_id(c))
        .find(|id| *id != missing)
        .unwrap_or(missing)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextAlign {
    #[default]
    Left,
    Center,
    Right,
}

/// How text is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextStyle {
    /// Index of the font in the app's list.
    pub font: usize,
    /// Pixel height, for fonts from files.
    pub height: u32,
    /// Whole-number enlargement.
    pub scale: u32,
    pub align: TextAlign,
    /// Extra pixels between letters (before enlarging).
    pub letter_spacing: i32,
    /// Extra pixels between lines (before enlarging).
    pub line_spacing: i32,
    /// A one-pixel outline in the secondary color.
    pub outline: bool,
}

impl Default for TextStyle {
    fn default() -> Self {
        Self {
            font: 0,
            height: 16,
            scale: 1,
            align: TextAlign::Left,
            letter_spacing: 0,
            line_spacing: 0,
            outline: false,
        }
    }
}

/// What a pixel of rendered text is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ink {
    None,
    Text,
    Outline,
}

/// Rendered text.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TextImage {
    pub width: usize,
    pub height: usize,
    /// Where the outline begins to the left of and above the text itself.
    pub margin: i32,
    pixels: Vec<u8>,
}

impl TextImage {
    pub fn get(&self, x: usize, y: usize) -> Ink {
        match self.pixels.get(y * self.width + x) {
            Some(1) if x < self.width => Ink::Text,
            Some(2) if x < self.width => Ink::Outline,
            _ => Ink::None,
        }
    }

    pub fn is_blank(&self) -> bool {
        self.pixels.iter().all(|p| *p == 0)
    }
}

/// Renders `text` (lines separated by `\n`).
pub fn render(font: &TextFont, text: &str, style: &TextStyle) -> TextImage {
    let height = font.native.unwrap_or_else(|| {
        style
            .height
            .clamp(*FONT_HEIGHTS.start(), *FONT_HEIGHTS.end()) as f32
    });
    let scale = style.scale.clamp(1, MAX_TEXT_SCALE) as usize;
    let limit = MAX_TEXT_SIDE / scale;
    let scaled = font.font.as_scaled(PxScale::from(height));
    // A broken font can claim any size; these limits keep the sums below in range.
    let most = MAX_TEXT_SIDE as i32;
    let ascent = (scaled.ascent().round() as i32).clamp(-most, most);
    let line_height = (((scaled.height() + scaled.line_gap()).round() as i32).min(most)
        + style.line_spacing.clamp(-64, 64))
    .max(1);
    // Lay the lines out: glyph positions and widths in unscaled pixels.
    let mut lines: Vec<(Vec<(ab_glyph::GlyphId, i32)>, i32)> = Vec::new();
    for line in text
        .chars()
        .take(MAX_TEXT_CHARS)
        .collect::<String>()
        .split('\n')
    {
        let mut x = 0i32;
        let mut glyphs = Vec::new();
        let mut end = 0;
        for c in line.chars().filter(|c| !c.is_control()) {
            let id = font.glyph(c);
            let advance = (scaled.h_advance(id).round() as i32).clamp(0, most);
            glyphs.push((id, x));
            end = x + advance;
            x = (end + style.letter_spacing.clamp(-64, 64)).max(x);
        }
        // Without the empty column after the last letter.
        lines.push((glyphs, (end - i32::from(font.native.is_some())).max(0)));
    }
    let block = lines.iter().map(|l| l.1).max().unwrap_or(0);
    let mut on: Vec<(i32, i32)> = Vec::new();
    // A broken font can claim glyphs of any size: leave those out, and stop at some point.
    let largest = height * 8.0;
    let mut budget = MAX_RASTER_AREA;
    for (n, (glyphs, width)) in lines.iter().enumerate() {
        let left = match style.align {
            TextAlign::Left => 0,
            TextAlign::Center => (block - width) / 2,
            TextAlign::Right => block - width,
        };
        let base = ascent + n as i32 * line_height;
        if base - ascent > limit as i32 {
            break;
        }
        for &(id, x) in glyphs {
            if left + x > limit as i32 {
                break;
            }
            let at = ab_glyph::point((left + x) as f32, base as f32);
            let glyph = id.with_scale_and_position(PxScale::from(height), at);
            if let Some(outline) = font.font.outline_glyph(glyph) {
                let bounds = outline.px_bounds();
                let area = bounds.width() * bounds.height();
                if bounds.width() > largest || bounds.height() > largest || area > budget {
                    continue;
                }
                budget -= area;
                let min = bounds.min;
                outline.draw(|gx, gy, coverage| {
                    if coverage >= 0.5 {
                        on.push((min.x as i32 + gx as i32, min.y as i32 + gy as i32));
                    }
                });
            }
        }
    }
    let Some(x0) = on.iter().map(|p| p.0).min() else {
        return TextImage::default();
    };
    // Glyphs may reach a little to the left of their position.
    let shift = (-x0).max(0);
    let inner_w = on
        .iter()
        .map(|p| p.0 + shift + 1)
        .max()
        .unwrap_or(0)
        .max(block);
    let inner_h = on.iter().map(|p| p.1 + 1).max().unwrap_or(0);
    let (inner_w, inner_h) = (
        (inner_w.max(1) as usize).min(limit),
        (inner_h.max(1) as usize).min(limit),
    );
    let margin = usize::from(style.outline);
    let (w, h) = (inner_w * scale + 2 * margin, inner_h * scale + 2 * margin);
    let mut pixels = vec![0u8; w * h];
    for (x, y) in on {
        let (x, y) = (x + shift, y);
        if x < 0 || y < 0 || x as usize >= inner_w || y as usize >= inner_h {
            continue;
        }
        for sy in 0..scale {
            let start = (y as usize * scale + sy + margin) * w + x as usize * scale + margin;
            pixels[start..start + scale].fill(1);
        }
    }
    if style.outline {
        let text = pixels.clone();
        for y in 0..h {
            for x in 0..w {
                let near = (y > 0 && text[(y - 1) * w + x] == 1)
                    || (y + 1 < h && text[(y + 1) * w + x] == 1)
                    || (x > 0 && text[y * w + x - 1] == 1)
                    || (x + 1 < w && text[y * w + x + 1] == 1);
                if text[y * w + x] == 0 && near {
                    pixels[y * w + x] = 2;
                }
            }
        }
    }
    TextImage {
        width: w,
        height: h,
        margin: margin as i32,
        pixels,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(t: &TextImage) -> Vec<String> {
        (0..t.height)
            .map(|y| {
                (0..t.width)
                    .map(|x| match t.get(x, y) {
                        Ink::None => '.',
                        Ink::Text => '#',
                        Ink::Outline => 'o',
                    })
                    .collect()
            })
            .collect()
    }

    #[test]
    fn letters_are_the_exact_pixels_of_the_font() {
        let fonts = builtin_fonts();
        assert_eq!(fonts.len(), 3);
        let style = TextStyle {
            font: 2,
            ..Default::default()
        };
        let t = render(&fonts[2], "Hi", &style);
        let r: Vec<String> = rows(&t)
            .into_iter()
            .skip_while(|r| !r.contains('#'))
            .collect();
        assert_eq!(r, ["#.#.###", "#.#..#.", "###..#.", "#.#..#.", "#.#.###"]);
        // Twice as large: every pixel becomes a 2×2 block.
        let big = render(&fonts[2], "Hi", &TextStyle { scale: 2, ..style });
        assert_eq!((big.width, big.height), (t.width * 2, t.height * 2));
        for y in 0..big.height {
            for x in 0..big.width {
                assert_eq!(big.get(x, y), t.get(x / 2, y / 2));
            }
        }
    }

    #[test]
    fn lines_align_and_outlines_surround() {
        let font = &builtin_fonts()[2];
        let at = |align| {
            let t = render(
                font,
                "HHH\nI",
                &TextStyle {
                    align,
                    ..Default::default()
                },
            );
            rows(&t).last().expect("rows").find('#').expect("ink")
        };
        assert_eq!(at(TextAlign::Left), 0);
        assert_eq!(at(TextAlign::Center), 4);
        assert_eq!(at(TextAlign::Right), 8);
        let o = render(
            font,
            ".",
            &TextStyle {
                outline: true,
                ..Default::default()
            },
        );
        let ink: Vec<String> = rows(&o)
            .into_iter()
            .filter(|r| r.contains(['#', 'o']))
            .collect();
        assert_eq!(ink, [".o.", "o#o", ".o."]);
    }

    #[test]
    fn any_text_is_safe_to_render() {
        let fonts = builtin_fonts();
        for font in &fonts {
            for text in ["", "\n\n", "\t\u{0}", "日本語🎨", "Ґаўра Ёж №5 «Łódź»"]
            {
                let _ = render(font, text, &TextStyle::default());
            }
            let long = "W".repeat(100_000);
            let t = render(
                font,
                &long,
                &TextStyle {
                    scale: 99,
                    letter_spacing: 9999,
                    ..Default::default()
                },
            );
            assert!(t.width <= MAX_TEXT_SIDE + 2 && t.height <= MAX_TEXT_SIDE + 2);
        }
        assert!(TextFont::from_bytes("x".into(), b"not a font".to_vec()).is_err());
        assert!(TextFont::from_bytes("x".into(), PIXEL[..500].to_vec()).is_err());
    }

    #[test]
    fn a_font_that_lies_about_its_size_is_safe() {
        // Kagero Tiny with the widest letters and the largest line gap a font can claim.
        let mut bytes = TINY.to_vec();
        let table = |b: &[u8], tag: &[u8; 4]| {
            let at = b.windows(4).position(|w| w == tag).expect("table");
            let n = |i: usize| u32::from_be_bytes(b[at + i..at + i + 4].try_into().expect("4"));
            (n(8) as usize, n(12) as usize)
        };
        let (hhea, _) = table(&bytes, b"hhea");
        bytes[hhea + 8..hhea + 10].copy_from_slice(&i16::MAX.to_be_bytes());
        let (hmtx, len) = table(&bytes, b"hmtx");
        for entry in bytes[hmtx..hmtx + len].chunks_exact_mut(4) {
            entry[..2].copy_from_slice(&u16::MAX.to_be_bytes());
        }
        let font = TextFont::from_bytes("Liar".into(), bytes).expect("opens");
        let text = format!("{}{}", "W".repeat(1500), "\nW".repeat(250));
        for align in [TextAlign::Left, TextAlign::Center, TextAlign::Right] {
            let style = TextStyle {
                height: 128,
                letter_spacing: 64,
                align,
                ..Default::default()
            };
            let t = render(&font, &text, &style);
            assert!(t.width <= MAX_TEXT_SIDE && t.height <= MAX_TEXT_SIDE);
        }
    }
}
