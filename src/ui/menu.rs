//! Main menu bar.

use std::path::PathBuf;

use egui::{Button, RichText, Ui};

use super::keymap::{Action as A, Keymap};
use super::settings::SettingsTab;
use super::Command as C;
use crate::config::Config;
use crate::editor::{Editor, ToolKind, Transform};
use crate::export::ExportKind;
use crate::theme;

/// What the menu shows as check marks and labels.
pub struct MenuState<'a> {
    pub editor: Option<&'a Editor>,
    pub config: &'a Config,
    pub playing: bool,
    pub keymap: &'a Keymap,
    /// Commands of turned-on plugins: plugin id, command id, menu label.
    pub plugin_commands: &'a [(String, String, String)],
    /// A plugin command is running.
    pub plugin_running: bool,
}

/// One open menu, with short ways to add entries.
struct Menu<'a, 'c> {
    ui: &'a mut Ui,
    state: &'a MenuState<'a>,
    commands: &'c mut Vec<C>,
}

impl Menu<'_, '_> {
    fn add(&mut self, text: &str, keys: &str, enabled: bool, command: C) {
        self.button(text, keys, enabled, command);
    }

    fn button(&mut self, text: &str, keys: &str, enabled: bool, command: C) -> egui::Rect {
        let button = Button::new(text).shortcut_text(keys);
        let resp = self.ui.add_enabled(enabled, button);
        if resp.clicked() {
            self.commands.push(command);
            self.ui.close_menu();
        }
        resp.rect
    }

    /// An entry that has a shortcut.
    fn action(&mut self, text: &str, action: A, enabled: bool, command: C) {
        self.add(text, &self.state.keymap.label(action), enabled, command);
    }

    /// An entry without a shortcut.
    fn item(&mut self, text: &str, enabled: bool, command: C) {
        self.add(text, "", enabled, command);
    }

    /// An entry with a check mark.
    fn check(&mut self, text: &str, action: Option<A>, enabled: bool, on: bool, command: C) {
        let keys = action.map(|a| self.state.keymap.label(a));
        // Room for the mark, so switched-on and switched-off names line up.
        let text = format!("      {text}");
        let rect = self.button(&text, &keys.unwrap_or_default(), enabled, command);
        let center = egui::pos2(rect.left() + 12.0, rect.center().y);
        let mark = egui::Rect::from_center_size(center, egui::Vec2::splat(10.0));
        let color = if on { theme::accent() } else { theme::border() };
        super::widgets::outline(self.ui.painter(), mark, color);
        if on {
            self.ui.painter().rect_filled(mark.shrink(3.0), 0.0, color);
        }
    }

    fn line(&mut self) {
        self.ui.separator();
    }

    fn has_doc(&self) -> bool {
        self.state.editor.is_some()
    }

    /// There is an image and no preview is playing.
    fn editable(&self) -> bool {
        self.has_doc() && !self.state.playing
    }

    fn has_selection(&self) -> bool {
        self.state.editor.is_some_and(|e| e.selection().is_some())
    }
}

