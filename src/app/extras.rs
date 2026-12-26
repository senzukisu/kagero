//! Text, fonts, links from the website and the experimental windows.

use super::*;
use crate::services::{links, setup};

impl KageroApp {
    /// Commands of the plugins that are turned on: plugin id, command id, label.
    pub(super) fn plugin_commands(&self) -> Vec<(String, String, String)> {
        self.plugins
            .plugins
            .iter()
            .filter(|p| p.is_valid() && self.config.plugins.enabled.contains(&p.id()))
            .filter_map(|p| p.manifest.as_ref())
            .flat_map(|m| {
                m.commands.iter().map(move |c| {
                    let label = format!("{}: {}", m.name, c.title);
                    (m.id.clone(), c.id.clone(), label)
                })
            })
            .collect()
    }

    /// Puts the text being typed on the layer. `false` if the layer can't be edited: the
    /// text stays, and the status bar says why.
    pub(super) fn place_text(&mut self) -> bool {
        let Some(editor) = self.editor.as_mut().filter(|e| e.text.is_some()) else {
            return true;
        };
        match editor.place_text() {
            Ok(_) => true,
            Err(e) => {
                self.status_error(format!(
                    "The text was not placed: {e}. Esc discards the text"
                ));
                false
            }
        }
    }

    pub(super) fn load_font(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .set_title("Load Font")
            .add_filter("Fonts", &["ttf", "otf"])
            .pick_file()
        else {
            return;
        };
        match self.fonts.add(&path) {
            Ok(index) => {
                if let Some(editor) = &mut self.editor {
                    editor.text_style.font = index;
                }
                self.success("The font was added");
            }
            Err(e) => self.status_error(format!("The font was not added: {e}")),
        }
    }

    pub(super) fn open_reference(&mut self, ctx: &egui::Context) {
        let Some(path) = rfd::FileDialog::new()
            .set_title("Reference Image")
            .add_filter("Pictures", &["png", "jpg", "jpeg", "webp", "gif"])
            .pick_file()
        else {
            return;
        };
        match extra_windows::Reference::load(ctx, &path) {
            Ok(picture) => self.reference = Some(picture),
            Err(e) => self.status_error(format!("The picture was not opened: {e}")),
        }
    }

    /// The text box and the experimental windows.
    pub(super) fn canvas_windows(&mut self, ctx: &egui::Context, commands: &mut Vec<Command>) {
        let Some(editor) = &mut self.editor else {
            return;
        };
        if editor.text.is_some() {
            let view = self.canvas.view(editor.document());
            crate::ui::text_editor::show(ctx, editor, self.fonts.all(), view, commands);
        } else {
            crate::ui::text_editor::finished(ctx);
        }
        let x = &mut self.config.experimental;
        let before = *x;
        if x.preview_window {
            let doc = editor.document();
            let size = (doc.width(), doc.height());
            let playing = self.player.is_playing();
            if let Some(texture) = self.canvas.image_texture(ctx, doc, playing) {
                let (open, scale) = (&mut x.preview_window, &mut x.preview_scale);
                extra_windows::preview(ctx, texture, size, open, scale);
            }
        }
        if x.reference_window {
            let open = &mut x.reference_window;
            let picked = extra_windows::reference(ctx, self.reference.as_ref(), open, commands);
            if let Some(color) = picked {
                editor.primary = color;
            }
        }
        if *x != before {
            self.schedule_config_save();
        }
    }

    /// Links that arrived from the website.
    pub(super) fn poll_links(&mut self, ctx: &egui::Context) {
        let arrived: Vec<String> = self.links.iter().flat_map(|l| l.try_iter()).collect();
        for link in arrived {
            self.open_link(&link);
            // Come to the front, or at least blink in the taskbar.
            ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(ViewportCommand::Focus);
            ctx.send_viewport_cmd(ViewportCommand::RequestUserAttention(
                egui::UserAttentionType::Informational,
            ));
        }
    }

    /// Installs the palette of a `kagero://` link and selects it.
    pub fn open_link(&mut self, link: &str) {
        let palette = match links::parse(link) {
            Ok(palette) => palette,
            Err(e) => {
                tracing::warn!("link not opened: {e}");
                self.status_error(format!("The link was not opened: {e}"));
                return;
            }
        };
        let (name, count) = (palette.name.clone(), palette.colors.len());
        // Clicking the same palette twice selects the one that is already there.
        let known = self
            .config
            .palettes
            .iter()
            .position(|p| p.colors == palette.colors);
        if let Some(i) = known {
            self.config.active_palette = i;
            let name = self.config.active_palette().name.clone();
            self.info(format!("You already have this palette: “{name}”"));
        } else if self.config.add_palette(palette) {
            self.success(format!("Added the palette “{name}” · {count} colors"));
        } else {
            self.status_error("Too many palettes — delete one first");
            return;
        }
        self.schedule_config_save();
    }

    /// Settings → General: opening links with this copy of Kagero.
    pub(super) fn set_opens_links(&mut self, on: bool) {
        let result = update_installer::install_dir()
            .map_err(|e| e.to_string())
            .and_then(|dir| {
                let changed = if on {
                    setup::register_links(&dir)
                } else {
                    setup::unregister_links(&dir)
                };
                changed.map(|()| setup::opens_links(&dir))
            });
        match result {
            Ok(opens) => self.opens_links = opens,
            Err(e) => self.status_error(format!("Windows didn't accept the change: {e}")),
        }
    }
}
