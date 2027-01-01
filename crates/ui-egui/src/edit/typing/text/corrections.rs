//! AutoCorrect in the open text box (`docs/commands/text.md`): what a person types is put right by the engine's rules as it is typed, the box's own Undo takes the
//! correction back alone, and the steps the edit is sent as when the box closes.

use std::borrow::Cow;

use diacraft_engine::TypedText;
use diacraft_engine::draw::{MAX_TEXT_CHARS, apply_text_edits, shown_text_view};
use egui::text::{CCursor, CCursorRange};
use egui::text_edit::TextEditState;
use egui::{Context, Event, Id, ImeEvent, Key};
use serde_json::Value;

use super::TextEditing;
use super::box_format::new_box_params;
use super::spelling::undoes;
use super::typed::Typed;
use super::typed::outlet::send_words;
use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Puts right what was typed at the caret in this frame, once the box `field` has taken it: after each character or word that came, as if the ones behind it were not there yet. Nothing is
    /// put right while an input method composes, and a text that is not to be checked is left as it is.
    pub(super) fn correct_typed(&mut self, ctx: &Context, field: Id) {
        let typed = typed_in_the_frame(ctx);
        let Some(boxed) = TextEditState::load(ctx, field).filter(|boxed| !typed.is_empty() && boxed.preedit().is_none()) else { return };
        let Some(mut caret) = boxed.cursor.char_range().filter(CCursorRange::is_empty).map(|range| range.primary.index.0) else { return };
        let Some(editing) = self.ui.edit.text.as_ref() else { return };
        if !stands_before(&editing.text, caret, &typed) || leaves_unchecked(editing) {
            return;
        }
        let mut behind = typed.iter().fold(0_usize, |sum, text| sum.saturating_add(text.chars().count()));
        for text in &typed {
            behind = behind.saturating_sub(text.chars().count());
            if let Some(now) = self.correct_at(ctx, field, caret, behind) {
                caret = now;
            }
        }
    }

    /// Asks the engine for the correction of the character before the last `behind` before the caret, and puts it in the box's text, as one step of the box's own undo above what was typed.
    /// → where the caret is then, when something was corrected.
    fn correct_at(&mut self, ctx: &Context, field: Id, caret: usize, behind: usize) -> Option<usize> {
        let editing = self.ui.edit.text.as_ref()?;
        let at = caret.checked_sub(behind)?;
        let text = without(&editing.text, at, behind);
        let id = editing.new.is_none().then_some(editing.id);
        let changes = match id.and_then(|id| self.session.document().and_then(|doc| shown_text_view(doc, editing.page, id))) {
            Some(view) => editing.typed.changes().on(&view.chars).0.into_owned(),
            None => Vec::new(),
        };
        let mut fix = self.session.autocorrect(&TypedText { page: editing.page, id, text: &text, caret: at, changes: &changes })?;
        let mut typed = editing.typed.clone();
        if !typed.correct(&fix, at) {
            return None;
        }
        if fix.superscript.is_some() && !self.takes(editing, &typed) {
            // Letters that may not be formatted stay as they are, and the text is still put right.
            fix.superscript = None;
            typed = editing.typed.clone();
            if !typed.correct(&fix, at) {
                return None;
            }
        }
        if typed.text().chars().count() > MAX_TEXT_CHARS {
            return None;
        }
        let now = caret.saturating_sub(fix.to.saturating_sub(fix.from)).saturating_add(fix.text.chars().count());
        self.put_in_the_box(ctx, field, typed, (caret, now));
        Some(now)
    }

    /// Makes `typed` the text of the box, with the caret moved from `was` to `now`. The box's own Undo goes back to the text as it was typed, and then on as ever.
    fn put_in_the_box(&mut self, ctx: &Context, field: Id, typed: Typed, (was, now): (usize, usize)) {
        let Some(editing) = self.ui.edit.text.as_mut() else { return };
        let caret = |at: usize| CCursorRange::one(CCursor::new(at));
        let before = std::mem::replace(&mut editing.text, typed.text().to_owned());
        editing.typed = typed;
        let mut boxed = TextEditState::load(ctx, field).unwrap_or_default();
        let mut undoer = boxed.undoer();
        undoer.add_undo(&(caret(was), before));
        undoer.add_undo(&(caret(now), editing.text.clone()));
        boxed.set_undoer(undoer);
        boxed.cursor.set_char_range(Some(caret(now)));
        boxed.store(ctx, field);
        editing.selection = Some((now, now));
        editing.proof.follow(&editing.text, editing.selection, true);
        ctx.request_repaint();
    }

    /// Whether the shape edited takes the changes of `typed`: one whose format is locked takes no raised letters. A box not yet made takes them.
    fn takes(&self, editing: &TextEditing, typed: &Typed) -> bool {
        if editing.new.is_some() {
            return true;
        }
        let Some(doc) = self.session.document() else { return false };
        let Some(view) = shown_text_view(doc, editing.page, editing.id) else { return false };
        let (edits, formats) = typed.changes().on(&view.chars);
        apply_text_edits(&mut doc.clone(), editing.page, editing.id, &edits, formats).is_ok()
    }

    /// Sends what was typed in the box `editing`, which has closed: each correction in force as a step of its own above what was typed before it, and with none all of it as one step. What is
    /// left when a step is refused goes in one. → the shape that holds the text; `None` when no box was made.
    pub(super) fn send_typed_text(&mut self, editing: &TextEditing) -> Option<u32> {
        let (page, whole, steps) = (editing.page, editing.typed.changes(), editing.typed.steps());
        let mut left = steps.iter();
        let id = match editing.new {
            Some(new) => {
                let first = left.next().map_or(&**whole, |step| &step.changes);
                self.commit_new_text_box(page, new, first)?
            }
            None => editing.id,
        };
        let before = self.session.step_mark();
        send_words(self, (page, id), left, steps.is_empty() && editing.new.is_none(), whole);
        // Words typed into a shape that was there are what Repeat puts into another (`features/repeat.rs`).
        if editing.new.is_none() && self.session.step_mark() != before {
            self.repeat_words(page, id);
        } else if let Some(new) = editing.new
            && let Some(params) = new_box_params(page, new, whole)
        {
            self.repeat_text_box(params);
        }
        if editing.new.is_some() && !steps.is_empty() {
            self.keep_preview(page, &[id]);
        }
        Some(id)
    }
}

