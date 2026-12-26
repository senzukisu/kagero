//! The box for typing while a text is being placed with the Text tool.

use egui::{Id, Key, Modifiers, Rect, RichText, Vec2};

use super::canvas::draft_rect;
use super::Command;
use crate::core::text::{render, TextFont, MAX_TEXT_CHARS};
use crate::editor::Editor;
use crate::theme;

const SIZE: Vec2 = Vec2::new(280.0, 128.0);

pub fn show(
    ctx: &egui::Context,
    editor: &mut Editor,
    fonts: &[TextFont],
    (view, viewport): (super::canvas::ViewTransform, Rect),
    commands: &mut Vec<Command>,
) {
    let style = editor.text_style;
    let Some(draft) = &mut editor.text else {
        return;
    };
    // Below the text; above it if there is no room.
    let text = draft_rect(&view, draft);
    let mut pos = egui::pos2(text.left(), text.bottom().max(text.top() + 24.0) + 14.0);
    if pos.y + SIZE.y > viewport.bottom() && text.top() - SIZE.y - 14.0 > viewport.top() {
        pos.y = text.top() - SIZE.y - 14.0;
    }
    let limit = (viewport.max - SIZE - Vec2::splat(8.0)).max(viewport.min);
    let pos = pos.clamp(viewport.min + Vec2::splat(8.0), limit);
    // Ctrl+Enter places the text; Enter alone starts a new line.
    if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Enter)) {
        commands.push(Command::PlaceText);
    }
    egui::Area::new(Id::new("text-draft"))
        .fixed_pos(pos)
        .order(egui::Order::Middle)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(theme::panel())
                .stroke(egui::Stroke::new(1.0_f32, theme::bevel_light()))
                .inner_margin(egui::Margin::same(8))
                .show(ui, |ui| {
                    ui.set_width(SIZE.x - 16.0);
                    let edit = ui.add(
                        egui::TextEdit::multiline(&mut draft.text)
                            .id_salt("text-draft-edit")
                            .hint_text("Type here…")
                            .char_limit(MAX_TEXT_CHARS)
                            .desired_rows(2)
                            .desired_width(f32::INFINITY),
                    );
                    // Ready to type as soon as the text is started.
                    let started = Id::new("text-draft-started");
                    let known = ui.data(|d| d.get_temp::<bool>(started)).unwrap_or(false);
                    if !known {
                        edit.request_focus();
                        ui.data_mut(|d| d.insert_temp(started, true));
                    }
                    ui.horizontal(|ui| {
                        let ready = !draft.image.is_blank();
                        if ui
                            .add_enabled(ready, super::dialogs::accent_button("Place"))
                            .on_hover_text("Ctrl+Enter, or click beside the text")
                            .clicked()
                        {
                            commands.push(Command::PlaceText);
                        }
                        if ui.button("Cancel").on_hover_text("Esc").clicked() {
                            commands.push(Command::CancelText);
                        }
                        ui.label(
                            RichText::new("Drag the text to move it")
                                .small()
                                .color(theme::text_secondary()),
                        );
                    });
                });
        });
    // The picture of the text follows every change of the words and the options.
    let key = (draft.text.clone(), style);
    let id = Id::new("text-draft-key");
    if ctx.data(|d| d.get_temp::<(String, crate::core::text::TextStyle)>(id)) != Some(key.clone()) {
        draft.image = match fonts.get(style.font).or(fonts.first()) {
            Some(font) => render(font, &draft.text, &style),
            None => Default::default(),
        };
        ctx.data_mut(|d| d.insert_temp(id, key));
        ctx.request_repaint();
    }
}

/// Forgets the last text, so the next one starts fresh.
pub fn finished(ctx: &egui::Context) {
    ctx.data_mut(|d| {
        d.remove::<bool>(Id::new("text-draft-started"));
        d.remove::<(String, crate::core::text::TextStyle)>(Id::new("text-draft-key"));
    });
}
