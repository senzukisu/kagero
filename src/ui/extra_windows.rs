//! Experimental windows beside the canvas: the image at a fixed size, and a reference
//! picture to draw from.

use std::path::Path;

use egui::{Color32, ColorImage, Rect, RichText, Sense, TextureHandle, TextureOptions, Vec2};

use super::Command;
use crate::config::MAX_PREVIEW_SCALE;
use crate::core::Rgba;
use crate::theme;

/// Enlargement of the preview until the user picks one.
const DEFAULT_SCALE: u32 = 2;
/// Largest side of a reference picture.
const MAX_REFERENCE_SIDE: u32 = 4096;
/// Most memory reading a reference picture may take.
const MAX_REFERENCE_BYTES: u64 = 256 * 1024 * 1024;

fn full() -> Rect {
    Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0))
}

/// The image at 1× to 8×. `scale` is in screen pixels per image pixel.
pub fn preview(
    ctx: &egui::Context,
    texture: egui::TextureId,
    (w, h): (u32, u32),
    open: &mut bool,
    scale: &mut u32,
) {
    let shown = if *scale == 0 { DEFAULT_SCALE } else { *scale };
    egui::Window::new("Preview")
        .id(egui::Id::new("kagero-preview"))
        .open(open)
        .resizable(false)
        .collapsible(true)
        .default_pos(egui::pos2(70.0, 90.0))
        .show(ctx, |ui| {
            let size = Vec2::new(w as f32, h as f32) * shown as f32 / ctx.pixels_per_point();
            egui::ScrollArea::both()
                .max_width(480.0)
                .max_height(360.0)
                .show(ui, |ui| {
                    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                    ui.painter().rect_filled(rect, 0.0, theme::checker_dark());
                    ui.painter().image(texture, rect, full(), Color32::WHITE);
                });
            ui.horizontal(|ui| {
                for k in [1, 2, 3, 4, MAX_PREVIEW_SCALE] {
                    if ui.selectable_label(shown == k, format!("{k}×")).clicked() {
                        *scale = k;
                    }
                }
            });
        });
}

/// A picture to look at while drawing.
pub struct Reference {
    name: String,
    pixels: image::RgbaImage,
    texture: TextureHandle,
}

impl Reference {
    pub fn load(ctx: &egui::Context, path: &Path) -> Result<Self, String> {
        let mut reader = image::ImageReader::open(path)
            .and_then(|r| r.with_guessed_format())
            .map_err(|e| e.to_string())?;
        let mut limits = image::Limits::default();
        limits.max_image_width = Some(MAX_REFERENCE_SIDE);
        limits.max_image_height = Some(MAX_REFERENCE_SIDE);
        limits.max_alloc = Some(MAX_REFERENCE_BYTES);
        reader.limits(limits);
        let pixels = reader.decode().map_err(|e| e.to_string())?.into_rgba8();
        let side = ctx.input(|i| i.max_texture_side) as u32;
        if pixels.width() > side || pixels.height() > side {
            return Err(format!(
                "your graphics card shows at most {side} pixels per side"
            ));
        }
        let size = [pixels.width() as usize, pixels.height() as usize];
        let image = ColorImage::from_rgba_unmultiplied(size, pixels.as_raw());
        Ok(Self {
            name: path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
            texture: ctx.load_texture("kagero-reference", image, TextureOptions::LINEAR),
            pixels,
        })
    }

    /// The color under `at`, a position between (0, 0) and (1, 1).
    fn color_at(&self, at: Vec2) -> Option<Rgba> {
        let (w, h) = self.pixels.dimensions();
        let x = (at.x * w as f32).clamp(0.0, w as f32 - 1.0) as u32;
        let y = (at.y * h as f32).clamp(0.0, h as f32 - 1.0) as u32;
        self.pixels.get_pixel_checked(x, y).map(|p| Rgba(p.0))
    }
}

/// The reference window. Returns the color that was clicked.
pub fn reference(
    ctx: &egui::Context,
    picture: Option<&Reference>,
    open: &mut bool,
    commands: &mut Vec<Command>,
) -> Option<Rgba> {
    let mut picked = None;
    egui::Window::new("Reference")
        .id(egui::Id::new("kagero-reference"))
        .open(open)
        .resizable(true)
        .collapsible(true)
        .default_pos(egui::pos2(70.0, 290.0))
        .default_size([260.0, 190.0])
        .min_size([180.0, 120.0])
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button("Open Picture…").clicked() {
                    commands.push(Command::OpenReference);
                }
                if let Some(p) = picture {
                    let name = RichText::new(&p.name)
                        .small()
                        .color(theme::text_secondary());
                    ui.add(egui::Label::new(name).truncate());
                }
            });
            let Some(p) = picture else {
                ui.label(
                    RichText::new("Click the picture to pick a color from it.")
                        .color(theme::text_secondary()),
                );
                ui.allocate_space(ui.available_size());
                return;
            };
            let space = ui.available_size().max(Vec2::splat(40.0));
            let (area, resp) = ui.allocate_exact_size(space, Sense::click_and_drag());
            let size = p.texture.size_vec2();
            let fit = (area.width() / size.x).min(area.height() / size.y);
            let rect = Rect::from_center_size(area.center(), size * fit);
            ui.painter()
                .image(p.texture.id(), rect, full(), Color32::WHITE);
            let pointer = resp.interact_pointer_pos().filter(|at| rect.contains(*at));
            if let Some(at) = pointer.filter(|_| resp.clicked() || resp.dragged()) {
                picked = p.color_at((at - rect.min) / rect.size());
            }
            resp.on_hover_cursor(egui::CursorIcon::Crosshair);
        });
    picked
}
