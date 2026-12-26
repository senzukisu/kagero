//! The Text tool: text stays a draft until it is placed, then it is ordinary pixels.

use super::{EditError, Editor};
use crate::core::text::{Ink, TextImage};

/// Text being typed.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TextDraft {
    /// Image pixel of the top-left corner of the text.
    pub pos: (i32, i32),
    pub text: String,
    /// The text as it will look; the app renders it again after every change.
    pub image: TextImage,
}

impl TextDraft {
    /// Where the rendered image goes (the outline reaches a pixel further out).
    pub fn origin(&self) -> (i32, i32) {
        (
            self.pos.0.saturating_sub(self.image.margin),
            self.pos.1.saturating_sub(self.image.margin),
        )
    }
}

impl Editor {
    /// Puts the draft on the active layer (one undo step): the letters in the primary
    /// color, the outline in the secondary one, only inside the selection. Returns
    /// whether anything changed. If the layer can't be edited the draft is kept.
    pub fn place_text(&mut self) -> Result<bool, EditError> {
        let Some(draft) = self.text.clone() else {
            return Ok(false);
        };
        if draft.image.is_blank() {
            self.text = None;
            return Ok(false);
        }
        let (ox, oy) = draft.origin();
        let (ink, edge) = (self.primary, self.secondary);
        let clip = self.doc.selection_shape().cloned();
        let clipped = clip.is_some();
        let changed = self.edit_region("Text", None, |cel| {
            for y in 0..draft.image.height {
                for x in 0..draft.image.width {
                    let color = match draft.image.get(x, y) {
                        Ink::None => continue,
                        Ink::Text => ink,
                        Ink::Outline => edge,
                    };
                    let (px, py) = (ox.saturating_add(x as i32), oy.saturating_add(y as i32));
                    if clip.as_ref().is_none_or(|s| s.contains(px, py)) {
                        if let Some(index) = cel.index_of(px, py) {
                            cel.set_index(index, color);
                        }
                    }
                }
            }
        })?;
        self.text = None;
        if changed {
            self.used_color = Some(ink);
        } else {
            self.missed_selection |= clipped;
        }
        Ok(changed)
    }
}
