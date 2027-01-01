//! What turns the letters of a shape into the text of the box over it, as `shape.set_text` takes it.

use std::borrow::Cow;
use std::sync::Arc;

use diacraft_engine::draw::{MAX_TEXT_EDITS, RangeFormat, TextEdit};
use diacraft_engine::formatting::{Position, TextFormat};
use serde_json::{Map, Value, json};

use super::letter::Letter;
use super::piece::Piece;
use super::{changed_range, keys};
use crate::edit::typing::text::is_storable;

/// What turns the letters of a shape into the text of the box over it: the places that changed, and the formats of the letters typed with one or given one by a correction.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::edit) struct Changes {
    /// The letters the changes are made to.
    original: Arc<str>,
    /// The letters they give: the text of the box without the characters a file cannot hold (`storable`).
    text: String,
    /// The ranges count the letters of `original`, in order and apart.
    edits: Vec<TextEdit>,
    /// The ranges count the letters of `text`.
    formats: Vec<RangeFormat>,
    /// The formats of all the text of a box not yet made (`box_formats.rs`): what `text.box` takes in `box_formats`, before the ranges of `formats`.
    box_formats: Arc<[Value]>,
}

/// A place that changed, while its letters are gathered: the letter of the original it starts at, the letters gone from there, and the letters put there.
#[derive(Default)]
struct Place {
    start: usize,
    gone: String,
    put: String,
    /// Whether a letter put there was typed with a format.
    formatted: bool,
}

impl Changes {
    /// The changes that make the text `now` of the `pieces` it is made of. A letter put where the same letter stood is that letter, unless it was typed with a format. More than
    /// [`MAX_TEXT_EDITS`] places or formats are one place, from the first change to the last, with no format.
    pub(super) fn of(original: &Arc<str>, now: &str, pieces: &[Piece]) -> Changes {
        let (mut olds, mut news) = (original.chars(), now.chars());
        let text = String::with_capacity(now.len());
        let mut out = Changes { original: Arc::clone(original), text, edits: Vec::new(), formats: Vec::new(), box_formats: Arc::from([]) };
        let mut place = Place::default();
        // The letters passed of the original, and of the text as it is stored.
        let (mut at, mut stored) = (0_usize, 0_usize);
        for Piece { first, count, format } in pieces {
            let start = stored;
            match first {
                Letter::Kept(from) => {
                    let gone = from.saturating_sub(at);
                    place.gone.extend(olds.by_ref().take(gone));
                    at = at.saturating_add(gone);
                    for (old, letter) in olds.by_ref().take(*count).zip(news.by_ref()) {
                        at = at.saturating_add(1);
                        if old == letter && is_storable(letter) {
                            out.text.push(letter);
                            stored = stored.saturating_add(1);
                            close(&mut out.edits, &mut place, at);
                        } else {
                            place.gone.push(old);
                            stored = stored.saturating_add(put(&mut out.text, &mut place, letter));
                        }
                    }
                }
                Letter::New(_) => {
                    for letter in news.by_ref().take(*count) {
                        stored = stored.saturating_add(put(&mut out.text, &mut place, letter));
                    }
                    place.formatted |= format.is_some() && start < stored;
                }
            }
            if let Some(format) = format.as_ref().filter(|_| start < stored) {
                out.note_format(start, stored, format);
            }
        }
        place.gone.extend(olds);
        out.edits.extend(edit_of(place));
        crate::work::count(|w| w.typed_letters_seen += original.chars().count() + now.chars().count());
        out.within_the_most()
    }

    /// The letters the changes give.
    pub(in crate::edit) fn text(&self) -> &str {
        &self.text
    }

