//! What the text of the open box is made of: the letters of the shape that stayed, and the letters typed between them.
//!
//! The box holds plain text, and two plain texts show one stretch that differs, from the first change to the last. So each change is followed as it is made ([`Typed`]), and
//! every place that changed is a range of its own (`docs/commands/text.md`, "How an edit is sent"): the runs and the fields between two places stay as they are. What is sent,
//! the picture while typing, the paragraphs and a copy all take the same [`Changes`].
//!
//! Each letter is known whatever stands round it (`typed/letter.rs`), so that a correction made while typing is known by the letters it made (`typed/corrections.rs`).

mod box_formats;
mod changes;
mod correction;
mod corrections;
mod keys;
mod letter;
mod piece;
mod state;
mod step;

pub(in crate::edit) use changes::Changes;
pub(super) use step::Step;

use std::collections::VecDeque;
use std::hash::{DefaultHasher, Hash as _, Hasher as _};
use std::sync::Arc;

use diacraft_engine::draw::shown_text_view;
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use correction::Correction;
use letter::Letter;
use piece::Piece;

/// The most states kept for Undo and Redo in the box: the box itself keeps 100 texts, and shows one more.
const MOST_SEEN: usize = 101;

/// What the text of the open box is made of, change by change.
#[derive(Clone)]
pub(in crate::edit) struct Typed {
    /// The letters the shape showed as the box opened; none for a new box.
    original: Arc<str>,
    /// The text of the box, which the pieces make up from the first to the last.
    now: String,
    pieces: Vec<Piece>,
    /// The last change, until the cursor is known that says where among letters like them the letters of it went.
    last: Option<Change>,
    /// The states the text was in, the newest last.
    seen: VecDeque<Seen>,
    /// Whether the text is not among `seen` yet.
    unseen: bool,
    /// Whether the box has been typed in since it opened: its own Undo back to the text it opened with takes that back.
    touched: bool,
    /// The formats of all the text of a box not yet made, as `text.box` takes them in `box_formats`; none for a shape's text (`box_formats.rs`).
    box_formats: Arc<[Value]>,
    /// How many letters have been typed since the box opened: the number of the next one.
    born: usize,
    /// The corrections made as the text was typed, the newest last (`corrections.rs`).
    corrections: VecDeque<Correction>,
    changes: Arc<Changes>,
}

/// One change of the text: what the text was made of before it, how the texts before and after it compare, and the number of the first letter typed.
#[derive(Clone)]
struct Change {
    before: Vec<Piece>,
    texts: Compared,
    born: usize,
}

/// A state the text was in: how to know its text again, and what it was made of.
#[derive(Clone)]
struct Seen {
    text: Fingerprint,
    pieces: Vec<Piece>,
}

/// How a text and the one after it compare: the letters of each, and how many they share from the start and from the end, each counted as if the other were not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Compared {
    was: usize,
    now: usize,
    prefix: usize,
    suffix: usize,
}

/// The letters `start..end` of a text gone, and `count` letters in their place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Stretch {
    start: usize,
    end: usize,
    count: usize,
}

/// The length of a text in bytes, and a hash of it.
type Fingerprint = (usize, u64);

impl Typed {
    /// The text of a box that opens on `original`, with nothing typed.
    pub(in crate::edit) fn of(original: &str) -> Typed {
        let original: Arc<str> = Arc::from(original);
        let pieces = kept_whole(&original);
        let changes = Arc::new(Changes::of(&original, &original, &pieces));
        let box_formats = Arc::from([]);
        Typed {
            now: original.to_string(),
            original,
            pieces,
            last: None,
            seen: VecDeque::new(),
            unseen: true,
            touched: false,
            box_formats,
            born: 0,
            corrections: VecDeque::new(),
            changes,
        }
    }

    /// What turns the letters of the shape into the text of the box.
    pub(in crate::edit) fn changes(&self) -> &Arc<Changes> {
        &self.changes
    }

    /// Whether the text of the box is another than the shape's was as the box opened, or some of its letters were raised.
    pub(super) fn changed(&self) -> bool {
        *self.now != *self.original || !self.changes.formats().is_empty()
    }

