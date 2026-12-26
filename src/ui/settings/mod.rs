//! Settings window: a search box and a side menu of pages, with a header for the open one.

mod appearance;
mod discord;
mod drawing;
mod experimental;
mod general;
mod input;
mod keys;
mod plugins;
mod rows;
mod updates;

use rows::Rows;

use egui::{Color32, Rect, RichText, Sense, Vec2};

use super::icons::{paint_icon, Icon, Tint};
use super::keymap::Action;
use crate::config::Config;
use crate::integrations::discord_rpc::ConnectionState;
use crate::services::updater::UpdateStatus;
use crate::theme;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SettingsTab {
    #[default]
    General,
    Appearance,
    Drawing,
    Input,
    Shortcuts,
    Updates,
    Experimental,
    Plugins,
    Discord,
}

impl SettingsTab {
    pub const ALL: [SettingsTab; 9] = [
        SettingsTab::General,
        SettingsTab::Appearance,
        SettingsTab::Drawing,
        SettingsTab::Input,
        SettingsTab::Shortcuts,
        SettingsTab::Updates,
        SettingsTab::Experimental,
        SettingsTab::Plugins,
        SettingsTab::Discord,
    ];

    pub fn label(self) -> &'static str {
        match self {
            SettingsTab::General => "General",
            SettingsTab::Appearance => "Appearance",
            SettingsTab::Drawing => "Drawing",
            SettingsTab::Input => "Input",
            SettingsTab::Shortcuts => "Shortcuts",
            SettingsTab::Updates => "Updates",
            SettingsTab::Experimental => "Experimental",
            SettingsTab::Plugins => "Plugins",
            SettingsTab::Discord => "Discord",
        }
    }

    fn icon(self) -> Icon {
        match self {
            SettingsTab::General => Icon::Settings,
            SettingsTab::Appearance => Icon::Palette,
            SettingsTab::Drawing => Icon::Pencil,
            SettingsTab::Input => Icon::Pan,
            SettingsTab::Shortcuts => Icon::Keyboard,
            SettingsTab::Updates => Icon::Download,
            SettingsTab::Experimental => Icon::Flask,
            SettingsTab::Plugins => Icon::Plug,
            SettingsTab::Discord => Icon::Chat,
        }
    }

    fn description(self) -> &'static str {
        match self {
            SettingsTab::General => "Panels, autosave and links from the website.",
            SettingsTab::Appearance => "Interface size, motion and color themes.",
            SettingsTab::Drawing => "Grids, pencil and onion skin.",
            SettingsTab::Input => "Mouse, touchpad, pen tablet and touchscreen.",
            SettingsTab::Shortcuts => "Click a key, then press the new one.",
            SettingsTab::Updates => "Check for, download and install new versions of Kagero.",
            SettingsTab::Experimental => "New features to try. All of them start turned off.",
            SettingsTab::Plugins => "Add commands written in Lua, run safely in a sandbox.",
            SettingsTab::Discord => "Show what you're working on in your Discord profile.",
        }
    }

    /// Puts the options of this page back to their defaults. Pages that keep things the
    /// user made or installed (themes, plugins) can't be reset.
    fn reset(self, config: &mut Config) {
        let new = Config::default();
        match self {
            SettingsTab::General => {
                config.ui.timeline_visible = new.ui.timeline_visible;
                config.ui.side_panel_visible = new.ui.side_panel_visible;
                config.autosave = new.autosave;
            }
            SettingsTab::Appearance => {
                config.ui.scale_percent = new.ui.scale_percent;
                config.ui.reduce_motion = new.ui.reduce_motion;
            }
            SettingsTab::Drawing => {
                config.show_grid = new.show_grid;
                config.grid = new.grid;
                config.onion = new.onion;
                config.drawing.pixel_perfect = new.drawing.pixel_perfect;
            }
            SettingsTab::Input => {
                config.input = new.input;
                config.drawing.pen_pressure = new.drawing.pen_pressure;
            }
            SettingsTab::Shortcuts => config.shortcuts.clear(),
            SettingsTab::Updates => {
                let last = config.updates.last_check_unix;
                config.updates = new.updates;
                config.updates.last_check_unix = last;
            }
            SettingsTab::Experimental => config.experimental = new.experimental,
            SettingsTab::Discord => config.discord = new.discord,
            SettingsTab::Plugins => {}
        }
    }
}

