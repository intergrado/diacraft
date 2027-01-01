//! A paste into the open box keeps the formats of its words: egui puts the plain words in; the window then reads the system clipboard, and where
//! that holds the same words with formats, they take the plain ones' place with their formats, as part of the edit and no step of their own.

use diacraft_engine::external::Content;
use diacraft_engine::formatting::TextFormat;
use egui::text::{CCursor, CCursorRange};
use egui::{Context, Event, Id};

use super::super::{storable, text_field_id};
use crate::app::DiacraftApp;
use crate::host::system_clipboard::ShapesOffer;

impl DiacraftApp {
    /// Where a paste of this frame's input goes in the box, before the box takes it: at the first character selected. `None` with no paste.
    pub(super) fn paste_place(&self, ctx: &Context) -> Option<usize> {
        if !ctx.input(|i| i.events.iter().any(|event| matches!(event, Event::Paste(_)))) {
            return None;
        }
        let editing = self.ui.edit.text.as_ref().filter(|editing| !editing.review)?;
        editing.selection.map(|(from, _)| from)
    }

    /// Asks for the formats of what the box has just taken at `from`: the characters from there to the caret. A paste asked plain (Shift+Command+V on a Mac)
    /// asks for the words alone.
    pub(super) fn ask_paste_formats(&mut self, ctx: &Context, from: usize) {
        let plain = self.take_plain_paste();
        let Some(editing) = self.ui.edit.text.as_ref() else { return };
        let Some((caret, _)) = editing.selection else { return };
        let inserted: String = editing.text.chars().skip(from).take(caret.saturating_sub(from)).collect();
        if inserted.is_empty() {
            return;
        }
        let (page, id) = (editing.page, editing.id);
        self.read_box_paste(ctx, page, id, from, inserted, plain);
    }

    /// Gives the pasted words their formats once the read has answered, where the box still holds them as the paste left them.
    pub(super) fn apply_paste_formats(&mut self, ctx: &Context) {
        let Some((paste, offer)) = self.take_box_paste() else { return };
        let ShapesOffer::External(content) = offer else { return };
        let Content::Text(words) = &content.content else { return };
        let Some(editing) = self.ui.edit.text.as_mut().filter(|editing| editing.page == paste.page && editing.id == paste.id) else { return };
        let count = paste.inserted.chars().count();
        if !editing.text.chars().skip(paste.from).take(count).eq(paste.inserted.chars()) {
            return;
        }
        // Words that are not those the box took are another copy's, which came between.
        if !words.split_whitespace().eq(paste.inserted.split_whitespace()) {
            return;
        }
        let mut put = storable(words);
        // Rich text ends its last paragraph with a line end that the plain words may lack.
        if put.ends_with('\n') && !paste.inserted.ends_with('\n') {
            put.pop();
        }
        let length = put.chars().count();
        if put != paste.inserted {
            let before: String = editing.text.chars().take(paste.from).collect();
            let after: String = editing.text.chars().skip(paste.from.saturating_add(count)).collect();
            editing.text = format!("{before}{put}{after}");
            let caret = paste.from.saturating_add(length);
            editing.typed.follow(&editing.text, Some(caret));
            set_caret(ctx, text_field_id(editing.id), caret);
            editing.selection = Some((caret, caret));
        }
        // Words without a line end bring the formats of their letters alone, and the first piece of the others joins the paragraph at the caret, unless that
        // paragraph begins there.
        let begins = editing.text.chars().take(paste.from).last().is_none_or(|c| c == '\n');
        let of_paragraphs = put.chars().position(|c| c == '\n').map(|end| if begins { 0 } else { end.saturating_add(1) });
        for span in &content.formats {
            let start = if names_a_paragraph(&span.format) {
                let Some(least) = of_paragraphs else { continue };
                span.start.max(least)
            } else {
                span.start
            };
            let end = span.end.min(length);
            if start < end {
                editing.typed.format_letters(paste.from.saturating_add(start), paste.from.saturating_add(end), &span.format);
            }
        }
        ctx.request_repaint();
    }
}

/// Whether `format` says how a paragraph sits, not how letters look.
fn names_a_paragraph(format: &TextFormat) -> bool {
    format.align.is_some()
        || format.direction.is_some()
        || format.ind_left.is_some()
        || format.ind_right.is_some()
        || format.ind_first.is_some()
        || format.space_before.is_some()
        || format.space_after.is_some()
        || format.line.is_some()
        || format.bullet.is_some()
        || format.tabs.is_some()
}

/// Puts the box's caret at the character `at`.
fn set_caret(ctx: &Context, field: Id, at: usize) {
    let mut state = egui::text_edit::TextEditState::load(ctx, field).unwrap_or_default();
    state.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(at))));
    state.store(ctx, field);
}
