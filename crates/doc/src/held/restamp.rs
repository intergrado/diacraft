//! The held styles of the text of an `.odg` where its rows are given cells: they stand beside the rows as they now are.
//!
//! What a paragraph or a run of an `.odg` named ([`OdfTextStyle`]) is stamped by the cells of the row it was read with, and a writer keeps a style only while the row it finds is that row. A row that is
//! given cells is another row to the stamp, so the styles beside it are stamped again by the row it now is: **the cells given are the ones the format already said by saying nothing**, and the held style
//! is still what the file stated.

use std::collections::HashMap;
use std::sync::Arc;

use super::odf::{HeldStyleValue, OdfTextStyle, TextGroup};
use super::stamp::{Stamp, stamp_text_group, stamp_text_row};
use crate::parts::shape::{Text, TextPart};
use crate::sheet::Row;
use crate::sheet::raw::{Passthrough, RawAttrs};
use crate::sheet::value::Value;

/// How an OpenDocument file says black, the colour of letters that nothing gives another.
const BLACK: &str = "#000000";

/// A row of a shape's text that was given cells, as it was read and as it is now.
#[derive(Clone, Debug)]
pub struct GivenRow {
    /// Whether it is a `Paragraph` row (and not a `Character` one).
    pub paragraph: bool,
    old: Arc<Row>,
    new: Row,
    /// The stamp of `new` as a whole row (made once: a style that stands on the row is stamped by it).
    stamp: Stamp,
    /// Whether a colour that the row has now and did not have is one that its letters were given.
    is_coloured: bool,
}

impl GivenRow {
    /// The row `old`, which is `new` now. A colour that it did not have is said by the styles on it.
    pub fn of(paragraph: bool, old: &Arc<Row>, new: Row) -> GivenRow {
        GivenRow { paragraph, old: Arc::clone(old), stamp: stamp_text_row(&new), new, is_coloured: true }
    }

    /// The row `old`, which is `new` now: every cell given is one that the row read from a sheet under it, and no style on it says more than it did.
    pub fn whole(paragraph: bool, old: &Arc<Row>, new: Row) -> GivenRow {
        GivenRow { is_coloured: false, ..GivenRow::of(paragraph, old, new) }
    }

    /// The colour that letters which had the automatic one, or none of their own, were given, as an OpenDocument file says it.
    fn colour_given(&self) -> Option<String> {
        let colour = |row: &Row| row.cells.get("Color").filter(|cell| !cell.is_automatic_colour()).and_then(|cell| cell.value.clone());
        let now = colour(&self.new).filter(|_| self.is_coloured && colour(&self.old).is_none())?;
        Some(if now.number() == Some(0.0) { BLACK.to_owned() } else { now.text().to_ascii_lowercase() })
    }

    /// Stamps `style`, which stood on the row as it was read, by the row as it now is ([`restamp`]).
    fn stands_under(&self, style: &mut OdfTextStyle) {
        let colour = self.colour_given();
        for value in style.held.iter_mut().filter(|value| value.group.is_paragraph() == self.paragraph) {
            if value.stamp == Some(stamp_text_group(&self.old, value.group)) {
                value.stamp = Some(stamp_text_group(&self.new, value.group));
                if let Some(colour) = colour.as_ref().filter(|_| value.group == TextGroup::Color) {
                    value.attrs = saying(colour);
                }
            }
        }
        for group in TextGroup::ALL.iter().copied().filter(|group| group.is_paragraph() == self.paragraph) {
            let now = stamp_text_group(&self.new, group);
            // A group the row stated before (an alignment that is `justify`, which no held value spells) is written from its cells as it was.
            if stamp_text_group(&self.old, group) != now && !stated(&self.old, group) && !style.held.iter().any(|value| value.group == group) {
                let given = colour.as_ref().filter(|colour| group == TextGroup::Color && *colour != BLACK);
                let attrs = given.map(|colour| saying(colour)).unwrap_or_default();
                style.held.push(HeldStyleValue { group, stamp: Some(now), attrs, kept: Passthrough::new() });
            }
        }
        style.stamp = Some(self.stamp);
    }
}

