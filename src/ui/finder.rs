//! "Find a command": type a few letters, press Enter.

use egui::{Align2, Key, Modifiers, RichText, Sense, Vec2};

use super::keymap::{Action, Group, KeyContext, Keymap};
use super::settings::SettingsTab;
use super::Command;
use crate::theme;

#[derive(Debug, Default)]
pub struct Finder {
    pub open: bool,
    query: String,
    selected: usize,
}

/// One line of the list.
struct Entry {
    label: String,
    group: &'static str,
    key: String,
    command: Command,
}

/// Most lines shown at once.
const LINES: usize = 9;

fn entries(
    keymap: &Keymap,
    keys: KeyContext,
    has_doc: bool,
    plugins: &[(String, String, String)],
) -> Vec<Entry> {
    let mut list: Vec<Entry> = Action::ALL
        .iter()
        .filter(|a| **a != Action::FindCommand)
        .filter(|a| has_doc || matches!(a.group(), Group::Files))
        .map(|&a| Entry {
            label: a.label().to_owned(),
            group: a.group().label(),
            key: keymap.label(a),
            command: a.command(keys),
        })
        .collect();
    let mut extra = |label: &str, group, command| {
        list.push(Entry {
            label: label.to_owned(),
            group,
            key: String::new(),
            command,
        });
    };
    for tab in SettingsTab::ALL {
        extra(
            &format!("Settings: {}", tab.label()),
            "Files",
            Command::OpenSettings(tab),
        );
    }
    extra(
        "Get palettes from the website",
        "Help",
        Command::OpenPalettesSite,
    );
    extra("Kagero website", "Help", Command::OpenSite);
    extra("Check for updates", "Help", Command::CheckForUpdates);
    extra("Recover projects", "Files", Command::OpenRecovery);
    extra("About Kagero", "Help", Command::About);
    if has_doc {
        extra(
            "Convert to palette",
            "Edit & selection",
            Command::OpenConvertPalette,
        );
        extra("Manage brushes", "Tools", Command::ManageBrushes);
        extra(
            "Crop to selection",
            "Edit & selection",
            Command::CropToSelection,
        );
        for (plugin, command, label) in plugins {
            extra(
                label,
                "Plugins",
                Command::RunPlugin(plugin.clone(), command.clone()),
            );
        }
    }
    list
}

/// How well an entry fits the words of the query: lower is better, `None` = not at all.
/// The group counts too, but only after every match in the name itself.
fn rank(label: &str, group: &str, query: &str) -> Option<usize> {
    let (label, group) = (label.to_lowercase(), group.to_lowercase());
    let mut score = 0;
    for word in query.split_whitespace() {
        score += match label.find(word) {
            Some(0) => 0,
            Some(at) if !label.as_bytes()[at - 1].is_ascii_alphanumeric() => 1,
            Some(_) => 3,
            None if group.contains(word) => 10,
            None => return None,
        };
    }
    Some(score)
}

impl Finder {
    pub fn toggle(&mut self) {
        *self = Self {
            open: !self.open,
            ..Self::default()
        };
    }