/// The side menu, in groups.
const MENU: [(&str, &[SettingsTab]); 2] = [
    (
        "Kagero",
        &[
            SettingsTab::General,
            SettingsTab::Appearance,
            SettingsTab::Drawing,
            SettingsTab::Input,
            SettingsTab::Shortcuts,
            SettingsTab::Updates,
        ],
    ),
    (
        "Extras",
        &[
            SettingsTab::Experimental,
            SettingsTab::Plugins,
            SettingsTab::Discord,
        ],
    ),
];

/// What the user asked for in the settings window; executed by the app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsAction {
    /// A setting changed and should be saved.
    Save,
    CheckUpdates,
    DownloadUpdate,
    CancelDownload,
    InstallUpdate,
    RestorePrevious,
    DismissUpdateError,
    DiscordRetry,
    DiscordDisconnect,
    OpenRecoveryFolder,
    /// Show a theme on the whole window without saving it yet.
    PreviewTheme(String),
    KeepTheme,
    RevertTheme,
    ImportTheme,
    ExportTheme(String),
    DeleteTheme(String),
    OpenThemesFolder,
    ReloadThemes,
    OpenPluginsFolder,
    ReloadPlugins,
    InstallExamplePlugin,
    /// Open the website's palettes page.
    OpenPalettes,
    /// Turn opening `kagero://` links with this copy on or off.
    OpenLinks(bool),
    /// Go to the themes (from a search result).
    ShowThemes,
}

/// Read-only state the window displays.
pub struct SettingsView {
    pub update_status: UpdateStatus,
    pub discord_state: ConnectionState,
    pub discord_configured: bool,
    pub can_install: bool,
    pub has_backup: bool,
    /// Every theme (built-in first), the saved one, and the one being previewed.
    pub themes: Vec<crate::themes::Theme>,
    pub current_theme: String,
    pub theme_preview: Option<String>,
    /// Theme files that couldn't be used, and why.
    pub theme_problems: Vec<(String, String)>,
    /// Plugin folders found (usable or not).
    pub plugins: Vec<crate::plugins::Plugin>,
    pub keymap: super::keymap::Keymap,
    /// This copy opens links from the website.
    pub opens_links: bool,
    /// Why it can't.
    pub links_unavailable: Option<&'static str>,
}

#[derive(Default)]
pub struct SettingsWindow {
    pub open: bool,
    pub tab: SettingsTab,
    /// Text in the search box; not empty: results instead of a page.
    search: String,
    /// "Reset Page" was clicked once and waits for the second click.
    reset_armed: bool,
    /// The shortcut waiting for a key press (Shortcuts page).
    capturing: Option<Action>,
    /// Search text on the Shortcuts page.
    filter: String,
    /// Last note on the Shortcuts page ("Ctrl+P was taken from Fill").
    note: Option<String>,
}

impl SettingsWindow {
    pub fn open_at(&mut self, tab: SettingsTab) {
        self.open = true;
        self.go_to(tab);
    }

    /// Opens the window on the page shown last.
    pub fn open_last(&mut self) {
        self.open_at(self.tab);
    }

    fn go_to(&mut self, tab: SettingsTab) {
        self.tab = tab;
        self.search.clear();
        self.capturing = None;
        self.note = None;
        self.reset_armed = false;
    }

    /// While a shortcut waits for its new key, the app must not run shortcuts.
    pub fn is_capturing(&self) -> bool {
        self.open && self.capturing.is_some()
    }