/// What a style says that gives letters `colour`.
fn saying(colour: &str) -> RawAttrs {
    RawAttrs::from_pairs([("fo:color", colour)])
}

/// Whether `row`, as it was read, states anything in `group` through the cells that write its attributes: the alignment through `HorzAlign` alone (`Flags` is its own group, the writing mode), the
/// underline through `DblUnderline` or the underline bit of `Style` (a `Style` with the bit clear writes none), and every other group through any of its cells. A cell that is not a plain number
/// is taken to state.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the style bits are checked to 0 to 2^32 just before and cut toward zero"
)]
fn stated(row: &Row, group: TextGroup) -> bool {
    let has = |name: &str| row.cells.contains_key(name);
    match group {
        TextGroup::HorzAlign => has("HorzAlign"),
        TextGroup::Underline => {
            has("DblUnderline")
                || row.cells.get("Style").is_some_and(|cell| match cell.value.as_ref().and_then(Value::number) {
                    Some(bits) => !(0.0..4_294_967_296.0).contains(&bits) || (bits as u32) & 4 != 0,
                    None => true,
                })
        }
        // The automatic colour is what a file gives that states none.
        TextGroup::Color => row.cells.get("Color").is_some_and(|cell| !cell.is_automatic_colour()),
        other => other.cells().iter().any(|name| has(name)),
    }
}

/// What stands on a row of the text of an `.odg`, once the rows `done` of its rows `rows` were given cells. Each group the cells given belong to, and for which the style held no value, holds a value of
/// no attribute, which is the statement "the file stated none of this group", so that a writer does not write a cell given as a statement the file never made (a line height of 120% on a paragraph that
/// had none). **Letters that lost the automatic colour** are another case: their style says the colour they were given, in place of `style:use-window-font-color`, and says nothing where that is black
/// and it said nothing before.
///
/// A paragraph stands on the row its marker names ([`paragraph_rows`]), while the style is stamped by that row. Any other style is told to stand on a row by the stamp of the row it was read with
/// ([`rows_by_stamp`]). (A row with no cell, which stamps as every row that is not there, is none a style can be told to stand on, and the style is left as it is.)
///
/// `step` is asked for the work before it is done, and what it refuses ends the walk.
///
/// # Errors
/// What `step` refuses with. The text then holds some of its styles stamped anew, and is not to be written.
pub fn restamp<E>(text: &mut Arc<Text>, done: &[GivenRow], rows: &[(bool, Arc<Row>)], step: &mut dyn FnMut(u64) -> Result<(), E>) -> Result<(), E> {
    if text.ext.get().is_none_or(|data| data.odf.paragraphs.is_empty()) {
        return Ok(());
    }
    // The place of each completed row in `done`, by the row as it was read (one lookup for each row below, and not a scan of `done`).
    let place_of: HashMap<(bool, *const Row), usize> = done.iter().enumerate().map(|(at, d)| ((d.paragraph, Arc::as_ptr(&d.old)), at)).collect();
    let completed = |paragraph: bool, row: &Arc<Row>| place_of.get(&(paragraph, Arc::as_ptr(row))).copied().filter(|_| !row.cells.is_empty());
    let stands_for = rows_by_stamp(done, rows, completed, step)?;
    let completed_for = |paragraph: bool, stamp: Option<Stamp>| done.get(stands_for.get(&(paragraph, stamp?)).copied().flatten()?);
    // Each `Paragraph` row by its number, with its stamp as it was read (made once: many paragraphs stand on one row).
    let numbered =
        rows.iter().filter(|(paragraph, _)| *paragraph).filter_map(|(_, row)| Some((row.ix?, (stamp_text_row(row), completed(true, row)))));
    let by_number: HashMap<u32, (Stamp, Option<usize>)> = numbered.collect();
    let on_rows = paragraph_rows(text, step)?;
    let put = |style: &mut OdfTextStyle, row: Option<&GivenRow>, step: &mut dyn FnMut(u64) -> Result<(), E>| -> Result<(), E> {
        step(1u64.saturating_add(style.held.len() as u64))?;
        if let Some(row) = row {
            step(TextGroup::ALL.len() as u64)?;
            row.stands_under(style);
        }
        // The values a paragraph holds for its own text are stamped by the whole `Character` row of that text.
        let mut given: Option<(Stamp, String)> = None;
        for value in &mut style.held {
            if let Some(row) = completed_for(false, value.stamp) {
                value.stamp = Some(row.stamp);
                given = row.colour_given().map(|colour| (row.stamp, colour));
            }
        }
        if let Some((stamp, colour)) = given {
            say_the_colour(style, stamp, &colour);
        }
        Ok(())
    };
    for (at, paragraph) in Arc::make_mut(text).ext.make_mut().odf.paragraphs.iter_mut().enumerate() {
        let stamp = paragraph.style.stamp;
        let named = on_rows.get(at).and_then(|ix| by_number.get(ix)).filter(|(read, _)| stamp == Some(*read));
        let row = named.map_or_else(|| completed_for(true, stamp), |(_, place)| done.get((*place)?));
        put(&mut paragraph.style, row, step)?;
        for run in &mut paragraph.runs {
            let row = completed_for(false, run.style.stamp);
            put(&mut run.style, row, step)?;
        }
    }
    Ok(())
}