    pub fn show(
        &mut self,
        ctx: &egui::Context,
        keymap: &Keymap,
        keys: KeyContext,
        has_doc: bool,
        plugins: &[(String, String, String)],
    ) -> Option<Command> {
        if !self.open {
            return None;
        }
        let query = self.query.trim().to_lowercase();
        let mut found: Vec<(usize, Entry)> = entries(keymap, keys, has_doc, plugins)
            .into_iter()
            .filter_map(|e| Some((rank(&e.label, e.group, &query)?, e)))
            .collect();
        found.sort_by_key(|(score, _)| *score);
        // Taken before the text field sees them.
        let (up, down, enter, escape) = ctx.input_mut(|i| {
            let mut key = |k| i.consume_key(Modifiers::NONE, k);
            (
                key(Key::ArrowUp),
                key(Key::ArrowDown),
                key(Key::Enter),
                key(Key::Escape),
            )
        });
        self.selected = self.selected.min(found.len().saturating_sub(1));
        if down && self.selected + 1 < found.len() {
            self.selected += 1;
        }
        if up {
            self.selected = self.selected.saturating_sub(1);
        }
        let mut chosen = enter.then_some(self.selected);
        let area = egui::Window::new("finder")
            .title_bar(false)
            .resizable(false)
            .anchor(Align2::CENTER_TOP, [0.0, 90.0])
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                ui.set_width(460.0);
                let edit = ui.add(
                    egui::TextEdit::singleline(&mut self.query)
                        .hint_text("What do you want to do?")
                        .char_limit(60)
                        .font(theme::font(2))
                        .desired_width(f32::INFINITY),
                );
                edit.request_focus();
                if edit.changed() {
                    self.selected = 0;
                }
                ui.add_space(4.0);
                if found.is_empty() {
                    ui.label(RichText::new("Nothing found").color(theme::text_secondary()));
                }
                let first = self.selected.saturating_sub(LINES - 1);
                ui.spacing_mut().item_spacing.y = 0.0;
                for (i, (_, e)) in found.iter().enumerate().skip(first).take(LINES) {
                    if line(ui, e, i == self.selected).clicked() {
                        chosen = Some(i);
                    }
                }
            });
        let outside = area.is_some_and(|a| a.response.clicked_elsewhere());
        let command = chosen
            .filter(|i| *i < found.len())
            .map(|i| found.swap_remove(i).1.command);
        if escape || outside || command.is_some() {
            self.open = false;
        }
        command
    }
}

fn line(ui: &mut egui::Ui, e: &Entry, selected: bool) -> egui::Response {
    let size = Vec2::new(ui.available_width(), 28.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    resp.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, &e.label)
    });
    let painter = ui.painter();
    if selected {
        painter.rect_filled(rect, 0.0, theme::ember_deep());
    } else if resp.hovered() {
        painter.rect_filled(rect, 0.0, theme::surface_hover());
    }
    let small = egui::TextStyle::Small.resolve(ui.style());
    let name = painter.text(
        egui::pos2(rect.left() + 10.0, rect.center().y),
        Align2::LEFT_CENTER,
        &e.label,
        theme::font(1),
        theme::text_primary(),
    );
    painter.text(
        egui::pos2(name.right() + 10.0, rect.center().y),
        Align2::LEFT_CENTER,
        e.group,
        small.clone(),
        theme::text_secondary(),
    );
    painter.text(
        egui::pos2(rect.right() - 10.0, rect.center().y),
        Align2::RIGHT_CENTER,
        &e.key,
        small,
        theme::accent(),
    );
    resp
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(finder: &mut Finder, has_doc: bool, events: Vec<egui::Event>) -> Option<Command> {
        let ctx = egui::Context::default();
        let mut command = None;
        let input = egui::RawInput {
            events,
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            command = finder.show(ctx, &Keymap::default(), KeyContext::default(), has_doc, &[]);
        });
        command
    }

    fn enter() -> Vec<egui::Event> {
        vec![egui::Event::Key {
            key: Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }]
    }

    #[test]
    fn typing_and_enter_run_the_best_match() {
        for (query, command) in [
            ("undo", Command::Undo),
            ("new lay", Command::AddLayer),
            (
                "settings shortcuts",
                Command::OpenSettings(SettingsTab::Shortcuts),
            ),
            ("palettes web", Command::OpenPalettesSite),
        ] {
            let mut finder = Finder {
                open: true,
                query: query.into(),
                selected: 0,
            };
            assert_eq!(run(&mut finder, true, enter()), Some(command), "{query}");
            assert!(!finder.open);
        }
    }

    #[test]
    fn names_come_before_groups() {
        let words = |label| rank(label, "Edit & selection", "sel");
        assert!(words("Select all") < words("Invert selection"));
        assert!(words("Invert selection") < words("Undo"));
        assert_eq!(rank("Undo", "Edit", "sel"), None);
    }

    #[test]
    fn without_an_image_only_what_works_is_offered() {
        let mut finder = Finder {
            open: true,
            query: "undo".into(),
            selected: 0,
        };
        assert_eq!(run(&mut finder, false, enter()), None);
        assert!(finder.open, "nothing found: stay open");
        finder.query = "new image".into();
        assert_eq!(run(&mut finder, false, enter()), Some(Command::NewDocument));
    }
}