    pub fn show(
        &mut self,
        ctx: &egui::Context,
        config: &mut Config,
        view: &SettingsView,
    ) -> Vec<SettingsAction> {
        let mut actions = Vec::new();
        if !self.open {
            self.capturing = None;
            return actions;
        }
        let mut open = true;
        let screen = ctx.screen_rect().size();
        let height = (screen.y - 120.0).clamp(320.0, 600.0);
        let width = (screen.x - 60.0).clamp(560.0, 800.0);
        egui::Window::new(RichText::new("Settings").strong())
            .id(egui::Id::new("kagero-settings"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.set_width(width);
                ui.set_height(height);
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(170.0);
                        self.menu(ui);
                    });
                    ui.add_space(6.0);
                    let x = ui.cursor().min.x;
                    ui.painter().vline(
                        x,
                        ui.max_rect().y_range(),
                        egui::Stroke::new(1.0_f32, theme::border()),
                    );
                    ui.add_space(14.0);
                    ui.vertical(|ui| {
                        ui.set_width(ui.available_width());
                        if self.search.trim().is_empty() {
                            self.page(ui, config, view, &mut actions);
                        } else {
                            self.results(ui, config, view, &mut actions);
                        }
                    });
                });
            });
        if actions.contains(&SettingsAction::ShowThemes) {
            self.go_to(SettingsTab::Appearance);
        }
        if !open {
            self.open = false;
            self.capturing = None;
            self.reset_armed = false;
        }
        actions
    }

    fn page(
        &mut self,
        ui: &mut egui::Ui,
        config: &mut Config,
        view: &SettingsView,
        actions: &mut Vec<SettingsAction>,
    ) {
        let tab = self.tab;
        page_header(ui, tab, |ui| {
            if tab == SettingsTab::Plugins {
                return;
            }
            let text = if self.reset_armed {
                RichText::new("Really reset?").color(theme::error())
            } else {
                RichText::new("Reset Page")
            };
            let resp = ui
                .button(text)
                .on_hover_text("Put every option on this page back to its default");
            if resp.clicked() {
                if self.reset_armed {
                    tab.reset(config);
                    self.capturing = None;
                    self.note = None;
                    actions.push(SettingsAction::Save);
                }
                self.reset_armed = !self.reset_armed;
            } else if self.reset_armed && ui.input(|i| i.pointer.any_click()) {
                self.reset_armed = false;
            }
        });
        egui::ScrollArea::vertical()
            .id_salt(("settings-page", tab.label()))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                // Leave room for the scroll bar beside the rows.
                ui.set_width(ui.available_width() - 6.0);
                match tab {
                    SettingsTab::Shortcuts => keys::show(
                        ui,
                        config,
                        &mut self.capturing,
                        &mut self.filter,
                        &mut self.note,
                        actions,
                    ),
                    SettingsTab::Plugins => plugins::show(ui, config, view, actions),
                    SettingsTab::Updates => updates::show(ui, view, actions),
                    SettingsTab::Discord => {
                        discord::show(ui, config.discord.enabled, view, actions)
                    }
                    _ => {}
                }
                let mut rows = Rows::new(ui, None);
                options(tab, &mut rows, config, view, actions);
                if rows.changed {
                    actions.push(SettingsAction::Save);
                }
            });
    }

    /// Every option of every page that matches the search.
    fn results(
        &mut self,
        ui: &mut egui::Ui,
        config: &mut Config,
        view: &SettingsView,
        actions: &mut Vec<SettingsAction>,
    ) {
        ui.label(
            RichText::new("Search results")
                .font(theme::font(2))
                .color(theme::text_primary()),
        );
        ui.separator();
        egui::ScrollArea::vertical()
            .id_salt("settings-results")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_width(ui.available_width() - 6.0);
                let mut rows = Rows::new(ui, Some(&self.search));
                for tab in MENU.iter().flat_map(|(_, tabs)| tabs.iter()) {
                    rows.page(tab.label());
                    options(*tab, &mut rows, config, view, actions);
                }
                let (shown, changed) = (rows.shown, rows.changed);
                if changed {
                    actions.push(SettingsAction::Save);
                }
                if shown == 0 {
                    hint(
                        ui,
                        "No option has these words. Shortcuts have their own search.",
                    );
                    if ui.button("Show Shortcuts").clicked() {
                        let query = std::mem::take(&mut self.search);
                        self.go_to(SettingsTab::Shortcuts);
                        self.filter = query;
                    }
                }
            });
    }

    fn menu(&mut self, ui: &mut egui::Ui) {
        ui.add_space(4.0);
        ui.add(
            egui::TextEdit::singleline(&mut self.search)
                .id_salt("settings-search")
                .hint_text("Search…")
                .char_limit(60)
                .desired_width(156.0),
        );
        let searching = !self.search.trim().is_empty();
        for (group, tabs) in MENU {
            ui.add_space(8.0);
            ui.label(
                RichText::new(group.to_uppercase())
                    .small()
                    .color(theme::text_secondary()),
            );
            ui.add_space(2.0);
            for &tab in tabs {
                let selected = !searching && self.tab == tab;
                if menu_row(ui, tab, selected).clicked() && !selected {
                    self.go_to(tab);
                }
            }
        }
    }
}

