//! What the file's markup holds of a text that DiaCraft's data carries (`docs/diacraft-format.md` 7.3): the marks among its characters, and the styles, spans, links
//! and lists its paragraphs were read from.
//!
//! The text carried is the model's: its characters, its fields and its markers, which name the rows carried beside it. The markup beside it holds what no part of it says, and a save from the
//! model writes that again where the rows still say what the markup does.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Cells, RawNode, Row, RowKey, Section, SectionKey, Sheet, Text, TextPart, Value, breaks_kept};

use super::empty_text;
use super::shape_state::ShapeRead;
use crate::error::OdgError;
use crate::ext::fingerprint::{PARAGRAPH_CELLS, RUN_CELLS, format_value};
use crate::ext::hidden_runs;
use crate::ext::names::Gone;
use crate::ext::payload::Tier2;
use crate::read::elements::shapes::Cx;
use crate::read::elements::text::ParaOdf;
use crate::read::kept::apart::Apart;
use crate::read::kept::held;
use crate::read::values::cells::long_text_bytes;
use crate::read::{ITEMS_PER_CELL, Reader, cost};
use crate::write::paragraphs::runs::says_none_over_row;
use crate::write::runs_model::{ModelPara, Stretch, characters_stamp, model_paragraphs};

/// The most stretches of a paragraph looked at for the one a span's own characters are in: a span of more spans than this keeps the row its markup has.
const MOST_LOOKS: usize = 64;

/// The rows the paragraphs and spans of the markup are held with, by the row of the markup and the row of the text carried at one place.
struct Beside<'s> {
    names: &'static [&'static str],
    /// The section the markup gave, and the one the shape has once DiaCraft's data is over it.
    markup: Option<&'s Section>,
    carried: Option<&'s Section>,
    numbers: HashMap<(u32, Option<u32>), u32>,
    made: Section,
}

impl<'s> Beside<'s> {
    fn of(name: &str, names: &'static [&'static str], sheet: &'s Sheet, tier2: (&'s [Arc<Section>], &[Gone])) -> Beside<'s> {
        let key = SectionKey::new(name, None);
        let markup = sheet.section(&key).map(|s| &**s);
        let gone = tier2.1.iter().any(|g| matches!(g, Gone::Section(k) if *k == key));
        let over = tier2.0.iter().find(|s| s.name.as_str() == name && s.ix.is_none()).map(|s| &**s);
        Beside { names, markup, carried: over.or(markup.filter(|_| !gone)), numbers: HashMap::new(), made: Section::new(name, None) }
    }

    /// The number of the row that stands for row `markup` of the markup where the text carried names row `carried`: **the carried one while it says what the markup's does**, so that a row
    /// with a formula is the row the markup was written from, and the markup's own where it says something else (another program edited the text, and nothing told).
    fn row(&mut self, r: &mut Reader, markup: u32, carried: Option<u32>) -> Result<u32, OdgError> {
        if let Some(number) = self.numbers.get(&(markup, carried)) {
            return Ok(*number);
        }
        // A row of hidden words is the row without the mark of them.
        let find = |section: Option<&'s Section>, ix: u32| section.and_then(|s| s.row(&RowKey::Ix(hidden_runs::row_of(ix)))).map(|row| &**row);
        let was = find(self.markup, markup);
        let now = carried.and_then(|ix| find(self.carried, ix)).filter(|now| says_what(self.names, now, was));
        let cells = now.or(was).map(|row| &row.cells);
        r.take_items(cost::ROW.saturating_add(cells.map_or(0, |c| c.len()).saturating_mul(ITEMS_PER_CELL)))?;
        let mut cells = cells.cloned().unwrap_or_default();
        if let Some(was) = was.filter(|_| now.is_some()) {
            share_long(r, &mut cells, was);
        }
        let number = u32::try_from(self.made.rows.len()).unwrap_or(u32::MAX);
        self.made.rows.push(Arc::new(Row { ix: Some(number), cells, ..Row::default() }));
        self.numbers.insert((markup, carried), number);
        Ok(number)
    }
}

/// Puts the markup's cell in the place of each of `cells` that holds a long text and is equal to it. A long text of the markup is one value for all the shapes that show it, and each shape's data
/// has a copy of its own: what a read makes of a row it makes once for the rows of one value (`TextStamps`).
fn share_long(r: &mut Reader, cells: &mut Cells, was: &Row) {
    let long: Vec<CellName> = cells.iter().filter(|(_, cell)| long_text_bytes(cell) > 0).map(|(name, _)| name.clone()).collect();
    for name in long {
        let (Some(cell), Some(said)) = (cells.get(name.as_str()), was.cells.get(name.as_str())) else { continue };
        r.compared_bytes(long_text_bytes(said).min(long_text_bytes(cell)));
        if said == cell {
            let said = said.clone();
            cells.insert(name, said);
        }
    }
}

