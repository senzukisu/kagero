//! Settings → Drawing: grids, onion skin and pencil behavior.

use super::rows::Rows;
use super::SettingsView;
use crate::config::{Config, GRID_CELLS};
use crate::ui::keymap::Action;

pub fn show(rows: &mut Rows<'_>, config: &mut Config, view: &SettingsView) {
    let key = |a: Action| match view.keymap.label(a) {
        k if k.is_empty() => String::new(),
        k => format!(" Shortcut: {k}"),
    };
    rows.section("Grid");
    rows.toggle(
        &mut config.show_grid,
        "Pixel grid",
        &format!(
            "Thin lines between pixels when zoomed in.{}",
            key(Action::Grid)
        ),
    );
    rows.toggle(
        &mut config.grid.enabled,
        "Custom grid",
        &format!(
            "Stronger lines around cells of any size, for tiles and sprite sheets.{}",
            key(Action::CustomGrid)
        ),
    );
    let grid = &mut config.grid;
    rows.row(
        "Cell size",
        "Width and height of a custom grid cell, in pixels.",
        |ui| {
            let cell = |v| egui::DragValue::new(v).range(GRID_CELLS).suffix(" px");
            // Drawn from the right: height first.
            let h = ui.add(cell(&mut grid.height)).on_hover_text("Height");
            ui.label("×");
            let w = ui.add(cell(&mut grid.width)).on_hover_text("Width");
            super::slider_done(&w) | super::slider_done(&h)
        },
    );

    rows.section("Pencil and eraser");
    rows.toggle(
        &mut config.drawing.pixel_perfect,
        "Pixel-perfect strokes",
        "Strokes 1 px wide skip the doubled pixel in corners, so freehand lines stay thin.",
    );

    rows.section("Onion skin");
    let onion = &mut config.onion;
    rows.toggle(
        &mut onion.enabled,
        "Show neighbor frames",
        &format!(
            "Only a drawing aid: never saved into frames or exported.{}",
            key(Action::OnionSkin)
        ),
    );
    rows.toggle(&mut onion.show_previous, "Previous frame", "Tinted warm.");
    rows.toggle(&mut onion.show_next, "Next frame", "Tinted cool.");
    rows.row("Onion skin opacity", "", |ui| {
        let mut percent = (onion.clamped_opacity() * 100.0).round() as u32;
        let resp = ui.add(egui::Slider::new(&mut percent, 5..=90).suffix("%"));
        if resp.changed() {
            onion.opacity = percent as f32 / 100.0;
        }
        super::slider_done(&resp)
    });
}
