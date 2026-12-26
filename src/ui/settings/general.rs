//! Settings → General: the workspace, autosave and links from the website.

use super::rows::Rows;
use super::{SettingsAction, SettingsView};
use crate::config::Config;
use crate::ui::keymap::Action;

pub fn show(
    rows: &mut Rows<'_>,
    config: &mut Config,
    view: &SettingsView,
    actions: &mut Vec<SettingsAction>,
) {
    rows.section("Workspace");
    let key = |a: Action| match view.keymap.label(a) {
        k if k.is_empty() => String::new(),
        k => format!("Shortcut: {k}"),
    };
    rows.toggle(
        &mut config.ui.timeline_visible,
        "Timeline",
        &key(Action::Timeline),
    );
    rows.toggle(
        &mut config.ui.side_panel_visible,
        "Colors and layers panel",
        &key(Action::SidePanel),
    );

    rows.section("Autosave and recovery");
    rows.toggle(
        &mut config.autosave.enabled,
        "Autosave",
        "Keeps copies of unsaved work apart from your projects. If Kagero closes unexpectedly, \
         the next start offers them.",
    );
    let autosave = &mut config.autosave;
    if autosave.enabled {
        rows.row("Autosave every", "", |ui| {
            let resp = ui.add(
                egui::Slider::new(
                    &mut autosave.interval_minutes,
                    crate::config::AUTOSAVE_MINUTES,
                )
                .suffix(" min")
                .clamping(egui::SliderClamping::Always),
            );
            super::slider_done(&resp)
        });
    }
    rows.row("Recovery folder", "Where the autosaved copies are.", |ui| {
        if ui.button("Open Folder").clicked() {
            actions.push(SettingsAction::OpenRecoveryFolder);
        }
        false
    });

    rows.section("Website");
    let mut opens = view.opens_links;
    if let Some(problem) = view.links_unavailable {
        rows.row("Install palettes from the website", problem, |_| false);
    } else {
        rows.toggle(
            &mut opens,
            "Install palettes from the website",
            "A click on a palette on the website adds it to this Kagero. Links can only bring a \
             name and colors.",
        );
    }
    if opens != view.opens_links {
        actions.push(SettingsAction::OpenLinks(opens));
    }
    rows.row("Palettes", "Ready-made palettes for every taste.", |ui| {
        if ui.button("Get Palettes…").clicked() {
            actions.push(SettingsAction::OpenPalettes);
        }
        false
    });
}