/// Puts `colour` in the value that the style of a paragraph holds for the colour of its own text, which stands on the row of the stamp `stamp`.
fn say_the_colour(style: &mut OdfTextStyle, stamp: Stamp, colour: &str) {
    let mut held = style.held.iter_mut().filter(|value| value.stamp == Some(stamp));
    match held.find(|value| value.group == TextGroup::Color) {
        Some(value) => value.attrs = saying(colour),
        None if colour == BLACK => {}
        None => {
            style.held.push(HeldStyleValue { group: TextGroup::Color, stamp: Some(stamp), attrs: saying(colour), kept: Passthrough::new() });
        }
    }
}

/// The completed row (its place in `done`) that each stamp of a row, as it was read, stands for. **Rows of the same cells have one stamp**: it stands for the first of them where all were given the
/// same cells, and for none (`None`) where one was not, or was given others.
fn rows_by_stamp<E>(
    done: &[GivenRow],
    rows: &[(bool, Arc<Row>)],
    completed: impl Fn(bool, &Arc<Row>) -> Option<usize>,
    step: &mut dyn FnMut(u64) -> Result<(), E>,
) -> Result<HashMap<(bool, Stamp), Option<usize>>, E> {
    let now = |at: Option<usize>| at.and_then(|at| done.get(at)).map(|row| row.stamp);
    let mut stands_for: HashMap<(bool, Stamp), Option<usize>> = HashMap::new();
    for (paragraph, row) in rows {
        step(1)?;
        let place = completed(*paragraph, row);
        let first = stands_for.entry((*paragraph, stamp_text_row(row))).or_insert(place);
        if now(*first) != now(place) {
            *first = None;
        }
    }
    Ok(stands_for)
}

/// The `Paragraph` row each paragraph of `text` is on: the one its last marker names where its first character, or the line break that ends it, stands (row 0 before any marker). `step` is asked for the work before it is done.
///
/// # Errors
/// What `step` refuses with.
pub fn paragraph_rows<E>(text: &Text, step: &mut dyn FnMut(u64) -> Result<(), E>) -> Result<Vec<u32>, E> {
    let (mut on, mut open) = (0u32, false);
    let mut rows = Vec::new();
    for part in &text.parts {
        step(1)?;
        match part {
            TextPart::Pp(ix) => on = *ix,
            TextPart::Chars(chars) | TextPart::Fld { text: chars, .. } => {
                for line in chars.split_inclusive('\n') {
                    if !open {
                        step(1)?;
                        rows.push(on);
                    }
                    open = !line.ends_with('\n');
                }
            }
            _ => {}
        }
    }
    if !open {
        rows.push(on);
    }
    Ok(rows)
}
