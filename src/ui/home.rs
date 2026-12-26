//! Start screen: create, open, and recent projects.

use std::path::PathBuf;

use egui::{Align, Button, Frame, Layout, Margin, Rect, RichText, Sense, Vec2};

use super::icons::{bevel, paint_bitmap, paint_icon, Icon, Tint, LOGO};
use super::Command;
use crate::theme;

/// Height of the card's content area; the recent list scrolls inside it.
const CONTENT_HEIGHT: f32 = 360.0;

pub fn show(ui: &mut egui::Ui, recent: &[PathBuf], commands: &mut Vec<Command>) {
    super::widgets::embers(ui.painter(), ui.max_rect());
    let avail = ui.available_size();
    let card_width = 760.0_f32.min(avail.x - 32.0).max(320.0);
    // Card (content + margins) plus the footer line below it.
    let total_height = CONTENT_HEIGHT + 56.0 + 60.0;
    ui.add_space(((avail.y - total_height) / 2.0).max(12.0));
    ui.vertical_centered(|ui| {
        ui.set_max_width(card_width);
        Frame::new()
            .fill(theme::panel())
            .stroke(egui::Stroke::new(1.0_f32, theme::border()))
            .corner_radius(0)
            .shadow(egui::Shadow {
                offset: [6, 6],
                blur: 0,
                spread: 0,
                color: egui::Color32::from_black_alpha(160),
            })
            .inner_margin(Margin::same(28))
            .show(ui, |ui| {
                ui.set_width(card_width - 56.0);
                ui.horizontal_top(|ui| {
                    let left_width = 280.0_f32.min(ui.available_width() / 2.0);
                    ui.allocate_ui_with_layout(
                        Vec2::new(left_width, CONTENT_HEIGHT),
                        Layout::top_down(Align::Min),
                        |ui| brand_column(ui, commands),
                    );
                    ui.add_space(16.0);
                    // Fixed-height divider: `ui.separator()` would stretch to the window.
                    let (line, _) = ui
                        .allocate_exact_size(Vec2::new(1.0, CONTENT_HEIGHT), egui::Sense::hover());
                    ui.painter().rect_filled(line, 0.0, theme::border());
                    ui.add_space(16.0);
                    ui.allocate_ui_with_layout(
                        Vec2::new(ui.available_width(), CONTENT_HEIGHT),
                        Layout::top_down(Align::Min),
                        |ui| recent_column(ui, recent, commands),
                    );
                });
            });
        ui.add_space(14.0);
        ui.label(
            RichText::new(format!(
                "{} · Kagero {} {} · MIT License",
                crate::STUDIO_NAME,
                crate::APP_VERSION,
                crate::APP_CHANNEL
            ))
            .small()
            .color(theme::text_secondary()),
        );
        let site = crate::release::SITE_URL;
        let shown = site.trim_start_matches("https://").trim_end_matches('/');
        ui.hyperlink_to(RichText::new(shown).small(), site);
    });
}

fn brand_column(ui: &mut egui::Ui, commands: &mut Vec<Command>) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(96.0), egui::Sense::hover());
    paint_bitmap(ui.painter(), rect, &LOGO, Tint::Normal);
    ui.add_space(6.0);
    ui.label(
        RichText::new("Kagero")
            .font(theme::font(3))
            .strong()
            .color(theme::text_primary()),
    );
    ui.label(
        RichText::new("陽炎 · pixel art editor")
            .font(theme::font(1))
            .color(theme::accent()),
    );
    ui.label(
        RichText::new(format!("by {}", crate::STUDIO_NAME))
            .small()
            .color(theme::text_secondary()),
    );
    ui.add_space(24.0);

    let create = action(ui, Icon::Plus, "Create New", "Ctrl+N", true);
    if create.clicked() {
        commands.push(Command::NewDocument);
    }
    ui.add_space(4.0);
    let open = action(ui, Icon::Duplicate, "Open Project", "Ctrl+O", false)
        .on_hover_text("Open a .kgr project or a .png image");
    if open.clicked() {
        commands.push(Command::Open);
    }
}

