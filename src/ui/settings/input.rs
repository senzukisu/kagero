//! Settings → Input: mouse wheel, touchpad, pen and touchscreen.

use super::rows::Rows;
use crate::config::{Config, ScrollAction};

pub fn show(rows: &mut Rows<'_>, config: &mut Config) {
    rows.section("Mouse and touchpad");
    let scroll = &mut config.input.scroll;
    rows.row(
        "Scrolling over the canvas",
        "Automatic: the mouse wheel zooms, two fingers on a touchpad move the view. Pinching \
         and Ctrl+wheel always zoom.",
        |ui| {
            let mut changed = false;
            egui::ComboBox::from_id_salt("scroll-action")
                .selected_text(scroll.name())
                .width(170.0)
                .show_ui(ui, |ui| {
                    for a in ScrollAction::ALL {
                        changed |= ui.selectable_value(scroll, a, a.name()).changed();
                    }
                });
            changed
        },
    );

    rows.section("Pen tablet");
    rows.toggle(
        &mut config.drawing.pen_pressure,
        "Pen pressure changes the brush size",
        "For the Pencil and the Eraser: press lightly for a thin line. Needs a pen that reports \
         pressure through Windows Ink.",
    );

    rows.section("Touchscreen");
    rows.toggle(
        &mut config.input.finger_moves_view,
        "One finger moves the view",
        "Only the pen or the mouse draws. Good for resting your hand on the screen.",
    );
    rows.toggle(
        &mut config.input.tap_to_undo,
        "Tap to undo",
        "Tap the canvas with two fingers to undo, with three to redo.",
    );
    rows.note("Two fingers always move and zoom the view.");
}
