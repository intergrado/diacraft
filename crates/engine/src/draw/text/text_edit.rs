//! The text of a shape: a range of its characters replaced, and nothing else of it touched (`docs/commands/text.md` "The text of a
//! shape").
//!
//! The text is kept in parts (`TextPart`): the characters, the `cp`, `pp` and `tp` markers that start a run, a paragraph and a tab list, and the
//! `fld` fields. The editable text is the characters the shape shows, its own or its master's ([`shown_parts`]), counted in Unicode scalar
//! values. [`set_text_range`] replaces a range: every marker and field stays in its place, the new characters join the run of the first character
//! replaced (at a point, of the one before), a part left with no characters goes, and a shape that shows its master's text takes it as its own with
//! the change made ([`kept_text`]).

use std::borrow::Cow;
use std::sync::Arc;

use diacraft_doc::{Document, Ext, OdfText, Owner, Resolver, ShapeRef, ShapeType, SheetRef, Text, TextPart, breaks_kept_after};

use crate::draw::hidden_letters::keep_typed_seen;
use crate::draw::read::Reader;
use crate::draw::settle::{route_recalculated, settle_text, settle_texts};
use crate::draw::text::letter_language::{Written, give_letter_language};
use crate::draw::text_end::{TextEnd, lengths};
use crate::draw::worked::Worked;
use crate::draw::{MAX_TEXT_CHARS, Problem, require_shape, shape_mut};

/// What a shape's text is for an editor: its characters, and where its fields sit among them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextView {
    /// The editable text: the characters of the shape, fields and markers left out.
    pub chars: String,
    /// The fields, in order.
    pub fields: Vec<TextField>,
}

/// A field of a shape's text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextField {
    /// How many characters of [`TextView::chars`] come before the field.
    pub at: usize,
    /// The `IX` of its `Field` row.
    pub ix: u32,
    /// What it displays.
    pub text: String,
}

/// The text shape `id` on a page **holds itself** ([`TextView`]): its own characters and fields, empty for a shape with no `Text` (one that shows its master's holds none: see [`shown_text_view`]).
/// `None` for a page or shape that is not there.
pub fn text_view(doc: &Document, page: u32, id: u32) -> Option<TextView> {
    let at = doc.find_shape(Owner::Page(page), id)?;
    let shape = doc.shape(&at)?;
    Some(view_of(shape.text.as_ref().map_or(&[], |text| text.parts.as_slice())))
}

/// The text of shape `id` on a page **as an editor shows it** ([`TextView`]): the text the shape shows, its own and when it holds none its master's (`shown_parts`). The text box of the
/// window opens on these characters, and a range of `shape.set_text`, `text.insert` and `text.format` counts them. `None` for a page or shape that is not there.
pub fn shown_text_view(doc: &Document, page: u32, id: u32) -> Option<TextView> {
    shown_text_view_at(doc, &doc.find_shape(Owner::Page(page), id)?)
}

/// [`shown_text_view`] of the shape at `at`, which tells two shapes of one `ID` apart.
pub(crate) fn shown_text_view_at(doc: &Document, at: &ShapeRef) -> Option<TextView> {
    doc.shape(at)?;
    Some(view_of(&shown_parts(doc, at)))
}

/// The words another program hid ([`TextPart::Hidden`]) in the text that shape `id` on page `page` shows, each with the number of shown characters before it (as a range counts them), of those
/// whose place is from `start` to `end`, both ends in. None for a page or shape that is not there.
pub(crate) fn hidden_words(doc: &Document, page: u32, id: u32, start: usize, end: usize) -> Vec<(usize, Arc<str>)> {
    let Some(at) = doc.find_shape(Owner::Page(page), id) else { return Vec::new() };
    let mut found = Vec::new();
    let mut before = 0_usize;
    for part in shown_parts(doc, &at).iter() {
        match part {
            TextPart::Chars(chars) => before = before.saturating_add(chars.chars().count()),
            TextPart::Hidden(words) if (start..=end).contains(&before) => found.push((before, Arc::clone(words))),
            _ => {}
        }
    }
    found
}

