//! The dialog with the saved brushes.

use egui::{Color32, Rect, RichText, Sense, Vec2};

use super::Command;
use crate::config::{SavedBrush, MAX_BRUSHES};
use crate::editor::CustomBrush;
use crate::theme;

/// Draws a brush tip as large as fits into `rect`.
pub fn paint_tip(painter: &egui::Painter, rect: Rect, brush: &CustomBrush, color: Color32) {
    let side = brush.width.max(brush.height).max(1) as f32;
    let pixel = rect.width().min(rect.height()) / side;
    let pixel = if pixel >= 1.0 { pixel.floor() } else { pixel };
    let size = Vec2::new(brush.width as f32, brush.height as f32) * pixel;
    let origin = rect.center() - size / 2.0;
    for (i, _) in brush.bits().iter().enumerate().filter(|(_, on)| **on) {
        let (x, y) = (i as u32 % brush.width, i as u32 / brush.width);
        let min = origin + Vec2::new(x as f32, y as f32) * pixel;
        painter.rect_filled(Rect::from_min_size(min, Vec2::splat(pixel)), 0.0, color);
    }
}

/// Lists the brushes to use, rename and delete. Returns `false` when closed.
pub fn manage(ctx: &egui::Context, brushes: &[SavedBrush], commands: &mut Vec<Command>) -> bool {
    let mut open = true;
    let modal = super::dialogs::modal("brushes-dialog", egui::Margin::same(18)).show(ctx, |ui| {
        ui.set_width(420.0);
        ui.heading("Brushes");
        ui.label(
            RichText::new(
                "Select pixels and press Ctrl+B to add a brush. Kagero keeps them for every image.",
            )
            .color(theme::text_secondary()),
        );
        ui.add_space(8.0);
        egui::ScrollArea::vertical()
            .max_height(320.0)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                for (i, saved) in brushes.iter().enumerate() {
                    let Some(brush) = saved.brush() else { continue };
                    ui.horizontal(|ui| {
                        let (rect, _) = ui.allocate_exact_size(Vec2::splat(40.0), Sense::hover());
                        ui.painter().rect_filled(rect, 0.0, theme::background());
                        let inner = rect.shrink(4.0);
                        paint_tip(ui.painter(), inner, &brush, theme::text_primary());
                        // The name is applied when the field is left.
                        let id = egui::Id::new(("brush-name", i));
                        let typed: Option<String> = ui.data(|d| d.get_temp(id));
                        let mut name = typed.unwrap_or_else(|| saved.name.clone());
                        let edit = ui.add(
                            egui::TextEdit::singleline(&mut name)
                                .char_limit(48)
                                .desired_width(180.0),
                        );
                        if edit.has_focus() {
                            ui.data_mut(|d| d.insert_temp(id, name.clone()));
                        }
                        if edit.lost_focus() {
                            ui.data_mut(|d| d.remove::<String>(id));
                            if name != saved.name {
                                commands.push(Command::RenameBrush(i, name));
                            }
                        }
                        ui.label(
                            RichText::new(format!("{}×{}", brush.width, brush.height))
                                .small()
                                .color(theme::text_secondary()),
                        );
                        if ui.button("Use").clicked() {
                            commands.push(Command::SelectBrush(i));
                            open = false;
                        }
                        if ui.button("×").on_hover_text("Delete this brush").clicked() {
                            commands.push(Command::DeleteBrush(i));
                        }
                    });
                    ui.add_space(2.0);
                }
                if brushes.is_empty() {
                    ui.label("No brushes yet.");
                }
            });
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if ui.add(super::dialogs::accent_button("Close")).clicked() {
                open = false;
            }
            ui.label(
                RichText::new(format!("{} of {MAX_BRUSHES}", brushes.len()))
                    .small()
                    .color(theme::text_secondary()),
            );
        });
    });
    open && !modal.should_close()
}
