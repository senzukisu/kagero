//! The rows every Settings page is made of: a name and an explanation on the left, the
//! control on the right.
//!
//! The search box runs all pages through the same rows and shows only those that match,
//! so an option can't be missing from the search.

use egui::{Align, Layout, RichText, Sense, Ui, Vec2};

use crate::theme;
use crate::ui::widgets;

/// Width reserved for the control of a row.
const CONTROL: f32 = 210.0;

pub struct Rows<'a> {
    pub ui: &'a mut Ui,
    /// Search text in lower case; `None` shows everything.
    query: Option<String>,
    /// A heading that is drawn once a row below it is.
    heading: Option<String>,
    page: Option<&'static str>,
    /// How many rows were drawn.
    pub shown: usize,
    pub changed: bool,
}

impl<'a> Rows<'a> {
    pub fn new(ui: &'a mut Ui, query: Option<&str>) -> Self {
        Self {
            ui,
            query: query.map(|q| q.trim().to_lowercase()),
            heading: None,
            page: None,
            shown: 0,
            changed: false,
        }
    }

    pub fn is_search(&self) -> bool {
        self.query.is_some()
    }

    /// Names the page the next rows belong to (shown in search results).
    pub fn page(&mut self, name: &'static str) {
        self.page = Some(name);
        self.heading = None;
    }

    pub fn section(&mut self, title: &str) {
        self.heading = Some(title.to_owned());
    }

    /// Whether a row with this text should be drawn; draws the pending heading if so.
    fn wanted(&mut self, label: &str, hint: &str) -> bool {
        let page = self.page.unwrap_or_default();
        if let Some(query) = &self.query {
            let heading = self.heading.as_deref().unwrap_or_default();
            let text = format!("{page} {heading} {label} {hint}").to_lowercase();
            if !query.split_whitespace().all(|word| text.contains(word)) {
                return false;
            }
        }
        self.shown += 1;
        // In the search every row says where it is, so headings would only repeat it.
        if let Some(title) = self.heading.take_if(|_| self.query.is_none()) {
            self.ui.add_space(10.0);
            widgets::section(self.ui, &title);
            self.ui.add_space(4.0);
        }
        true
    }

    /// A row with any control. `control` returns whether it changed the setting.
    pub fn row(&mut self, label: &str, hint: &str, control: impl FnOnce(&mut Ui) -> bool) {
        if !self.wanted(label, hint) {
            return;
        }
        let place = self.query.as_ref().and(self.page);
        let (changed, _) = frame(self.ui, CONTROL, label, hint, place, control);
        self.changed |= changed;
    }

    /// An on/off row; clicking anywhere on it switches it.
    pub fn toggle(&mut self, value: &mut bool, label: &str, hint: &str) {
        if !self.wanted(label, hint) {
            return;
        }
        let place = self.query.as_ref().and(self.page);
        let mut switched = false;
        let before = *value;
        let (_, rect) = frame(self.ui, 60.0, label, hint, place, |ui| {
            switched |= widgets::switch(ui, value, label).changed();
        });
        let id = self.ui.id().with(("row", label));
        let row = self.ui.interact(rect, id, Sense::click());
        if row.clicked() && !switched {
            *value = !before;
            switched = true;
        }
        self.changed |= switched;
    }

    /// Text that belongs to the page, not to one option. Left out of the search.
    pub fn note(&mut self, text: &str) {
        if self.query.is_none() {
            if let Some(title) = self.heading.take() {
                self.ui.add_space(10.0);
                widgets::section(self.ui, &title);
            }
            self.ui.add_space(2.0);
            super::hint(self.ui, text);
        }
    }
}

/// One row on its own background: texts on the left, the control centered beside them.
/// Returns what the control returned and the area of the row.
fn frame<R>(
    ui: &mut Ui,
    control_width: f32,
    label: &str,
    hint: &str,
    place: Option<&str>,
    control: impl FnOnce(&mut Ui) -> R,
) -> (R, egui::Rect) {
    let row = egui::Frame::new()
        .fill(theme::surface().gamma_multiply(0.55))
        .inner_margin(egui::Margin::symmetric(12, 9))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_top(|ui| {
                let left = Vec2::new((ui.available_width() - control_width).max(160.0), 0.0);
                let height = ui
                    .allocate_ui_with_layout(left, Layout::top_down(Align::Min), |ui| {
                        // A lone name is centered on the control's height.
                        if hint.is_empty() && place.is_none() {
                            ui.add_space(4.0);
                        }
                        texts(ui, label, hint, place);
                    })
                    .response
                    .rect
                    .height()
                    .max(26.0);
                let right = Vec2::new(ui.available_width(), height);
                let layout = Layout::right_to_left(Align::Center);
                ui.allocate_ui_with_layout(right, layout, control).inner
            })
            .inner
        });
    (row.inner, row.response.rect)
}

fn texts(ui: &mut Ui, label: &str, hint: &str, place: Option<&str>) {
    ui.spacing_mut().item_spacing.y = 2.0;
    if let Some(place) = place {
        ui.label(RichText::new(place).small().color(theme::accent()));
    }
    let selectable = |text: RichText| egui::Label::new(text).wrap().selectable(false);
    ui.add(selectable(
        RichText::new(label).color(theme::text_primary()),
    ));
    if !hint.is_empty() {
        ui.add(selectable(
            RichText::new(hint).small().color(theme::text_secondary()),
        ));
    }
}