/// Why the text of shape `id` on page `page` cannot be opened for editing, if it cannot (`window.editText`, the shape menu's Edit Text): the page has no such shape,
/// it is a guide (a guide holds no text), or its `LockTextEdit` is on, as the shape inherits it from its master or its style (TRUE means the text cannot be edited).
/// `None` when it can. Every other shape holds text, a one-dimensional one too (
/// excludes none).
pub fn text_edit_refusal(doc: &Document, page: u32, id: u32) -> Option<String> {
    match doc.find_shape(Owner::Page(page), id) {
        Some(at) => text_edit_refusal_at(doc, &at),
        None => Some(format!(crate::said!("shape {id} is not on the page"), id = id)),
    }
}

/// [`text_edit_refusal`] of the shape at `at`, which tells two shapes of one `ID` apart.
pub(crate) fn text_edit_refusal_at(doc: &Document, at: &ShapeRef) -> Option<String> {
    let Some(shape) = doc.shape(at) else { return Some(crate::said!("the shape is not on the page").to_owned()) };
    let id = shape.id;
    if shape.kind == ShapeType::Guide {
        return Some(format!(crate::said!("shape {id} is a guide, which holds no text"), id = id));
    }
    if let Some(refused) = crate::draw::tables::words_refusal(shape) {
        return Some(refused.words());
    }
    text_lock_refusal_at(doc, at)
}

/// Why the characters of the text of shape `id` on page `page` may not be changed, if its text is locked, for a command that writes them (`shape.set_text`, `text.insert`,
/// `text.insert_field`): the lock's part of [`text_edit_refusal`], in its words. `None` also for a page or shape that is not there, which the write itself refuses. **The writers of this module do not ask**: templates, imports
/// and the builders of stencils write their texts whatever the lock says.
pub(crate) fn text_lock_refusal(doc: &Document, page: u32, id: u32) -> Option<String> {
    text_lock_refusal_at(doc, &doc.find_shape(Owner::Page(page), id)?)
}

/// Why a command may not put words or a field in the text of shape `id` on page `page` (`text.insert`, `text.insert_field`): the lock of the shape that holds its words,
/// which for a design container is its title member. What the window asks before it offers Symbol and Field.
pub fn text_write_refusal(doc: &Document, page: u32, id: u32) -> Option<String> {
    text_lock_refusal(doc, page, crate::draw::container::title_member(doc, page, id).unwrap_or(id))
}

fn text_lock_refusal_at(doc: &Document, at: &ShapeRef) -> Option<String> {
    let id = doc.shape(at)?.id;
    let reader = Reader::new(doc);
    let locked = |at: &ShapeRef| locks_text(reader.number(&SheetRef::Shape(at.clone()), "LockTextEdit"));
    // The lock of a table locks the words of its cells.
    let table = crate::draw::tables::table_above(doc, at);
    (locked(at) || table.is_some_and(|table| locked(&table))).then(|| locked_text_words(id))
}

/// Whether a `LockTextEdit` that reads `value` locks the text, as the shape inherits it from its master or its style.
pub(crate) fn locks_text(value: f64) -> bool {
    value.is_finite() && value != 0.0
}

/// The words that refuse a change of the text of shape `id`, which is locked.
pub(crate) fn locked_text_words(id: u32) -> String {
    format!(crate::said!("the text of shape {id} is locked (its LockTextEdit cell is on)"), id = id)
}

/// The characters of `parts` that a person edits, without the mark at the end of the text, and where the fields sit among them.
pub(super) fn view_of(parts: &[TextPart]) -> TextView {
    let mut view = TextView { chars: String::new(), fields: Vec::new() };
    let mut count = 0_usize;
    for part in parts {
        match part {
            TextPart::Chars(s) => {
                view.chars.push_str(s);
                count = count.saturating_add(s.chars().count());
            }
            TextPart::Fld { ix, text } => view.fields.push(TextField { at: count, ix: *ix, text: text.to_string() }),
            _ => {}
        }
    }
    let (words, all) = lengths(parts);
    if words < all {
        view.chars.pop();
    }
    view
}

