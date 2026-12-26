//! Small pieces shared by the panels, so they look the same everywhere.

use egui::{Color32, ColorImage, Rect, RichText, Sense, Stroke, StrokeKind, Vec2};

use crate::core::Rgba;
use crate::theme;

/// Heading of a panel section: an ember notch and small capitals.
pub fn section(ui: &mut egui::Ui, title: &str) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let (rect, _) = ui.allocate_exact_size(Vec2::new(3.0, 10.0), Sense::hover());
        ui.painter().rect_filled(rect, 0.0, theme::accent());
        ui.label(
            RichText::new(title.to_uppercase())
                .small()
                .strong()
                .color(theme::text_secondary()),
        );
    });
}

/// A square status light, like a single pixel with a dark outline.
pub fn pixel_dot(painter: &egui::Painter, center: egui::Pos2, size: f32, color: Color32) {
    let rect = Rect::from_center_size(center, Vec2::splat(size));
    painter.rect_filled(rect.expand(1.0), 0.0, theme::bevel_dark());
    painter.rect_filled(rect, 0.0, color);
}

/// Checkerboard of `cells` × `cells` squares, showing transparency behind thumbnails.
pub fn checker(painter: &egui::Painter, rect: Rect, cells: usize) {
    let cell = rect.size() / cells as f32;
    painter.rect_filled(rect, 0.0, theme::checker_dark());
    for y in 0..cells {
        for x in (y % 2..cells).step_by(2) {
            let min = rect.min + Vec2::new(x as f32 * cell.x, y as f32 * cell.y);
            painter.rect_filled(Rect::from_min_size(min, cell), 0.0, theme::checker_light());
        }
    }
}

/// Draws a thumbnail as large as fits in `rect`, centered, over a checkerboard.
pub fn thumbnail(
    painter: &egui::Painter,
    rect: Rect,
    cells: usize,
    texture: Option<&egui::TextureHandle>,
) {
    checker(painter, rect, cells);
    if let Some(tex) = texture {
        let size = tex.size_vec2().max(Vec2::splat(1.0));
        let scale = (rect.width() / size.x).min(rect.height() / size.y);
        painter.image(
            tex.id(),
            Rect::from_center_size(rect.center(), size * scale),
            Rect::from_min_max(egui::Pos2::ZERO, egui::Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    }
}

/// 1-px outline inside `rect`.
pub fn outline(painter: &egui::Painter, rect: Rect, color: Color32) {
    painter.rect_stroke(rect, 0.0, Stroke::new(1.0_f32, color), StrokeKind::Inside);
}

/// Nearest-neighbor thumbnail at most `max_side` pixels large, reading only the pixels
/// it needs through `pixel`.
pub fn sample(
    (w, h): (u32, u32),
    max_side: u32,
    mut pixel: impl FnMut(i32, i32) -> Rgba,
) -> ColorImage {
    let scale = (max_side as f32 / w.max(h) as f32).min(1.0);
    let tw = ((w as f32 * scale).round() as u32).max(1);
    let th = ((h as f32 * scale).round() as u32).max(1);
    let mut bytes = Vec::with_capacity((tw * th * 4) as usize);
    for ty in 0..th {
        let y = ((ty as f32 + 0.5) * h as f32 / th as f32) as i32;
        for tx in 0..tw {
            let x = ((tx as f32 + 0.5) * w as f32 / tw as f32) as i32;
            bytes.extend_from_slice(&pixel(x, y).0);
        }
    }
    ColorImage::from_rgba_unmultiplied([tw as usize, th as usize], &bytes)
}

/// Embers rising from the bottom of `area`: a still pattern that thins out upwards.
pub fn embers(painter: &egui::Painter, area: Rect) {
    const SIDE: f32 = 4.0;
    let colors = [
        theme::ember_deep(),
        theme::accent_pressed(),
        theme::accent(),
    ];
    // A fixed sequence, so the picture is the same every time.
    let mut seed = 0x02F6_E2B1_u32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        f32::from((seed >> 16) as u16) / 65536.0
    };
    let count = (area.width() / 14.0) as usize;
    for _ in 0..count {
        let (x, height, size, tone) = (next(), next(), next(), next());
        // Squaring keeps most embers low; higher ones are dimmer.
        let rise = height * height;
        let x = area.left() + ((x * area.width()) / SIDE).floor() * SIDE;
        let y = area.bottom() - ((rise * area.height()) / SIDE).floor() * SIDE - SIDE;
        let side = if size > 0.85 { SIDE * 2.0 } else { SIDE };
        let color = colors[((tone * tone) * 3.0) as usize % 3];
        painter.rect_filled(
            Rect::from_min_size(egui::pos2(x, y), Vec2::splat(side)),
            0.0,
            color.gamma_multiply((1.0 - rise) * 0.8),
        );
    }
}

/// Kagero's on/off switch.
pub fn switch(ui: &mut egui::Ui, value: &mut bool, label: &str) -> egui::Response {
    let (rect, mut resp) = ui.allocate_exact_size(Vec2::new(34.0, 18.0), Sense::click());
    if resp.clicked() {
        *value = !*value;
        resp.mark_changed();
    }
    let on = *value;
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, label));
    let t = ui.ctx().animate_bool_with_time(resp.id, on, 0.12);
    let track = theme::surface_hover().lerp_to_gamma(theme::accent(), t);
    ui.painter().rect_filled(rect, 0.0, track);
    let x = egui::lerp((rect.left() + 9.0)..=(rect.right() - 9.0), t);
    let knob = Rect::from_center_size(egui::pos2(x, rect.center().y), Vec2::splat(12.0));
    let color = if on {
        theme::on_accent()
    } else {
        theme::text_primary()
    };
    ui.painter().rect_filled(knob, 0.0, color);
    if resp.has_focus() {
        outline(ui.painter(), rect.expand(2.0), theme::text_primary());
    }
    resp
}

/// Buttons side by side of which one is chosen. Returns whether the choice changed.
pub fn segmented<T: PartialEq + Copy>(
    ui: &mut egui::Ui,
    value: &mut T,
    choices: &[(T, &str)],
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 1.0;
        // Rows in Settings are laid out from the right.
        let reversed = ui.layout().prefer_right_to_left();
        let mut draw = |ui: &mut egui::Ui, (choice, text): &(T, &str)| {
            let chosen = *value == *choice;
            let color = if chosen {
                theme::on_accent()
            } else {
                theme::text_primary()
            };
            let mut button = egui::Button::new(RichText::new(*text).color(color))
                .min_size(Vec2::new(44.0, 26.0));
            if chosen {
                button = button.fill(theme::accent());
            }
            if ui.add(button).clicked() && !chosen {
                *value = *choice;
                changed = true;
            }
        };
        if reversed {
            choices.iter().rev().for_each(|c| draw(ui, c));
        } else {
            choices.iter().for_each(|c| draw(ui, c));
        }
    });
    changed
}