    /// [`Changes::text`] for a box that is made with it, as `text.box` takes it. The last line feed of a text is the mark at its end and starts no line, so one that a person ends their text with
    /// has another behind it.
    pub(in crate::edit) fn whole_text(&self) -> Cow<'_, str> {
        if self.text.ends_with('\n') { Cow::Owned(format!("{}\n", self.text)) } else { Cow::Borrowed(self.text.as_str()) }
    }

    /// The changes to make to a shape that shows the letters `shown`. Where they are no longer the ones the box opened on (a program has changed them), it is the one range between
    /// the two texts, with no format.
    pub(in crate::edit) fn on(&self, shown: &str) -> (Cow<'_, [TextEdit]>, &[RangeFormat]) {
        if self.are_of(shown) {
            return (Cow::Borrowed(self.edits.as_slice()), &self.formats);
        }
        let one = changed_range(shown, &self.text).map(|(start, end, text)| TextEdit { start, end, text });
        (Cow::Owned(one.into_iter().collect()), &[])
    }

    /// The formats of the letters, for a box that is made with them.
    pub(in crate::edit) fn formats(&self) -> &[RangeFormat] {
        &self.formats
    }

    /// The formats of all the text, for a box that is made with them.
    pub(in crate::edit) fn box_formats(&self) -> &[Value] {
        &self.box_formats
    }

    /// These changes with the formats of all the text `box_formats`.
    pub(super) fn with_box_formats(mut self, box_formats: &Arc<[Value]>) -> Changes {
        self.box_formats = Arc::clone(box_formats);
        self
    }

    /// The parameters `shape.set_text` takes for a shape that shows the letters `shown`, but for the shape itself. `None` when there is nothing to change.
    pub(super) fn params(&self, shown: &str) -> Option<Map<String, Value>> {
        let (edits, formats) = self.on(shown);
        let mut params = Map::new();
        match (&*edits, formats) {
            ([], []) => return None,
            ([one], []) => {
                params.insert("text".to_owned(), json!(one.text));
                params.insert("start".to_owned(), json!(one.start));
                params.insert("end".to_owned(), json!(one.end));
            }
            (edits, formats) => {
                params.insert("edits".to_owned(), entries(edits));
                for (name, ranges) in [("formats", keys::entries(formats)), ("paragraph_formats", keys::paragraph_entries(formats))] {
                    if let Some(ranges) = ranges {
                        params.insert(name.to_owned(), ranges);
                    }
                }
            }
        }
        Some(params)
    }

    /// The `formats` parameter of `text.box`; `None` where no letter was typed with a format.
    pub(in crate::edit) fn formats_param(&self) -> Option<Value> {
        keys::entries(&self.formats)
    }

    /// The `paragraph_formats` parameter of `text.box`; `None` where no letter brought a paragraph format with it.
    pub(in crate::edit) fn paragraph_formats_param(&self) -> Option<Value> {
        keys::paragraph_entries(&self.formats)
    }

    /// The parameters `text.autocorrect` takes, but for the shape itself: the places that changed, and the letters that are raised.
    pub(super) fn correction_params(&self) -> Map<String, Value> {
        let raised = self.formats.iter().filter(|range| range.format.position == Some(Position::Superscript));
        let mut params = Map::new();
        params.insert("changes".to_owned(), entries(&self.edits));
        params.insert("superscript".to_owned(), raised.map(|range| json!([range.start, range.end])).collect());
        params
    }

    /// Whether they are the changes of a shape that shows the letters `shown`.
    pub(super) fn are_of(&self, shown: &str) -> bool {
        *shown == *self.original
    }

    /// Whether they change nothing, neither a letter nor a format.
    pub(super) fn is_empty(&self) -> bool {
        self.edits.is_empty() && self.formats.is_empty()
    }

    /// Notes that the letters `start..end` of the text have the format `format`, in one range with the letters before them that have it too.
    fn note_format(&mut self, start: usize, end: usize, format: &TextFormat) {
        match self.formats.last_mut() {
            Some(last) if last.end == start && last.format == *format => last.end = end,
            _ => self.formats.push(RangeFormat { start, end, format: format.clone() }),
        }
    }

    /// The changes with no more places and formats than the command takes, and with none where the text is the original's.
    fn within_the_most(mut self) -> Changes {
        if self.edits.len() > MAX_TEXT_EDITS || self.formats.len() > MAX_TEXT_EDITS {
            if let (Some(first), Some(last)) = (self.edits.first(), self.edits.last()) {
                let (start, end) = (first.start, last.end);
                let behind = self.original.chars().count().saturating_sub(end);
                let count = self.text.chars().count().saturating_sub(behind).saturating_sub(start);
                let text = self.text.chars().skip(start).take(count).collect();
                self.edits = vec![TextEdit { start, end, text }];
            }
            self.formats.clear();
        }
        if self.formats.is_empty() && *self.text == *self.original {
            self.edits.clear();
        }
        self
    }
}

/// The places `edits` as a command takes them: an entry for each, its range and the letters put there.
fn entries(edits: &[TextEdit]) -> Value {
    edits.iter().map(|edit| json!({"start": edit.start, "end": edit.end, "text": edit.text})).collect()
}

/// Puts `letter` into the place and the text, if a file can hold it. → how many letters that is.
fn put(text: &mut String, place: &mut Place, letter: char) -> usize {
    if !is_storable(letter) {
        return 0;
    }
    place.put.push(letter);
    text.push(letter);
    1
}

/// Ends the place, before a letter that stayed, and starts the next behind it, at the letter `at` of the original.
fn close(edits: &mut Vec<TextEdit>, place: &mut Place, at: usize) {
    if !(place.gone.is_empty() && place.put.is_empty()) {
        edits.extend(edit_of(std::mem::take(place)));
    }
    place.start = at;
}

/// The edit of a place, and `None` where nothing changed there.
fn edit_of(place: Place) -> Option<TextEdit> {
    let Place { start, gone, put, formatted } = place;
    let (from, to, text) = if formatted { (0, gone.chars().count(), put) } else { changed_range(&gone, &put)? };
    Some(TextEdit { start: start.saturating_add(from), end: start.saturating_add(to), text })
}