/// The characters XML cannot hold are refused: the controls other than a line break and a tab (the C0 range, DEL and the C1 range), and U+FFFE
/// and U+FFFF, which no XML document may contain (a save would otherwise fail naming only the page). Too long a text is refused too.
pub(in crate::draw) fn check_text(text: &str) -> Result<(), Problem> {
    if text.chars().take(MAX_TEXT_CHARS + 1).count() > MAX_TEXT_CHARS {
        return Err(Problem::bad(format!("`text` must be at most {MAX_TEXT_CHARS} characters")));
    }
    if text.chars().any(unfit_char) {
        return Err(Problem::bad("`text` must not contain control characters other than line breaks and tabs, nor U+FFFE or U+FFFF"));
    }
    Ok(())
}

/// Whether a shape's text or tip, or a printed header's or footer's text, may not hold `c`: a control other than a line feed or a tab (the C0 range,
/// DEL and the C1 range), or U+FFFE or U+FFFF, which no XML document may contain.
pub(crate) fn unfit_char(c: char) -> bool {
    (c.is_control() && !matches!(c, '\n' | '\t')) || matches!(c, '\u{fffe}' | '\u{ffff}')
}

/// The `Text` of the master shape that the shape `at` inherits from, found through `res`: a caller that asks for many shapes gives them one reader, which maps each master once. `None` for a shape
/// that inherits from no master shape, and for one whose master shape has no `Text`. A shape that holds a `Text` of its own does not show this one: that is for the caller to say.
pub(crate) fn master_text<'a>(res: &Resolver<'a>, at: &ShapeRef) -> Option<&'a Text> {
    let Ok(Some(step)) = res.master_step(at) else { return None };
    res.shape(&step.shape).and_then(|m| m.text.as_deref())
}

/// Whether parts show something: a character, or a field, which shows its result.
pub(crate) fn shows_something(parts: &[TextPart]) -> bool {
    parts.iter().any(|part| match part {
        TextPart::Chars(s) => !s.is_empty(),
        TextPart::Fld { .. } => true,
        _ => false,
    })
}

/// The parts of the text the master of the shape `at` gives it, when the shape is an instance, or a member of one, whose master shape has text with something in it (a character, or a field,
/// which shows its result). `None` for any other shape, and for one whose master shape has no text or only markers. This is what the shape shows while it holds no `Text` of its own
/// (a shape with no `Text` shows its master's; a shape with a `Text` of its own that is empty shows no text, and the master's plays no part).
pub(super) fn master_parts<'a>(res: &Resolver<'a>, at: &ShapeRef) -> Option<&'a [TextPart]> {
    let master = master_text(res, at)?;
    shows_something(&master.parts).then_some(master.parts.as_slice())
}

/// Whether the shape `at` shows its master's text: see [`master_parts`]. (Whether it holds a `Text` of its own is for the caller to say.)
fn inherits_text(doc: &Document, at: &ShapeRef) -> bool {
    master_parts(&Resolver::new(doc), at).is_some()
}

/// **The parts of the text the shape `at` shows, which is the text its editors open on and its ranges count in**: its own `Text`, and when it holds none the text its master gives it
/// ([`master_parts`]): the characters, the markers that start a run, a paragraph and a tab list, and the fields, **each field of a master's text showing the shape's own `Field` row**
/// (`diacraft_calc::inherited_parts_with`, the renderer's reader too, and its field values are worked out as the picture does them). A shape that holds an empty `Text` of its own shows none, and a shape with no master
/// text to show has no parts. The text a shape does not hold itself is not changed by reading it: an edit that changes it writes the shape's own `Text`, made of these parts with the change in them
/// ([`set_text_range`]), so the runs of the master's text go on being its runs (the rows the markers name are found by inheritance, as they were), and its fields keep the text they showed.
pub(crate) fn shown_parts<'a>(doc: &'a Document, at: &ShapeRef) -> Cow<'a, [TextPart]> {
    shown_parts_with(&Worked::new(doc), at)
}