    /// Brings this up to date with the text of the box, `now`, after a change that leaves the cursor before the letter `caret`: the letters behind the cursor are the ones that stayed.
    /// Where that does not fit, or no cursor is known, it is [`changed_range`] of the two texts.
    pub(super) fn follow(&mut self, now: &str, caret: Option<usize>) {
        self.step(now, false);
        self.settle(caret);
    }

    /// Takes the text `now` that a change has made while its cursor is not known: [`Typed::settle`] tells it. With `undoing` the box's own Undo or Redo may have brought an older
    /// text back, and what that was made of comes back with it.
    pub(super) fn step(&mut self, now: &str, undoing: bool) {
        if now == self.now {
            return;
        }
        let older = if undoing { self.older(now) } else { None };
        if let Some(pieces) = older {
            (self.pieces, self.last) = (pieces, None);
        } else {
            let (texts, born) = (compared(&self.now, now), self.born);
            let stretch = stretch_of(texts, None);
            let pieces = replaced(&self.pieces, stretch, Letter::New(born));
            let before = std::mem::replace(&mut self.pieces, pieces);
            self.last = Some(Change { before, texts, born });
            self.born = born.saturating_add(stretch.count);
        }
        now.clone_into(&mut self.now);
        self.unseen = true;
        self.touched = !(undoing && *self.now == *self.original);
        self.refresh();
    }

    /// Whether the box has been typed in since it opened, so that Ctrl+Z is the box's own.
    pub(in crate::edit) fn touched(&self) -> bool {
        self.touched
    }

    /// Puts the letters of the last change where the cursor says they went, once the box is drawn and its cursor is known, and keeps the state for the box's own Undo. → whether the
    /// text is made up otherwise than it was before.
    pub(super) fn settle(&mut self, caret: Option<usize>) -> bool {
        let mut otherwise = false;
        if let Some(Change { before, texts, born }) = self.last.take() {
            let there = stretch_of(texts, caret);
            if there != stretch_of(texts, None) {
                self.pieces = replaced(&before, there, Letter::New(born));
                self.refresh();
                otherwise = true;
            }
        }
        if std::mem::take(&mut self.unseen) {
            if self.seen.len() >= MOST_SEEN {
                self.seen.pop_front();
            }
            self.seen.push_back(Seen { text: fingerprint(&self.now), pieces: self.pieces.clone() });
        }
        otherwise
    }

    /// What the text `now` was made of when the box last held it, if that is kept: among the last states, or by a correction made of it. The text the box opened on is always known.
    fn older(&self, now: &str) -> Option<Vec<Piece>> {
        let text = fingerprint(now);
        let seen = self.seen.iter().rev().find(|seen| seen.text == text).map(|seen| seen.pieces.clone());
        seen.or_else(|| self.corrected(now)).or_else(|| (*now == *self.original).then(|| kept_whole(&self.original)))
    }

    fn refresh(&mut self) {
        self.changes = Arc::new(Changes::of(&self.original, &self.now, &self.pieces).with_box_formats(&self.box_formats));
    }
}

impl DiacraftApp {
    /// Sends the changes `typed` of the text of shape `id`, each place that changed as a range of its own, as one command and one step.
    pub(super) fn send_text(&mut self, page: u32, id: u32, typed: &Changes) {
        let Some(view) = self.session.document().and_then(|doc| shown_text_view(doc, page, id)) else { return };
        let Some(mut params) = typed.params(&view.chars) else { return };
        params.insert("id".to_owned(), json!(id));
        params.insert("page".to_owned(), json!(page));
        self.run_edit("shape.set_text", &params.into());
    }
}

/// What replaces what, to turn the characters `old` into `new`: the range `start..end` of `old` (counted in characters) and the characters
/// that go in its place. The longest common prefix is left alone, and then the longest common suffix of what is left, so the range is as
/// short as it can be (`docs/commands/text.md`, "Editing text in the window"). `None`: the two are the same.
fn changed_range(old: &str, new: &str) -> Option<(usize, usize, String)> {
    if old == new {
        return None;
    }
    let Stretch { start, end, count } = stretch_of(compared(old, new), None);
    Some((start, end, new.chars().skip(start).take(count).collect()))
}

