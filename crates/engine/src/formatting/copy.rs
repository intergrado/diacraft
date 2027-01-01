//! The rich text of selected label text (and "What DiaCraft would
//! write"): what a copy of a range of a shape's characters offers.
//!
//! The plain text, Rich Text Format made from the `Character` and `Paragraph` rows of the runs the range covers ([`rtf`]), and an HTML fragment of
//! the same runs ([`html`]) for a program that reads HTML. Nothing here touches a clipboard and nothing changes the drawing: the window
//! writes the offers. `docs/commands/clipboard.md`, "Text copy", states the rules: what is copied (the characters the shape shows,
//! its own or its master's, counted as `shape.set_text` counts them, and the value of a field the selection covers; control characters that
//! draw nothing left out), what the rich offers keep (read as `look.rs` reads the cells; a paragraph has the format where
//! its line feed stands), and the budgets ([`MAX_TEXT_CHARS`] characters, [`MAX_COPY_ROWS`] rows of either section, an offer
//! of [`MAX_RICH_BYTES`]).

mod char_look;
mod gathered;
mod html;
mod mark;
mod out;
mod para;
mod piece;
mod read;
mod rich;
mod rtf;
mod units;

use gathered::Gathered;
use out::Out;

use diacraft_doc::{Document, TextPart};
use diacraft_fonts::FontDb;

use super::face::query_fonts;
use super::text::{check_range, single, total_chars};
use super::{Align, Rgb};
use crate::draw::text_end::TextEnd;
use crate::draw::{MAX_TEXT_CHARS, Problem, replaced, shown_parts};

/// The most bytes of the rich text, and of the HTML.
pub(crate) const MAX_RICH_BYTES: usize = 8 * 1024 * 1024;
/// The most different `Character` rows, `Paragraph` rows and `Tabs` rows a copy reads.
pub(crate) const MAX_COPY_ROWS: usize = 4_096;
/// The face a run is given when its name holds nothing that can be written.
const FALLBACK_FONT: &str = "Arial";
/// The most characters of a face's name written.
const MAX_FONT_NAME: usize = 128;

/// What a copy of a range of a shape's characters offers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextOffers {
    /// The characters copied, with line feeds between lines; empty when there is nothing to copy.
    pub text: String,
    /// Rich Text Format, all ASCII; `None` when there is nothing to copy or it was left out ([`TextOffers::notes`]).
    pub rtf: Option<String>,
    /// An HTML fragment in UTF-8 of `p` and `pre` elements with inline styles; `None` as for `rtf`. A Windows window wraps it in `HTML Format`'s header.
    pub html: Option<String>,
    /// What was left out, in words.
    pub notes: Vec<String>,
}

/// The face's name as a writer holds it: the characters `keeps` lets through, no more than [`MAX_FONT_NAME`] of them, trimmed; [`FALLBACK_FONT`] when
/// nothing is left.
fn face(name: &str, keeps: impl Fn(char) -> bool) -> String {
    let kept: String = name.chars().filter(|c| keeps(*c)).take(MAX_FONT_NAME).collect();
    let kept = kept.trim();
    if kept.is_empty() { FALLBACK_FONT.to_owned() } else { kept.to_owned() }
}

/// What a copy of the characters `start..end` of shape `id` on a page offers (to 3). `edit` is what the window's text box holds and has not
/// sent yet, as [`editor_paragraphs`](super::editor_paragraphs) takes it: the characters `edit.0..edit.1` of the shape's text replaced by `edit.2`; `start`
/// and `end` count the characters of the text **as edited**. A range the text does not have, a shape that is not there and a group that shows no words of
/// its own are refused in words. Faces are named from the application's shared database when it is in hand, else from the bundled faces.
pub fn copy_offers(doc: &Document, page: u32, id: u32, edit: Option<(usize, usize, &str)>, start: usize, end: usize) -> Result<TextOffers, Problem> {
    copy_offers_in(doc, page, id, edit, start, end, &query_fonts())
}

/// [`copy_offers`] with the font database the renderer draws in, which names the face of a run no cell gives one (`face.rs`).
pub fn copy_offers_in(
    doc: &Document,
    page: u32,
    id: u32,
    edit: Option<(usize, usize, &str)>,
    start: usize,
    end: usize,
    fonts: &FontDb,
) -> Result<TextOffers, Problem> {
    offers_of(doc, page, id, edit, Some((start, end)), fonts)
}

/// What a copy of the **whole** text of shape `id` offers, its fields with the values they show: what `text.copy` offers with no range, and a text box for a label it holds
/// no characters of. A range of characters cannot name such a text, since a range with none offers nothing. `edit` is as [`copy_offers`] takes it.
pub fn copy_whole_offers(doc: &Document, page: u32, id: u32, edit: Option<(usize, usize, &str)>) -> Result<TextOffers, Problem> {
    copy_whole_offers_in(doc, page, id, edit, &query_fonts())
}

/// [`copy_whole_offers`] with the font database the renderer draws in, as [`copy_offers_in`] takes it.
pub fn copy_whole_offers_in(doc: &Document, page: u32, id: u32, edit: Option<(usize, usize, &str)>, fonts: &FontDb) -> Result<TextOffers, Problem> {
    offers_of(doc, page, id, edit, None, fonts)
}

/// The offers for the characters `range` of the text, or for the whole of it.
fn offers_of(
    doc: &Document,
    page: u32,
    id: u32,
    edit: Option<(usize, usize, &str)>,
    range: Option<(usize, usize)>,
    fonts: &FontDb,
) -> Result<TextOffers, Problem> {
    let at = single(doc, page, &[id])?;
    let shown = shown_parts(doc, &at);
    let changed;
    let mut parts: &[TextPart] = &shown;
    if let Some((from, to, text)) = edit
        && let Some(made) = replaced(parts, from, to, text)?
    {
        changed = made;
        parts = &changed;
    }
    // The mark at the end of the text is no character to copy, and a field before it stands at the end.
    let ends = TextEnd::of(parts);
    let parts = &ends.words;
    let total = total_chars(parts);
    let (start, end) = range.map_or((0, total), |(start, end)| (ends.place(start), ends.place(end)));
    check_range(start, end, total)?;
    if range.is_some() && start == end {
        return Ok(TextOffers::default());
    }
    let found = Gathered::of(parts, start, end, total);
    let mut offers = TextOffers { text: found.plain.clone(), ..TextOffers::default() };
    if found.plain.is_empty() {
        return Ok(offers);
    }
    let left_out = |why: String| format!(crate::said!("Only plain text is copied: {why}"), why = &why);
    if found.kept > MAX_TEXT_CHARS {
        offers.notes.push(left_out(format!(crate::said!("the selection is more than {most} characters"), most = &MAX_TEXT_CHARS)));
        return Ok(offers);
    }
    if found.too_many_rows(MAX_COPY_ROWS) {
        offers.notes.push(left_out(format!(crate::said!("the selection has more than {most} formats of runs or paragraphs"), most = &MAX_COPY_ROWS)));
        return Ok(offers);
    }
    let rich = read::rich_of(doc, &at, &found, fonts);
    let too_large = || left_out(format!(crate::said!("the rich text would be more than {most} MiB"), most = MAX_RICH_BYTES / (1024 * 1024)));
    offers.rtf = rtf::write(&rich, MAX_RICH_BYTES);
    offers.html = html::write(&rich, MAX_RICH_BYTES);
    if offers.rtf.is_none() || offers.html.is_none() {
        offers.notes.push(too_large());
    }
    Ok(offers)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/formatting/copy/tests.rs"]
mod tests;