/// The options of a page that are made of rows.
fn options(
    tab: SettingsTab,
    rows: &mut Rows<'_>,
    config: &mut Config,
    view: &SettingsView,
    actions: &mut Vec<SettingsAction>,
) {
    match tab {
        SettingsTab::General => general::show(rows, config, view, actions),
        SettingsTab::Appearance => appearance::show(rows, config, view, actions),
        SettingsTab::Drawing => drawing::show(rows, config, view),
        SettingsTab::Input => input::show(rows, config),
        SettingsTab::Updates => updates::options(rows, config),
        SettingsTab::Experimental => experimental::show(rows, config),
        SettingsTab::Discord => discord::options(rows, config),
        SettingsTab::Shortcuts | SettingsTab::Plugins => {}
    }
}

/// A slider or number that was let go, or changed with the keyboard.
fn slider_done(resp: &egui::Response) -> bool {
    resp.drag_stopped() || (resp.changed() && !resp.dragged())
}

/// One row of the side menu: icon and label.
fn menu_row(ui: &mut egui::Ui, tab: SettingsTab, selected: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(166.0, 30.0), Sense::click());
    resp.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::SelectableLabel,
            true,
            selected,
            tab.label(),
        )
    });
    let painter = ui.painter();
    if selected {
        painter.rect_filled(rect, 0.0, theme::ember_deep());
        let bar = Rect::from_min_size(rect.min, Vec2::new(3.0, rect.height()));
        painter.rect_filled(bar, 0.0, theme::accent());
    } else if resp.hovered() {
        painter.rect_filled(rect, 0.0, theme::surface_hover());
    }
    let icon = Rect::from_center_size(
        egui::pos2(rect.left() + 20.0, rect.center().y),
        Vec2::splat(16.0),
    );
    paint_icon(painter, icon, tab.icon(), Tint::Normal);
    painter.text(
        egui::pos2(rect.left() + 38.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        tab.label(),
        egui::TextStyle::Body.resolve(ui.style()),
        if selected {
            theme::text_primary()
        } else {
            theme::text_secondary()
        },
    );
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Big icon, title and one-line description of the open page.
fn page_header(ui: &mut egui::Ui, tab: SettingsTab, buttons: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
        paint_icon(ui.painter(), rect, tab.icon(), Tint::Normal);
        ui.add_space(6.0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(
                RichText::new(tab.label())
                    .font(theme::font(2))
                    .color(theme::text_primary()),
            );
            ui.label(RichText::new(tab.description()).color(theme::text_secondary()));
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), buttons);
    });
    ui.add_space(4.0);
    ui.separator();
}

/// Section heading used on every settings page.
fn section(ui: &mut egui::Ui, title: &str) {
    ui.add_space(8.0);
    super::widgets::section(ui, title);
    ui.add_space(2.0);
}

/// Secondary explanatory text.
fn hint(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).small().color(theme::text_secondary()));
}

