//! Copy and Cut of selected label text.
//!
//! The text box is egui's, and egui does all a person sees of a copy or a cut: it takes the characters selected, takes them out of the box
//! for a cut and keeps the change in the box's own undo, but what it would put on the system clipboard is plain text. So the window lets egui
//! do that, reads back which characters egui took ([`Watch`]), and puts the engine's offers for those characters there in place of egui's
//! copy: Rich Text Format on a desktop and HTML in a browser, with the plain text beside either (`system_clipboard/label_text.rs`). Nothing
//! is sent to the drawing: a cut is sent with the rest of the edit, as one step of Undo. **Home > Copy and Cut do the same while characters
//! are selected in the box** (`docs/commands/clipboard.md`, "Copy and Cut while a text box is open"): the command asks the
//! box ([`Asked`]), which is handed the event its key sends when it is next drawn. A box that is no shape yet is read on a copy of the drawing in which it
//! is made. A label of fields alone has no characters for egui to take: the window copies the fields, and a cut takes them out with `shape.set_text`.

mod asked;
mod watch;

pub(in crate::edit) use asked::Asked;
pub(in crate::edit) use watch::Watch;

use std::ops::Range;
use std::sync::Arc;

use diacraft_engine::doc::Document;
use diacraft_engine::draw::shown_text_view;
use diacraft_engine::formatting::{TextOffers, copy_offers, copy_offers_in, copy_whole_offers, copy_whole_offers_in};
use diacraft_engine::measure::SharedFonts;
use diacraft_i18n::reason;
use egui::{Context, Event, OutputCommand};
use serde_json::json;

use super::text::{TextEditing, is_storable, storable};
use crate::app::DiacraftApp;

/// What egui took from the box in a frame.
pub(in crate::edit) struct Taken {
    /// The box's characters before it.
    text: String,
    /// The characters of `text` taken.
    from: usize,
    to: usize,
    /// The drawing the picture of `text` was made from, and the shape of it that holds it.
    drawn: Option<(Arc<Document>, u32)>,
    /// Where egui's output holds the copy it made of them.
    commands: Range<usize>,
}

impl DiacraftApp {
    /// Whether something is selected in the text box that is open, characters or the fields that are all of a label: Copy and Cut act on it.
    pub(crate) fn text_selected_in_the_box(&self) -> bool {
        self.edited_text_selection().is_some_and(|(from, to)| from < to) || self.ui.edit.text.as_ref().is_some_and(TextEditing::selects_only_fields)
    }

    /// Asks the open box to copy the characters selected in it, or with `cut` to cut them, when it is next drawn: in the same frame for a press on the ribbon,
    /// which is drawn first. `false`, and nothing asked, when no characters are selected in a box.
    pub(crate) fn ask_the_box_to_copy(&mut self, cut: bool) -> bool {
        if !self.text_selected_in_the_box() {
            return false;
        }
        let Some(editing) = self.ui.edit.text.as_mut() else { return false };
        editing.asked = Some(if cut { Asked::Cut } else { Asked::Copy });
        true
    }

    /// Puts on the system clipboard the engine's offers for what egui took from the box, and takes back the plain copy egui made. When the engine
    /// cannot read the text, egui's copy stands.
    pub(in crate::edit) fn copy_label_text(&mut self, ctx: &Context, taken: &Taken) {
        let Some(offers) = self.label_offers(taken) else { return };
        let mut at = 0_usize;
        ctx.output_mut(|o| {
            o.commands.retain(|command| {
                let of_the_box = taken.commands.contains(&at);
                at = at.saturating_add(1);
                !(of_the_box && matches!(command, OutputCommand::CopyText(_)))
            });
        });
        self.hand_over_offers(offers);
    }

    /// Copies, or with [`Asked::Cut`] cuts, the fields that are all of the label of the open box, which holds no characters of it. A cut takes them out of the shape's
    /// text in one step of Undo. Fields that show nothing give nothing to copy, and then nothing is cut.
    pub(in crate::edit) fn copy_the_fields(&mut self, ctx: &Context, asked: Asked) {
        let Some(editing) = self.ui.edit.text.as_ref() else { return };
        let (page, id) = (editing.page, editing.id);
        let Some(offers) = self.ui.edit.text_canvas.placed().and_then(|placed| self.shape_offers(&placed.doc, page, placed.shape, None)) else {
            return;
        };
        if offers.text.is_empty() {
            return;
        }
        self.hand_over_offers(offers);
        if matches!(asked, Asked::Cut) && self.run_edit("shape.set_text", &json!({"id": id, "text": "", "page": page})).is_some() {
            self.reopen_text(page, id, Some((0, 0)));
        }
        ctx.request_repaint();
    }

    /// Says what the offers leave out, and puts them on the system clipboard at the end of the frame.
    fn hand_over_offers(&mut self, offers: TextOffers) {
        if !offers.notes.is_empty() {
            self.set_notice(&offers.notes.iter().map(|note| reason(note)).collect::<Vec<_>>().join("; "));
        }
        self.queue_label_copy(offers);
    }

    /// The engine's offers for what egui took, read of the drawing the picture is made from, which holds what was typed and is not yet sent, and a box that is no shape yet. `None` when
    /// the engine cannot read it, or that drawing could not take the text.
    fn label_offers(&self, taken: &Taken) -> Option<TextOffers> {
        let page = self.ui.edit.text.as_ref()?.page;
        let (doc, shape) = taken.drawn.as_ref()?;
        if shown_text_view(doc, page, *shape)?.chars != storable(&taken.text) {
            return None;
        }
        let range = (stored_place(&taken.text, taken.from), stored_place(&taken.text, taken.to));
        self.shape_offers(doc, page, *shape, Some(range))
    }

    /// The engine's offers for shape `id` of `doc`: for the characters `range`, counted as the drawing stores them, or for the whole label, fields with it, when `range` is `None`.
    fn shape_offers(&self, doc: &Document, page: u32, id: u32, range: Option<(usize, usize)>) -> Option<TextOffers> {
        let fonts = self.ui.format.shared.as_ref().and_then(SharedFonts::try_get);
        let offers = match (range, fonts) {
            (Some((start, end)), Some(fonts)) => copy_offers_in(doc, page, id, None, start, end, &fonts),
            (Some((start, end)), None) => copy_offers(doc, page, id, None, start, end),
            (None, Some(fonts)) => copy_whole_offers_in(doc, page, id, None, &fonts),
            (None, None) => copy_whole_offers(doc, page, id, None),
        };
        offers.map_err(|problem| log::warn!("the rich text of a label was not copied: {}", problem.message)).ok()
    }
}

/// Takes the event the box was handed ([`Asked::hand_over`]) out of the frame, once the box has read it: it is the box's alone.
pub(in crate::edit) fn take_back(ctx: &Context, handed: Option<Event>) {
    let Some(handed) = handed else { return };
    ctx.input_mut(|i| {
        if let Some(at) = i.events.iter().rposition(|event| *event == handed) {
            i.events.remove(at);
        }
    });
}

/// Where character `at` of the box's `text` is among the characters the drawing stores, which a character the drawing drops is not among.
fn stored_place(text: &str, at: usize) -> usize {
    text.chars().take(at).filter(|c| is_storable(*c)).count()
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/ui-egui/src/edit/typing/text_copy/kani_proofs.rs"]
mod kani_proofs;