/// The parts of the text the shape `at` shows, its own and when it holds none its master's with the shape's own field values (what the editors open on), **for a reader of
/// many shapes**: it keeps one reader of the cells, which maps the pages, the masters and each master's shapes once, however many shapes are asked, and makes an evaluator only when a field's value
/// is to be worked out. No parts for a shape that shows no text, or that is not there. Borrowed unless a field of a master's text shows other characters on this shape.
pub fn shown_parts_with<'a>(worked: &Worked<'a>, at: &ShapeRef) -> Cow<'a, [TextPart]> {
    let res = worked.resolver();
    match res.shape(at).and_then(|shape| shape.text.as_ref()) {
        Some(own) => Cow::Borrowed(own.parts.as_slice()),
        None => match master_parts(res, at) {
            Some(parts) => diacraft_calc::inherited_parts_with(res, at, parts, &mut |sheet, addr| worked.worked_value(sheet, addr)),
            None => Cow::Borrowed(&[]),
        },
    }
}

/// The parts of the text the shape `at` shows, each field with the characters it holds: **for a reader that asks only what does not depend on what a field shows** (whether there are words,
/// where the characters and markers are, which rows the fields name), and so works no cell out. A reader of the words takes [`shown_parts_with`].
pub(crate) fn stored_parts<'a>(res: &Resolver<'a>, at: &ShapeRef) -> &'a [TextPart] {
    match res.shape(at).and_then(|shape| shape.text.as_ref()) {
        Some(own) => own.parts.as_slice(),
        None => master_parts(res, at).unwrap_or(&[]),
    }
}

/// The `Text` a shape holds when its text is `parts` (what its characters, markers and fields come to): the text of those parts, or, when there are none, **no `Text` at all, unless the shape has a
/// master's text to override**, and then a `Text` of its own with nothing in it. A shape with no `Text` shows its master's (a member of a group master holds its master's
/// placeholder until it is typed over), so taking the text of such a shape away by leaving it with none brought the placeholder back: a UML Interface whose attributes were set to the empty
/// text drew `+ attribute : Type` again. An empty `Text` of its own is what a file says for "no text here" (`<Text/>`), in each format, and the renderer, the measure and the writers read it so.
/// `ext` is the text's ODF data, which goes with it ([`set_text`]).
fn kept_text(doc: &Document, at: &ShapeRef, parts: Vec<TextPart>, ext: Ext<OdfText>) -> Option<Arc<Text>> {
    kept_over(breaks_kept_after(parts, || shown_parts(doc, at)), ext, || inherits_text(doc, at))
}

/// [`kept_text`] for a caller that says itself whether the shape has a master's text to override, which is asked only when there are no parts: an edit of many shapes finds it with one reader
/// of the document ([`master_text`]).
pub(crate) fn kept_over(parts: Vec<TextPart>, ext: Ext<OdfText>, over_master: impl FnOnce() -> bool) -> Option<Arc<Text>> {
    if parts.is_empty() && !over_master() {
        return None;
    }
    Some(Arc::new(Text { parts, ext }))
}

/// Replaces the text of a shape. Empty text takes the text away. Text is kept as given, line breaks included; other control characters are
/// refused (see `check_text`), and so is more than [`MAX_TEXT_CHARS`] characters.
///
/// **The whole text goes**: the one run of `text` is all that is left, and the markers and fields with it. The exception is a text the shape
/// already shows (its characters with the results of its fields in place): then nothing is touched, since replacing it would only lose the runs
/// and fields of text that did not change. An editor that knows what changed uses [`set_text_range`]. → whether the text changed.
///
/// **Empty text on a shape that shows its master's text** (a member of a group master, a shape of a master that has a label) leaves the shape a `Text` of its own with nothing in it, so that it
/// shows nothing and not the master's placeholder (`kept_text`); on a shape that has no master text to show, it leaves none.
pub fn set_text(doc: &mut Document, page: u32, id: u32, text: &str) -> Result<bool, Problem> {
    check_text(text)?;
    let at = require_shape(doc, page, id)?;
    set_text_at(doc, page, &at, text)
}