/// Takes back the correction the text has just had at Ctrl+Z, where it only raised letters, and makes it again at the key that redoes. The box's own undo knows texts, and the text is the
/// same with it and without, so the key does not reach the box then.
pub(super) fn undo_a_raise(ctx: &Context, field: Id, editing: &mut TextEditing) {
    if editing.review || !ctx.memory(|m| m.has_focus(field)) {
        return;
    }
    let Some((at, back)) = ctx.input(|i| first_undo(&i.events)) else { return };
    let done = if back { editing.typed.lower() } else { !box_redoes(ctx, field, &editing.text) && editing.typed.raise_again() };
    if done {
        ctx.input_mut(|i| {
            if at < i.events.len() {
                i.events.remove(at);
            }
        });
        ctx.request_repaint();
    }
}

/// Whether the box's own undo has a text to bring again.
fn box_redoes(ctx: &Context, field: Id, text: &str) -> bool {
    let Some(boxed) = TextEditState::load(ctx, field) else { return false };
    boxed.cursor.char_range().is_some_and(|range| boxed.undoer().has_redo(&(range, text.to_owned())))
}

/// The place among `events` of the key that undoes or redoes, and whether it undoes, when nothing before it changes the text or moves the caret.
fn first_undo(events: &[Event]) -> Option<(usize, bool)> {
    let at = events.iter().position(undoes)?;
    let acts = |event: &Event| matches!(event, Event::Text(_) | Event::Paste(_) | Event::Cut | Event::Ime(_) | Event::Key { pressed: true, .. });
    if events.iter().take(at).any(acts) {
        return None;
    }
    let Some(Event::Key { key, modifiers, .. }) = events.get(at) else { return None };
    Some((at, *key == Key::Z && !modifiers.shift))
}

/// What was typed at the caret in this frame, each character or word as it came, up to its end: only what came behind the last thing that moved the caret or changed the text in another way.
fn typed_in_the_frame(ctx: &Context) -> Vec<String> {
    ctx.input(|i| {
        let mut typed: Vec<String> = Vec::new();
        for event in &i.events {
            match event {
                // The box takes a line break from the Enter key alone.
                Event::Text(text) | Event::Ime(ImeEvent::Commit(text)) if !matches!(text.as_str(), "" | "\n" | "\r") => typed.push(text.clone()),
                Event::Key { key: Key::Enter, pressed: true, .. } => typed.push("\n".to_owned()),
                event if breaks_off(event) => typed.clear(),
                _ => {}
            }
        }
        typed
    })
}

/// Whether `event` moves the caret or changes the text otherwise than by typing: a paste, a cut, a key that moves, deletes or is a command, a press of the pointer.
fn breaks_off(event: &Event) -> bool {
    use Key::{ArrowDown, ArrowLeft, ArrowRight, ArrowUp, Backspace, Delete, End, Home, PageDown, PageUp, Tab};
    match event {
        Event::Paste(_) | Event::Cut | Event::PointerButton { pressed: true, .. } => true,
        Event::Ime(ImeEvent::DeleteSurrounding { .. } | ImeEvent::DeleteSurroundingBytes { .. }) => true,
        Event::Key { key, pressed: true, modifiers, .. } => {
            modifiers.command
                || modifiers.ctrl
                || matches!(key, ArrowLeft | ArrowRight | ArrowUp | ArrowDown | Home | End | PageUp | PageDown | Backspace | Delete | Tab)
        }
        _ => false,
    }
}

/// Whether what was `typed` stands before the caret `caret` of `text`, one after the other.
fn stands_before(text: &str, caret: usize, typed: &[String]) -> bool {
    let count = typed.iter().fold(0_usize, |sum, text| sum.saturating_add(text.chars().count()));
    let Some(start) = caret.checked_sub(count) else { return false };
    text.chars().skip(start).take(count).eq(typed.iter().flat_map(|text| text.chars()))
}

/// `text` without the `count` letters from the letter `at` on.
fn without(text: &str, at: usize, count: usize) -> Cow<'_, str> {
    if count == 0 {
        return Cow::Borrowed(text);
    }
    Cow::Owned(text.chars().take(at).chain(text.chars().skip(at.saturating_add(count))).collect())
}

/// Whether the box is a new one that was told not to be checked, which no shape says yet.
fn leaves_unchecked(editing: &TextEditing) -> bool {
    editing.typed.changes().box_formats().iter().any(|format| format.get("no_proofing").and_then(Value::as_bool) == Some(true))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/edit/typing/text/corrections/tests.rs"]
mod tests;