/// The name of a menu and what draws it.
type Entry = (&'static str, fn(&mut Menu<'_, '_>));

pub fn show(ui: &mut Ui, state: &MenuState<'_>, commands: &mut Vec<C>) {
    let menus: [Entry; 9] = [
        ("File", file),
        ("Edit", edit),
        ("Image", image),
        ("Tools", tools),
        ("View", view),
        ("Layer", layer),
        ("Frame", frame),
        ("Plugins", plugins),
        ("Help", help),
    ];
    egui::menu::bar(ui, |ui| {
        ui.spacing_mut().button_padding.x = 7.0;
        for (name, contents) in menus {
            ui.menu_button(name, |ui| {
                contents(&mut Menu {
                    ui,
                    state,
                    commands,
                });
            });
        }
    });
}

fn file(m: &mut Menu<'_, '_>) {
    let doc = m.has_doc();
    m.action("New…", A::NewDocument, true, C::NewDocument);
    m.action("Open…", A::Open, true, C::Open);
    let recent: &[PathBuf] = &m.state.config.recent_files;
    let commands = &mut *m.commands;
    m.ui.add_enabled_ui(!recent.is_empty(), |ui| {
        ui.menu_button("Open Recent", |ui| {
            for path in recent {
                if ui.button(path.display().to_string()).clicked() {
                    commands.push(C::OpenPath(path.clone()));
                    ui.close_menu();
                }
            }
        });
    });
    m.item("Recover Projects…", true, C::OpenRecovery);
    m.line();
    m.action("Save", A::Save, doc, C::Save);
    m.action("Save As…", A::SaveAs, doc, C::SaveAs);
    m.line();
    m.action("Export…", A::Export, doc, C::OpenExport(ExportKind::Image));
    m.action("Quick Export as PNG…", A::ExportFrame, doc, C::ExportPng);
    m.item(
        "Export Animation…",
        doc,
        C::OpenExport(ExportKind::Animation),
    );
    m.item(
        "Export Sprite Sheet…",
        doc,
        C::OpenExport(ExportKind::SpriteSheet),
    );
    m.line();
    m.action("Settings…", A::Settings, true, C::OpenSettingsAgain);
    m.line();
    m.action("Close Image", A::Close, doc, C::CloseDocument);
    m.add("Exit", "Alt+F4", true, C::Exit);
}

fn edit(m: &mut Menu<'_, '_>) {
    let (undo, redo) = m.state.editor.map_or((None, None), |e| {
        (e.history().undo_label(), e.history().redo_label())
    });
    let with = |word: &str, label: Option<&str>| match label {
        Some(l) => format!("{word} {l}"),
        None => word.to_owned(),
    };
    m.action(&with("Undo", undo), A::Undo, undo.is_some(), C::Undo);
    m.action(&with("Redo", redo), A::Redo, redo.is_some(), C::Redo);
    m.line();
    let editable = m.editable();
    let selected = m.has_selection();
    let clipboard = m.state.editor.is_some_and(|e| e.clipboard.is_some());
    m.add("Cut", "Ctrl+X", editable && selected, C::Cut);
    m.add("Copy", "Ctrl+C", selected, C::Copy);
    m.add("Paste", "Ctrl+V", editable && clipboard, C::Paste);
    m.action(
        "Duplicate Selection",
        A::Duplicate,
        editable && selected,
        C::DuplicateSelection,
    );
    m.action(
        "Delete Selection",
        A::DeleteSelection,
        editable && selected,
        C::DeleteSelection,
    );
    m.line();
    m.action("Select All", A::SelectAll, editable, C::SelectAll);
    m.add("Deselect", "Esc", selected, C::Deselect);
    m.action(
        "Invert Selection",
        A::InvertSelection,
        editable,
        C::InvertSelection,
    );
    m.line();
    m.action(
        "Use Selection as Brush",
        A::BrushFromSelection,
        selected,
        C::BrushFromSelection,
    );
    m.item("Manage Brushes…", m.has_doc(), C::ManageBrushes);
    m.action("Swap Colors", A::SwapColors, m.has_doc(), C::SwapColors);
}

fn image(m: &mut Menu<'_, '_>) {
    let editable = m.editable();
    m.action("Canvas Size…", A::CanvasSize, editable, C::OpenCanvasSize);
    m.action("Crop", A::Crop, editable, C::SetTool(ToolKind::Crop));
    m.item(
        "Crop to Selection",
        editable && m.has_selection(),
        C::CropToSelection,
    );
    m.item("Convert to Palette…", editable, C::OpenConvertPalette);
    m.line();
    let target = if m.has_selection() {
        "selection"
    } else {
        "layer"
    };
    m.ui.label(
        RichText::new(format!("Applies to the {target}"))
            .small()
            .weak(),
    );
    for (text, action, kind) in [
        (
            "Flip Horizontal",
            Some(A::FlipHorizontal),
            Transform::FlipHorizontal,
        ),
        (
            "Flip Vertical",
            Some(A::FlipVertical),
            Transform::FlipVertical,
        ),
        (
            "Rotate 90° Clockwise",
            Some(A::RotateCw),
            Transform::Rotate90,
        ),
        (
            "Rotate 90° Counterclockwise",
            Some(A::RotateCcw),
            Transform::Rotate270,
        ),
        ("Rotate 180°", None, Transform::Rotate180),
    ] {
        let keys = action.map(|a| m.state.keymap.label(a));
        m.add(
            text,
            &keys.unwrap_or_default(),
            editable,
            C::Transform(kind),
        );
    }
}

fn tools(m: &mut Menu<'_, '_>) {
    let current = m.state.editor.map(|e| e.tool);
    for tool in ToolKind::ALL {
        let action = Some(A::for_tool(tool));
        let on = current == Some(tool);
        m.check(tool.name(), action, m.has_doc(), on, C::SetTool(tool));
    }
}

fn view(m: &mut Menu<'_, '_>) {
    let doc = m.has_doc();
    let c = m.state.config;
    m.action("Zoom In", A::ZoomIn, doc, C::ZoomIn);
    m.action("Zoom Out", A::ZoomOut, doc, C::ZoomOut);
    m.action("Actual Size (100%)", A::ActualSize, doc, C::ZoomActual);
    m.action("Fit to Window", A::Fit, doc, C::FitCanvas);
    m.action("Center Canvas", A::Center, doc, C::CenterCanvas);
    m.line();
    m.check(
        "Pixel Grid",
        Some(A::Grid),
        true,
        c.show_grid,
        C::ToggleGrid,
    );
    let cells = format!("Custom Grid ({}×{})", c.grid.width, c.grid.height);
    m.check(
        &cells,
        Some(A::CustomGrid),
        true,
        c.grid.enabled,
        C::ToggleCustomGrid,
    );
    m.check(
        "Onion Skin",
        Some(A::OnionSkin),
        doc,
        c.onion.enabled,
        C::ToggleOnionSkin,
    );
    m.check(
        "Tiled View",
        None,
        doc,
        c.experimental.tiled_view,
        C::ToggleTiledView,
    );
    m.line();
    m.check(
        "Timeline",
        Some(A::Timeline),
        true,
        c.ui.timeline_visible,
        C::ToggleTimeline,
    );
    m.check(
        "Colors & Layers Panel",
        Some(A::SidePanel),
        true,
        c.ui.side_panel_visible,
        C::ToggleSidePanel,
    );
    let x = c.experimental;
    m.check(
        "Preview Window",
        None,
        doc,
        x.preview_window,
        C::TogglePreviewWindow,
    );
    m.check(
        "Reference Image",
        None,
        doc,
        x.reference_window,
        C::ToggleReferenceWindow,
    );
}

fn layer(m: &mut Menu<'_, '_>) {
    let editable = m.editable();
    let editor = m.state.editor;
    let (count, active, room) = editor.map_or((0, 0, false), |e| {
        let d = e.document();
        (d.layer_count(), d.active_index(), d.can_add_layer().is_ok())
    });
    let mergeable = editable && editor.is_some_and(|e| e.can_merge_down(active).is_ok());
    m.action("New Layer", A::NewLayer, room && editable, C::AddLayer);
    m.action(
        "Duplicate Layer",
        A::DuplicateLayer,
        room && editable,
        C::DuplicateLayer,
    );
    m.action("Merge Down", A::MergeDown, mergeable, C::MergeDown);
    m.item("Delete Layer", count > 1 && editable, C::DeleteLayer);
    m.action(
        "Rename Layer…",
        A::RenameLayer,
        editable,
        C::BeginRenameLayer(active),
    );
    m.line();
    if let Some(layer) = editor.and_then(|e| e.document().layers().get(active)) {
        m.check(
            "Visible",
            None,
            editable,
            layer.visible,
            C::ToggleLayerVisibility(active),
        );
        let mut lock = layer.props();
        lock.locked = !lock.locked;
        m.check(
            "Lock Layer",
            None,
            editable,
            layer.locked,
            C::SetLayerProps(active, lock),
        );
        let mut alpha = layer.props();
        alpha.alpha_lock = !alpha.alpha_lock;
        m.check(
            "Alpha Lock",
            None,
            editable,
            layer.alpha_lock,
            C::SetLayerProps(active, alpha),
        );
        m.line();
    }
    m.action(
        "Move Up",
        A::LayerUp,
        editable && active + 1 < count,
        C::LayerUp,
    );
    m.action(
        "Move Down",
        A::LayerDown,
        editable && active > 0,
        C::LayerDown,
    );
}

fn frame(m: &mut Menu<'_, '_>) {
    let doc = m.has_doc();
    let editable = m.editable();
    let playing = m.state.playing;
    let (count, active, room, tags) = m.state.editor.map_or((0, 0, false, false), |e| {
        let d = e.document();
        (
            d.frame_count(),
            d.active_frame_index(),
            d.can_add_frame().is_ok(),
            !d.tags().is_empty(),
        )
    });
    let play = if playing {
        "Stop Preview"
    } else {
        "Play Preview"
    };
    m.action(
        play,
        A::Play,
        doc && (count > 1 || playing),
        C::TogglePlayback,
    );
    m.action("First Frame", A::FirstFrame, doc, C::FirstFrame);
    m.action("Previous Frame", A::PrevFrame, doc, C::PrevFrame);
    m.action("Next Frame", A::NextFrame, doc, C::NextFrame);
    m.line();
    m.action("New Frame", A::NewFrame, editable && room, C::AddFrame);
    m.action(
        "Duplicate Frame",
        A::DuplicateFrame,
        editable && room,
        C::DuplicateFrame,
    );
    m.item(
        "Delete Frame",
        editable && count > 1,
        C::DeleteFrame(active),
    );
    m.item(
        "Move Frame Left",
        editable && active > 0,
        C::MoveFrameLeft(active),
    );
    m.item(
        "Move Frame Right",
        editable && active + 1 < count,
        C::MoveFrameRight(active),
    );
    m.line();
    m.action("New Tag…", A::NewTag, editable, C::NewTag);
    m.action("Previous Tag", A::PrevTag, tags, C::PrevTag);
    m.action("Next Tag", A::NextTag, tags, C::NextTag);
}

fn plugins(m: &mut Menu<'_, '_>) {
    let ready = m.editable() && !m.state.plugin_running;
    if m.state.plugin_commands.is_empty() {
        m.ui.add_enabled(false, Button::new("No plugins turned on"));
    }
    for (plugin, command, label) in m.state.plugin_commands {
        m.item(label, ready, C::RunPlugin(plugin.clone(), command.clone()));
    }
    m.line();
    m.item("Manage Plugins…", true, C::ManagePlugins);
}

fn help(m: &mut Menu<'_, '_>) {
    m.action("Find a Command…", A::FindCommand, true, C::FindCommand);
    m.item(
        "Keyboard Shortcuts…",
        true,
        C::OpenSettings(SettingsTab::Shortcuts),
    );
    m.line();
    m.item("Kagero Website", true, C::OpenSite);
    m.item("Get Palettes…", true, C::OpenPalettesSite);
    m.item("Documentation", true, C::OpenDocs);
    m.line();
    m.item("Check for Updates…", true, C::CheckForUpdates);
    m.item("Licenses…", true, C::Licenses);
    m.item("About Kagero", true, C::About);
}