/// [`set_text`] of the shape at `at` of `page`: for a caller that knows the places of many shapes, which are then not looked for one by one.
pub(crate) fn set_text_at(doc: &mut Document, page: u32, at: &ShapeRef, text: &str) -> Result<bool, Problem> {
    let was = doc.clone();
    if !write_text_at(doc, page, at, text)? {
        return Ok(false);
    }
    settle_text(doc, page, at)?;
    // A text that makes a compartment taller resizes its shape by a formula, and the connectors glued to the shape follow it.
    route_recalculated(doc, &was, page)?;
    Ok(true)
}

/// [`set_text_at`] of each of `shapes` of `page`, worked out and routed once: for a paste of one text into many shapes. A shape that shows the text already is left, whether the text is its own or its
/// master's; but one that `takes_formats` and shows some of the words by a field takes them all as characters, since stretches of formats count characters. → whether any text changed.
pub(crate) fn set_texts_at(
    doc: &mut Document,
    page: u32,
    shapes: &[ShapeRef],
    text: &str,
    takes_formats: impl Fn(&ShapeRef) -> bool,
) -> Result<bool, Problem> {
    check_text(text)?;
    let was = doc.clone();
    // What every shape shows is read before any is written.
    let changed: Vec<ShapeRef> = {
        let worked = Worked::new(&was);
        let differs = |at: &&ShapeRef| {
            let shown = shown_parts_with(&worked, at);
            displayed(&shown) != text || (takes_formats(at) && shown.iter().any(|part| matches!(part, TextPart::Fld { .. })))
        };
        shapes.iter().filter(differs).cloned().collect()
    };
    for at in &changed {
        replace_whole(doc, page, at, text)?;
    }
    if changed.is_empty() {
        return Ok(false);
    }
    settle_texts(doc, page, &changed, None)?;
    route_recalculated(doc, &was, page)?;
    Ok(true)
}

/// [`set_text`] with nothing worked out: for a caller that writes to many new shapes and settles the page once. → the shape written, or `None` where the text was the same.
pub(crate) fn write_text(doc: &mut Document, page: u32, id: u32, text: &str) -> Result<Option<ShapeRef>, Problem> {
    check_text(text)?;
    let at = require_shape(doc, page, id)?;
    Ok(write_text_at(doc, page, &at, text)?.then_some(at))
}

/// [`write_text`] of the shape at `at` of `page`. → whether the text changed.
fn write_text_at(doc: &mut Document, page: u32, at: &ShapeRef, text: &str) -> Result<bool, Problem> {
    check_text(text)?;
    let hold_empty = text.is_empty() && inherits_text(doc, at);
    let unchanged = {
        let shape = doc.shape(at).ok_or_else(|| Problem::failed("the shape went away"))?;
        match shape.text.as_ref() {
            None => text.is_empty() && !hold_empty,
            // An empty text is held as it is when the shape has a master's text to override and holds an empty one already, and is no text for any other shape.
            Some(t) if text.is_empty() => hold_empty && t.parts.is_empty(),
            Some(t) => displayed(&t.parts) == text,
        }
    };
    if unchanged {
        return Ok(false);
    }
    replace_whole(doc, page, at, text)?;
    Ok(true)
}

/// Puts `text`, which `check_text` has passed, in place of the whole text of the shape at `at` of `page`, whatever it shows now.
fn replace_whole(doc: &mut Document, page: u32, at: &ShapeRef, text: &str) -> Result<(), Problem> {
    let parts = if text.is_empty() { Vec::new() } else { vec![TextPart::Chars(Arc::from(text))] };
    // The text's ODF data goes with it: the file's paragraphs as it held them, which the writer matches to the new ones by content.
    let ext = doc.shape(at).and_then(|shape| shape.text.as_ref()).map(|t| t.ext.clone()).unwrap_or_default();
    let kept = kept_text(doc, at, parts, ext);
    let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
    shape.text = kept;
    // Words on a filled bar are the bar's white.
    crate::draw::container::swimlane_style::words_on_bars(doc, page, at)?;
    give_letter_language(doc, page, at, Written::All)
}