/// A wide button with an icon on the left and its shortcut on the right.
fn action(ui: &mut egui::Ui, icon: Icon, text: &str, key: &str, primary: bool) -> egui::Response {
    let size = Vec2::new(240.0_f32.min(ui.available_width()), 40.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, text));
    let pressed = resp.is_pointer_button_down_on();
    let (fill, color, dim) = match (primary, resp.hovered()) {
        (true, true) => (
            theme::accent_pressed(),
            theme::on_accent(),
            theme::on_accent(),
        ),
        (true, false) => (theme::accent(), theme::on_accent(), theme::on_accent()),
        (false, true) => (
            theme::surface_hover(),
            theme::text_primary(),
            theme::text_secondary(),
        ),
        (false, false) => (
            theme::surface(),
            theme::text_primary(),
            theme::text_secondary(),
        ),
    };
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, fill);
    bevel(painter, rect, !pressed);
    if resp.has_focus() {
        super::widgets::outline(painter, rect, theme::text_primary());
    }
    let icon_rect = Rect::from_center_size(
        egui::pos2(rect.left() + 22.0, rect.center().y),
        Vec2::splat(16.0),
    );
    paint_icon(painter, icon_rect, icon, Tint::Normal);
    painter.text(
        egui::pos2(rect.left() + 42.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        text,
        theme::font(1),
        color,
    );
    painter.text(
        egui::pos2(rect.right() - 12.0, rect.center().y),
        egui::Align2::RIGHT_CENTER,
        key,
        egui::TextStyle::Small.resolve(ui.style()),
        dim,
    );
    resp
}

fn recent_column(ui: &mut egui::Ui, recent: &[PathBuf], commands: &mut Vec<Command>) {
    super::widgets::section(ui, "Recent projects");
    ui.add_space(6.0);
    if recent.is_empty() {
        ui.label(
            RichText::new("Projects you save or open will appear here.")
                .color(theme::text_secondary()),
        );
        return;
    }
    egui::ScrollArea::vertical()
        .max_height(CONTENT_HEIGHT - 30.0)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            for path in recent {
                recent_row(ui, path, commands);
            }
        });
}

/// One recent project: the whole row opens it, × removes it from the list.
fn recent_row(ui: &mut egui::Ui, path: &std::path::Path, commands: &mut Vec<Command>) {
    let exists = path.exists();
    let name = path.file_name().map_or_else(
        || path.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    );
    let dir = path
        .parent()
        .map(|p| p.display().to_string())
        .unwrap_or_default();
    let sense = if exists {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 46.0), sense);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, exists, &name));
    let hovered = ui.rect_contains_pointer(rect);
    if hovered && exists {
        ui.painter().rect_filled(rect, 0.0, theme::surface());
        let bar = Rect::from_min_size(rect.min, Vec2::new(3.0, rect.height()));
        ui.painter().rect_filled(bar, 0.0, theme::accent());
    }
    let icon_rect = Rect::from_center_size(
        egui::pos2(rect.left() + 22.0, rect.center().y),
        Vec2::splat(16.0),
    );
    let (tint, color, sub) = if exists {
        (Tint::Normal, theme::text_primary(), dir)
    } else {
        (
            Tint::Disabled,
            theme::text_secondary(),
            format!("Missing · {dir}"),
        )
    };
    paint_icon(ui.painter(), icon_rect, Icon::Palette, tint);
    // Long names and folders end before the × button.
    let text_rect = Rect::from_min_max(
        rect.min + Vec2::new(42.0, 6.0),
        rect.max - Vec2::new(36.0, 6.0),
    );
    let line = |text: String, font: egui::FontId, color| {
        let mut job = egui::text::LayoutJob::simple_singleline(text, font, color);
        job.wrap = egui::text::TextWrapping::truncate_at_width(text_rect.width());
        ui.fonts(|f| f.layout_job(job))
    };
    let title = line(name, theme::font(1), color);
    let small = egui::TextStyle::Small.resolve(ui.style());
    let sub = line(sub, small, theme::text_secondary());
    let sub_pos = text_rect.left_bottom() - Vec2::new(0.0, sub.size().y);
    ui.painter().galley(text_rect.min, title, color);
    ui.painter().galley(sub_pos, sub, theme::text_secondary());

    let close = Rect::from_center_size(
        egui::pos2(rect.right() - 18.0, rect.center().y),
        Vec2::splat(22.0),
    );
    let remove = ui
        .put(close, Button::new("×").frame(hovered))
        .on_hover_text("Remove from the list");
    // `put` moved the cursor back up to the button.
    ui.advance_cursor_after_rect(rect);
    if remove.clicked() {
        commands.push(Command::RemoveRecent(path.to_path_buf()));
    } else if resp.clicked() {
        commands.push(Command::OpenPath(path.to_path_buf()));
    }
    if exists {
        resp.on_hover_text(path.display().to_string());
    } else {
        resp.on_hover_text("File not found");
    }
}
