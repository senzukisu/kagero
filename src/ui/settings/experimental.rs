//! Settings → Experimental: features that are still being tested, all off at first.

use super::rows::Rows;
use crate::config::{Config, MAX_SMOOTHING};

pub fn show(rows: &mut Rows<'_>, config: &mut Config) {
    rows.note(
        "These features are still being tested. They may change, move or be removed in a later \
         version. Your projects are never affected.",
    );
    let x = &mut config.experimental;
    rows.section("Interface");
    rows.toggle(
        &mut x.pixel_font,
        "Pixel font",
        "Kagero Pixel, Kagero's own bitmap font, for the whole interface. Always sharp: every \
         font pixel covers whole screen pixels.",
    );

    rows.section("Drawing");
    rows.row(
        "Smooth strokes",
        "The Pencil and the Eraser follow the pointer on a short string, which steadies shaky \
         lines. 0 turns it off.",
        |ui| super::slider_done(&ui.add(egui::Slider::new(&mut x.smoothing, 0..=MAX_SMOOTHING))),
    );

    rows.section("Canvas");
    rows.toggle(
        &mut x.tiled_view,
        "Tiled view",
        "Shows the image repeated around itself, dimmed, to check seamless tiles. The copies are \
         never drawn on or exported.",
    );
    rows.toggle(
        &mut x.preview_window,
        "Preview window",
        "A small window with the image at a fixed size, so you see the sprite as players will \
         while you work zoomed in.",
    );
    rows.toggle(
        &mut x.reference_window,
        "Reference image",
        "A window with any picture next to your canvas. Click it to pick a color. It is not part \
         of the project.",
    );
}