/// What a text shows: the characters and the results of the fields, in order.
pub(crate) fn displayed(parts: &[TextPart]) -> String {
    let mut out = String::new();
    for part in parts {
        match part {
            TextPart::Chars(s) => out.push_str(s),
            TextPart::Fld { text, .. } => out.push_str(text),
            _ => {}
        }
    }
    out
}

/// Replaces the characters `start..end` of the editable text of shape `id` with `text` and nothing else (the module says how). `start..end` is
/// counted in characters, `end` is not in the range, and `start == end` inserts. A range the text does not have, text that is not text
/// ([`set_text`]) and a result of more than [`MAX_TEXT_CHARS`] characters are refused, and the document is as it was. → whether the text changed
/// (a point with nothing to put in it changes nothing).
pub fn set_text_range(doc: &mut Document, page: u32, id: u32, start: usize, end: usize, text: &str) -> Result<bool, Problem> {
    check_text(text)?;
    let at = require_shape(doc, page, id)?;
    set_text_range_at(doc, &at, start, end, text)
}

/// [`set_text_range`] of the shape at `at`, a shape of a page, which tells two shapes of one `ID` apart.
pub(crate) fn set_text_range_at(doc: &mut Document, at: &ShapeRef, start: usize, end: usize, text: &str) -> Result<bool, Problem> {
    check_text(text)?;
    let Owner::Page(page) = at.owner else { return Err(Problem::failed("the shape is not on a page")) };
    let parts = {
        doc.shape(at).ok_or_else(|| Problem::failed("the shape went away"))?;
        // The range counts the characters the shape shows: its own, or its master's when it holds none of its own. The shape then holds a `Text` of its own, made of the master's parts with the
        // change in them, so the markers, the fields and the runs of the master's text are the shape's own now, as they were shown.
        match replaced(&shown_parts(doc, at), start, end, text)? {
            // What is typed is seen, though the letters round it may draw nothing.
            Some(parts) => keep_typed_seen(&Resolver::new(doc), at, parts, start, text.chars().count()),
            // Nothing is asked: nothing changes.
            None => return Ok(false),
        }
    };
    let ext = own_data(doc, at);
    write_parts(doc, page, at, parts, ext, &[(start, start.saturating_add(text.chars().count()))])?;
    Ok(true)
}

/// The ODF data of the text that the shape at `at` holds itself. As `set_text`: it goes with the text, for the writer to match the file's paragraphs to the new ones by content.
pub(super) fn own_data(doc: &Document, at: &ShapeRef) -> Ext<OdfText> {
    doc.shape(at).and_then(|shape| shape.text.as_ref()).map(|text| text.ext.clone()).unwrap_or_default()
}

/// Gives the shape at `at` the text of `parts`, which a range or several ranges of its text were replaced in, with the data `ext`, and settles it once. `written` are the ranges of the characters put in, in
/// the text as it is now, which alone get a language from their letters.
pub(super) fn write_parts(
    doc: &mut Document,
    page: u32,
    at: &ShapeRef,
    parts: Vec<TextPart>,
    ext: Ext<OdfText>,
    written: &[(usize, usize)],
) -> Result<(), Problem> {
    let was = doc.clone();
    // A text with nothing left in it is an empty `Text` of its own when the shape has a master's text to override ([`kept_text`]).
    let kept = kept_text(doc, at, parts, ext);
    let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
    shape.text = kept;
    // Words on a filled bar are the bar's white.
    crate::draw::container::swimlane_style::words_on_bars(doc, page, at)?;
    give_letter_language(doc, page, at, Written::Edited(written))?;
    settle_text(doc, page, at)?;
    route_recalculated(doc, &was, page)
}

/// How many characters the parts of a text hold that can be edited.
pub(crate) fn length_of(parts: &[TextPart]) -> usize {
    parts.iter().map(chars_in).fold(0, usize::saturating_add)
}