/// Whether the row `now` says nothing that the markup's row `was` does not: each of the cells `names` it holds has the value the markup has for it, or is off where the markup says nothing. A face
/// given by its place in the document's table is written as its name, and is not compared. **A row that names no face, where the markup's names one, says something else** ([`says_none_over_row`]): no
/// attribute says that, so a drawing written anew that took the row for the markup's would show the markup's face.
fn says_what(names: &[&str], now: &Row, was: Option<&Row>) -> bool {
    if was.is_some_and(|was| says_none_over_row(now, was)) {
        return false;
    }
    let number = |cell: &Cell| cell.value.as_ref().and_then(Value::number);
    names.iter().all(|name| {
        let Some(cell) = now.cells.get(*name) else { return true };
        if name.ends_with("Font") && number(cell).is_some() {
            return true;
        }
        match was.and_then(|row| row.cells.get(*name)) {
            Some(said) => format_value(name, said) == format_value(name, cell) && said.is_automatic_colour() == cell.is_automatic_colour(),
            None => number(cell) == Some(0.0),
        }
    })
}

/// The bytes of the characters `text` shows, one after another.
fn shown(text: &Text) -> impl Iterator<Item = u8> + '_ {
    text.parts.iter().flat_map(|part| match part {
        TextPart::Chars(chars) | TextPart::Fld { text: chars, .. } => chars.bytes(),
        _ => "".bytes(),
    })
}

/// The bytes a part shows.
fn length(part: &TextPart) -> usize {
    match part {
        TextPart::Chars(chars) | TextPart::Fld { text: chars, .. } => chars.len(),
        _ => 0,
    }
}

/// Where each field of `text` stands, in bytes of the characters shown, and what it shows.
fn fields(text: &Text) -> impl Iterator<Item = (usize, &str)> + '_ {
    let mut at = 0usize;
    text.parts.iter().filter_map(move |part| {
        let start = at;
        at = at.saturating_add(length(part));
        if let TextPart::Fld { text, .. } = part { Some((start, &**text)) } else { None }
    })
}

/// The marks among the parts of the markup's text, each with its place in bytes of the characters shown.
fn marks_of(markup: &mut Text) -> Vec<(usize, Box<RawNode>)> {
    let mut at = 0usize;
    let mut marks = Vec::new();
    for part in std::mem::take(&mut markup.parts) {
        at = at.saturating_add(length(&part));
        match part {
            TextPart::OdfRaw(node) => marks.push((at, node)),
            part => markup.parts.push(part),
        }
    }
    marks
}

/// Puts the marks in their places among the characters of the text carried: before a marker that stands at the same place, as the reader puts them, and after the ones that open a paragraph.
fn put_marks(carried: &mut Text, marks: Vec<(usize, Box<RawNode>)>) {
    let mut marks = marks.into_iter().peekable();
    let (mut at, mut opens) = (0usize, true);
    let mut out: Vec<TextPart> = Vec::with_capacity(carried.parts.len().saturating_add(marks.len().saturating_mul(2)));
    for part in std::mem::take(&mut carried.parts) {
        match part {
            TextPart::Chars(chars) => {
                let end = at.saturating_add(chars.len());
                opens = chars.ends_with('\n') || (opens && chars.is_empty());
                let mut from = 0usize;
                while let Some((place, node)) = marks.next_if(|(place, _)| *place < end) {
                    let to = place.saturating_sub(at);
                    if let Some(head) = chars.get(from..to).filter(|head| !head.is_empty()) {
                        out.push(TextPart::Chars(Arc::from(head)));
                        from = to;
                    }
                    out.push(TextPart::OdfRaw(node));
                }
                match chars.get(from..) {
                    Some(rest) if from > 0 => out.push(TextPart::Chars(Arc::from(rest))),
                    _ => out.push(TextPart::Chars(chars)),
                }
                at = end;
            }
            part => {
                while let Some((_, node)) = marks.next_if(|(place, _)| *place <= at && !opens) {
                    out.push(TextPart::OdfRaw(node));
                }
                let shows = length(&part);
                at = at.saturating_add(shows);
                opens &= shows == 0;
                out.push(part);
            }
        }
    }
    out.extend(marks.map(|(_, node)| TextPart::OdfRaw(node)));
    carried.parts = out;
}

/// The stretch of `para` that holds the character at `at`.
fn stretch_at<'p>(para: &'p ModelPara<'_>, at: usize) -> Option<&'p Stretch> {
    let ix = para.stretches.partition_point(|s| s.end <= at);
    para.stretches.get(ix).filter(|s| s.start <= at)
}

/// The place of the first character from `from` up to `to` that the paragraph has on row `row`.
fn first_on(para: &ModelPara<'_>, row: u32, (from, to): (usize, usize), looks: usize) -> Option<usize> {
    let ix = para.stretches.partition_point(|s| s.end <= from);
    para.stretches.iter().skip(ix).take(looks).take_while(|s| s.start < to).find(|s| s.row == row).map(|s| s.start.max(from))
}