fn compared(was: &str, now: &str) -> Compared {
    let prefix = was.chars().zip(now.chars()).take_while(|(a, b)| a == b).count();
    let suffix = was.chars().rev().zip(now.chars().rev()).take_while(|(a, b)| a == b).count();
    crate::work::count(|w| w.typed_letters_seen += prefix + suffix + 2);
    Compared { was: was.chars().count(), now: now.chars().count(), prefix, suffix }
}

/// The stretch in which the two texts differ, as short as it can be. Among letters like the ones put in or taken out it could stand at several places, which all give the same
/// text: it is the one that ends at the cursor `caret`, and without a cursor, or where that is none of them, the last.
fn stretch_of(texts: Compared, caret: Option<usize>) -> Stretch {
    let Compared { was, now, .. } = texts;
    let least = was.min(now);
    let (prefix, suffix) = (texts.prefix.min(least), texts.suffix.min(least));
    let behind = suffix.min(least.saturating_sub(prefix));
    let last = Stretch { start: prefix, end: was.saturating_sub(behind), count: now.saturating_sub(behind).saturating_sub(prefix) };
    let Some((caret, behind)) = caret.and_then(|caret| Some((caret, now.checked_sub(caret)?))).filter(|(_, behind)| *behind <= suffix) else {
        return last;
    };
    let end = was.saturating_sub(behind);
    let start = prefix.min(end).min(caret);
    let there = Stretch { start, end, count: caret.saturating_sub(start) };
    if there.end.saturating_sub(there.start) == last.end.saturating_sub(last.start) { there } else { last }
}

/// The pieces of a text once `stretch` is done to it, with `first` for the first of the letters put in. Letters that go in place of others have the format the first of those was typed with or
/// was given, and letters put in at a point that of the letter before them.
fn replaced(pieces: &[Piece], stretch: Stretch, first: Letter) -> Vec<Piece> {
    let Stretch { start, end, count } = stretch;
    let mut out: Vec<Piece> = Vec::with_capacity(pieces.len().saturating_add(2));
    let beside = if start < end { Some(start) } else { start.checked_sub(1) };
    let mut format = None;
    let mut at = 0_usize;
    for piece in pieces {
        let next = at.saturating_add(piece.count);
        add(&mut out, piece.part(0, start.saturating_sub(at)));
        if beside.is_some_and(|beside| (at..next).contains(&beside)) {
            format.clone_from(&piece.format);
        }
        at = next;
    }
    add(&mut out, Piece { first, count, format });
    at = 0;
    for piece in pieces {
        add(&mut out, piece.part(end.saturating_sub(at), usize::MAX));
        at = at.saturating_add(piece.count);
    }
    out
}

/// `pieces` with `change` made to the letters `from..to` of their text.
fn with_letters(pieces: &[Piece], from: usize, to: usize, change: impl Fn(Piece) -> Piece) -> Vec<Piece> {
    let mut out: Vec<Piece> = Vec::with_capacity(pieces.len().saturating_add(2));
    let mut at = 0_usize;
    for piece in pieces {
        let start = from.saturating_sub(at).min(piece.count);
        let end = to.saturating_sub(at).min(piece.count);
        add(&mut out, piece.part(0, start));
        add(&mut out, change(piece.part(start, end.saturating_sub(start))));
        add(&mut out, piece.part(end.max(start), usize::MAX));
        at = at.saturating_add(piece.count);
    }
    out
}

/// Puts `piece` at the end of `pieces`, joined to the last where it goes on from it.
fn add(pieces: &mut Vec<Piece>, piece: Piece) {
    if piece.count > 0 && !pieces.last_mut().is_some_and(|last| last.goes_on(&piece)) {
        pieces.push(piece);
    }
}

/// The pieces of `original` with nothing typed.
fn kept_whole(original: &str) -> Vec<Piece> {
    let mut pieces = Vec::new();
    add(&mut pieces, Piece { first: Letter::Kept(0), count: original.chars().count(), format: None });
    pieces
}

fn fingerprint(text: &str) -> Fingerprint {
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    (text.len(), hasher.finish())
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/edit/typing/text/typed/tests.rs"]
mod tests;