/// The words for a range that a text of `total` characters does not have.
pub(crate) fn no_such_range(start: usize, end: usize, total: usize) -> Problem {
    Problem::bad(format!(
        "the range {start} to {end} is not within the text, which has {total} characters (fields are not counted); `start` must not be more than `end`"
    ))
}

/// The words for a text that would be longer than a shape holds.
pub(super) fn too_long() -> Problem {
    Problem::bad(format!("the text would be more than {MAX_TEXT_CHARS} characters"))
}

/// How many characters a part holds that can be edited.
fn chars_in(part: &TextPart) -> usize {
    match part {
        TextPart::Chars(s) => s.chars().count(),
        _ => 0,
    }
}

/// `s` cut after `k` characters.
pub(crate) fn cut(s: &str, k: usize) -> (&str, &str) {
    let at = s.char_indices().nth(k).map_or(s.len(), |(byte, _)| byte);
    s.split_at_checked(at).unwrap_or((s, ""))
}

/// The parts that `parts` become when the characters `start..end` are replaced by `text`; `None` when that changes nothing. (The window's text box reads the
/// paragraphs of the text it will send through it, `formatting::editor_paragraphs`.)
pub(crate) fn replaced(parts: &[TextPart], start: usize, end: usize, text: &str) -> Result<Option<Vec<TextPart>>, Problem> {
    let ends = TextEnd::of(parts);
    let (start, end, total) = (ends.place(start), ends.place(end), length_of(&ends.words));
    if start > end || end > total {
        return Err(no_such_range(start, end, total));
    }
    if total.saturating_sub(end - start).saturating_add(text.chars().count()) > MAX_TEXT_CHARS {
        return Err(too_long());
    }
    Ok(spliced(&ends.words, start, end, text).map(|words| ends.around(words)))
}

/// [`replaced`] of the words of a text, without the mark at its end, for a range they have (`start <= end`, `end` at most [`length_of`] the parts) and a length the caller answers for: a change of several ranges is checked whole, and a text may be
/// longer between two of its steps than it may be at the end.
pub(crate) fn spliced(parts: &[TextPart], start: usize, end: usize, text: &str) -> Option<Vec<TextPart>> {
    if start == end && text.is_empty() {
        return None;
    }
    if length_of(parts) == 0 {
        // No characters to join: the new ones follow the markers that start the text, ahead of a field or anything else.
        let mut out = parts.to_vec();
        let at = out.iter().position(|p| !matches!(p, TextPart::Cp(_) | TextPart::Pp(_) | TextPart::Tp(_))).unwrap_or(out.len());
        out.insert(at, TextPart::Chars(Arc::from(text)));
        return Some(out);
    }
    // The character whose run takes the new ones: the first replaced, else the one before the point, else (at the start) the first.
    let home = if start < end || start == 0 { start } else { start - 1 };
    let mut out: Vec<TextPart> = Vec::with_capacity(parts.len() + 1);
    let mut pos = 0_usize;
    for part in parts {
        let TextPart::Chars(s) = part else {
            out.push(part.clone());
            continue;
        };
        let n = s.chars().count();
        let (from, to) = (start.saturating_sub(pos).min(n), end.saturating_sub(pos).min(n));
        let is_home = (pos..pos.saturating_add(n)).contains(&home);
        if is_home || from < to {
            let (head, rest) = cut(s, from);
            let (_, tail) = cut(rest, to - from);
            let mut kept = String::with_capacity(head.len().saturating_add(tail.len()).saturating_add(if is_home { text.len() } else { 0 }));
            kept.push_str(head);
            if is_home {
                kept.push_str(text);
            }
            kept.push_str(tail);
            if !kept.is_empty() {
                out.push(TextPart::Chars(Arc::from(kept)));
            }
        } else {
            out.push(part.clone());
        }
        pos = pos.saturating_add(n);
    }
    Some(out)
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/draw/text/text_edit/kani_proofs.rs"]
mod kani_proofs;