/// Colored status dot followed by text.
fn status_line(ui: &mut egui::Ui, color: Color32, text: &str) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
        super::widgets::pixel_dot(ui.painter(), rect.center(), 8.0, color);
        ui.label(RichText::new(text).color(theme::text_primary()));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(dir: &std::path::Path) -> SettingsView {
        let mut store = crate::plugins::PluginStore::load(Some(dir.to_path_buf()));
        store.install_example().expect("example");
        SettingsView {
            update_status: UpdateStatus::Idle,
            discord_state: ConnectionState::Disabled,
            discord_configured: false,
            can_install: false,
            has_backup: true,
            themes: crate::themes::builtins(),
            current_theme: crate::themes::DEFAULT_THEME.to_owned(),
            theme_preview: Some("Paper".to_owned()),
            theme_problems: vec![("bad.json".into(), "the color \"panel\" is missing".into())],
            plugins: store.plugins.clone(),
            keymap: Default::default(),
            opens_links: false,
            links_unavailable: None,
        }
    }

    fn temp(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("kagero-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn every_page_renders_within_the_window() {
        let dir = temp("settings-pages");
        let view = view(&dir);
        let mut config = Config::default();
        let mut window = SettingsWindow::default();
        for size in [Vec2::new(1280.0, 800.0), Vec2::new(820.0, 540.0)] {
            let ctx = egui::Context::default();
            for &tab in MENU.iter().flat_map(|(_, tabs)| tabs.iter()) {
                window.open_at(tab);
                for _ in 0..4 {
                    let input = egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, size)),
                        ..Default::default()
                    };
                    let _ = ctx.run(input, |ctx| {
                        let actions = window.show(ctx, &mut config, &view);
                        assert!(actions.is_empty(), "{tab:?}: {actions:?}");
                    });
                }
                let area = ctx
                    .memory(|m| m.area_rect(egui::Id::new("kagero-settings")))
                    .expect("shown");
                assert!(
                    area.width() < 850.0 && area.width() <= size.x && area.height() <= size.y,
                    "{tab:?} at {size}: window is {area}"
                );
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Rows found for a query over all pages.
    fn found(query: &str) -> usize {
        let dir = temp(&format!("settings-search-{}", query.len()));
        let view = view(&dir);
        let mut config = Config::default();
        let ctx = egui::Context::default();
        let mut shown = 0;
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let mut rows = Rows::new(ui, Some(query));
                for tab in MENU.iter().flat_map(|(_, tabs)| tabs.iter()) {
                    rows.page(tab.label());
                    options(*tab, &mut rows, &mut config, &view, &mut Vec::new());
                }
                shown = rows.shown;
            });
        });
        let _ = std::fs::remove_dir_all(&dir);
        shown
    }

    #[test]
    fn the_search_finds_options_on_every_page() {
        for query in [
            "autosave",
            "theme",
            "custom grid",
            "PRESSURE",
            "touchpad",
            "prerelease",
            "pixel font",
            "discord",
            "interface size",
        ] {
            assert!(found(query) > 0, "{query}");
        }
        assert_eq!(found("no such option"), 0);
        assert!(found("grid") < found(""), "a search narrows the list");
    }

    #[test]
    fn resetting_a_page_leaves_the_others_and_the_users_things_alone() {
        let mut c = Config::default();
        c.grid.enabled = true;
        c.drawing.pixel_perfect = true;
        c.drawing.pen_pressure = false;
        c.ui.scale_percent = 150;
        c.experimental.pixel_font = true;
        c.shortcuts.insert("tool.pencil".into(), "P".into());
        c.theme = "Paper".into();
        SettingsTab::Drawing.reset(&mut c);
        assert!(!c.grid.enabled && !c.drawing.pixel_perfect);
        assert!(!c.drawing.pen_pressure && c.ui.scale_percent == 150);
        for tab in MENU.iter().flat_map(|(_, tabs)| tabs.iter()) {
            tab.reset(&mut c);
        }
        let expected = Config {
            theme: "Paper".into(),
            ..Config::default()
        };
        assert_eq!(
            serde_json::to_value(&c).unwrap(),
            serde_json::to_value(&expected).unwrap()
        );
    }
}