/// Holds what the markup says of the shape's text beside the text that DiaCraft's data carries in its place ([`keep_markup`]). The words of a group ride on its face, which a save into the file writes
/// again as its characters alone once the group is moved: what is held beside them is the markup of the same text, marker for marker, and no look that the data says another way.
pub(super) fn hold_text_markup(r: &mut Reader, state: &mut ShapeRead<'_, '_, '_, '_>, tier2: &mut Tier2) -> Result<(), OdgError> {
    empty_text::judge(state, tier2);
    if tier2.text.is_none() {
        return Ok(());
    }
    let (markup, native) = (state.shape.text.take(), std::mem::take(&mut state.work.text_paragraphs));
    let on_a_face = state.graphic.and_then(|g| state.cx.set.get(g)).is_some_and(|style| style.dia.face.is_some());
    let one_text =
        || markup.as_ref().zip(tier2.text.as_ref()).is_some_and(|(said, carried)| said.parts == breaks_kept(carried.parts.clone(), |_| false));
    if on_a_face && !one_text() {
        return Ok(());
    }
    keep_markup(r, state.cx, &state.sheet, markup, tier2, native)
}

/// **Holds the markup of a text beside the text DiaCraft's data carries of it**, when the two show the same characters and fields: the marks go to their places among the carried characters, and
/// what each paragraph and span named is held with the stamps of the carried characters and rows ([`Beside::row`]). Markup of another text goes with that text. Everything copied is charged
/// before it is.
pub(super) fn keep_markup(
    r: &mut Reader,
    cx: &mut Cx<'_>,
    sheet: &Sheet,
    markup: Option<Arc<Text>>,
    tier2: &mut Tier2,
    mut native: Vec<ParaOdf>,
) -> Result<(), OdgError> {
    let of_a_theme = Apart::has_a_theme(tier2);
    let Tier2 { text: Some(carried), sections, gone, text_end, .. } = tier2 else { return Ok(()) };
    let Some(markup) = markup else { return Ok(()) };
    let bytes = Tier2::text_bytes(&markup);
    r.text_units(bytes.saturating_add(markup.parts.len()).saturating_add(carried.parts.len()));
    if bytes != Tier2::text_bytes(carried) || !shown(&markup).eq(shown(carried)) || !fields(&markup).eq(fields(carried)) {
        return Ok(());
    }
    let mut markup = Arc::unwrap_or_clone(markup);
    let marks = marks_of(&mut markup);
    if !marks.is_empty() {
        // Each mark is a part, and may divide the characters it stands among. (The marks themselves were charged when they were read.)
        r.take_items(marks.len().saturating_mul(2).saturating_mul(cost::TEXT_PART))?;
        r.take_bytes(bytes)?;
        put_marks(carried, marks);
    }
    // The styles that the paragraphs and the spans name say the theme's look as it was: they are not the text's ([`Apart`]). A list or another program's element holds its own.
    let plain = |para: &ParaOdf| para.element.is_none() && para.levels.is_empty() && para.spans.iter().all(|span| span.element.is_none());
    if of_a_theme && native.iter().all(plain) {
        return Ok(());
    }
    // The characters of the two texts by paragraph, held until the stamps are made.
    r.take_model_bytes(bytes.saturating_mul(2))?;
    let (Ok(was), Ok(now)) = (model_paragraphs(&markup, &mut 0), model_paragraphs(carried, &mut 0)) else { return Ok(()) };
    // (The line after a line break that DiaCraft's data puts at the end of the text is no paragraph of the markup.)
    let lines = native.len().saturating_add(usize::from(*text_end));
    if was.paras.len() != lines || now.paras.len() != lines {
        return Ok(());
    }
    let over = (sections.as_slice(), gone.as_slice());
    let mut runs = Beside::of("Character", &RUN_CELLS, sheet, over);
    let mut paragraphs = Beside::of("Paragraph", &PARAGRAPH_CELLS, sheet, over);
    for (para, (was, now)) in native.iter_mut().zip(was.paras.iter().zip(&now.paras)) {
        para.characters = characters_stamp(now, para.spans.iter().map(|s| (short(s.from), short(s.to))));
        para.row = paragraphs.row(r, para.row, Some(now.pp))?;
        let mut held = |row: u32, place: (usize, usize), looks: usize| {
            let at = first_on(was, row, place, looks);
            // A row of hidden words stays one (its new number takes the mark).
            runs.row(r, row, at.and_then(|at| stretch_at(now, at)).map(|s| s.row)).map(|number| number | (row & hidden_runs::HIDDEN_ROW))
        };
        for span in &mut para.spans {
            if let Some(row) = span.row {
                span.row = Some(held(row, (span.from, span.to), MOST_LOOKS)?);
            }
        }
        if let Some(row) = para.own_row {
            para.own_row = Some(held(row, (0, usize::MAX), usize::MAX)?);
        }
    }
    let rows = Sheet { sections: vec![Arc::new(runs.made), Arc::new(paragraphs.made)], ..Sheet::default() };
    if let Some(odf) = held::text_odf(r, &mut cx.shared.text_stamps, cx.set, &rows, &native)? {
        carried.ext.make_mut().odf = odf;
    }
    Ok(())
}

/// A place in a paragraph as the held markup says it.
fn short(place: usize) -> u32 {
    u32::try_from(place).unwrap_or(u32::MAX)
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/read/elements/shapes/frame_shows/carried_text/tests.rs"]
mod tests;
