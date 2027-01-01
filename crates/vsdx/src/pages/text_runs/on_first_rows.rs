//! The runs of an `.odg`'s texts on the first row again, for a save of a drawing that went through a VSDX file back into an `.odg` ([`on_first_rows_again`]).
//!
//! An `.odg` says the look of plain words by the style of their paragraph, and the reader puts all of them on the first row. A VSDX file holds a whole copy of that row for each stretch of them after another,
//! and the words of a copy would be written into the `.odg` with a style of their own that says every cell. **A row that a style of the `.odg` stands on is none of these**: its words said the
//! same as the first row by other words, and are written as the `.odg` had them.
//!
//! **A row says no more what an `.odg` says by saying nothing** ([`without_unsaid`]): that its letters are not see-through, and that the gap after a bullet is the usual one. It does so in a VSDX file to state
//! every cell, and a row with such a cell would be written into the `.odg` once more, beside the words and the styles that say the rest of it.

use std::cell::{Cell as Counter, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::sync::Arc;

use diacraft_doc::lang::{KeptStyles, LineLetters, reading_language};
use diacraft_doc::restamp::paragraph_rows;
use diacraft_doc::whole_row::Unsaid;
use diacraft_doc::{
    Cell, CellAddr, Document, OdfParagraph, Owner, Resolver, Row, RowKey, Shape, ShapeRef, SheetRef, Stamp, Text, Value, stamp_text_row,
};

use super::change::{Change, restamped};
use super::each_kind::EachKind;
use super::kind::Kind;
use super::named_rows::NamedRows;
use super::new_rows::{NewRows, RowMaker, section_of};
use super::{MOST_CELLS, MOST_LOOKS, changed, has_a_number_twice, rows_named, takes};
use crate::pages::follow::each_shape;

/// The kinds of rows that the styles of an `.odg` stand on.
const STYLED: [Kind; 2] = [Kind::Letters, Kind::Paragraphs];

/// The cells that say at 0 what an `.odg` says by saying nothing.
const UNSAID: [(Kind, &str); 2] = [(Kind::Letters, "ColorTrans"), (Kind::Paragraphs, "TextPosAfterBullet")];

/// The drawing `doc` with each run and paragraph of an `.odg`'s text on a page that stands on a copy of its first row on that row again, without the copy, and with the other rows past the first
/// [`without_unsaid`]. `None` where there is none (the common case, which copies nothing). A copy that a formula names by its number stays, and so does every row of a master.
pub fn on_first_rows_again(doc: &Document) -> Option<Document> {
    let mut asks = false;
    for page in doc.pages.iter() {
        each_shape(&page.shapes, |_, shape| asks = asks || is_asked_for(shape));
    }
    if !asks || has_a_number_twice(doc) {
        return None;
    }
    let (looks, cells) = (Counter::new(MOST_LOOKS), Counter::new(MOST_CELLS));
    let given = Resolver::new(doc);
    let named = NamedRows::of(&given, |wanted| takes(&looks, wanted))?;
    let (language, kept) = (reading_language(doc), KeptStyles::default());
    let mut changes = Vec::new();
    for (place, page) in doc.pages.iter().enumerate() {
        each_shape(&page.shapes, |path, shape| {
            if !is_asked_for(shape) {
                return;
            }
            let at = ShapeRef { owner: Owner::Page(page.id), path: path.to_vec() };
            let maker = RowMaker {
                given: &given,
                under: &given,
                sheet: SheetRef::Shape(at.clone()),
                shape,
                master: None,
                of_master: None,
                shows_the_master: false,
                styles_past_first: false,
                unsaid: Unsaid::under_a_root(true, language.as_str()),
                letters: LineLetters::default(),
                language: &language,
                kept: &kept,
                looks: &looks,
                cells: &cells,
                made: RefCell::default(),
            };
            changes.extend(joined(&maker, &named, place, at));
        });
    }
    changed(doc, None, &changes)
}

/// Whether `shape` has a text of its own that an `.odg` gave, with a mark for a row past the first.
fn is_asked_for(shape: &Shape) -> bool {
    let text = shape.text.as_deref().filter(|_| !shape.del && shape.holds_odf());
    text.is_some_and(|text| text.parts.iter().filter_map(Kind::of_mark).any(|(_, ix)| ix > 0))
}

/// What the shape of `maker`, at `at` on the page at `place`, is written with once its copies of the first row are no rows of their own. `None` where it is written as it is.
fn joined(maker: &RowMaker<'_, '_>, named: &NamedRows, place: usize, at: ShapeRef) -> Option<Change> {
    let given = maker.shape.text.as_ref()?;
    let mut copies: EachKind<BTreeSet<u32>> = EachKind::default();
    for kind in STYLED {
        let mut found = maker.copies_of_the_first(kind, &rows_named(given, kind)).unwrap_or_default();
        without_styled(given, kind, &mut found, maker.looks)?;
        let found: BTreeSet<u32> = found.into_keys().collect();
        if !named.holds_one_of(&at, None, kind, &found) {
            *copies.get_mut(kind) = found;
        }
    }
    let rows = EachKind::of(|kind| {
        let gone = copies.get(kind).clone();
        let puts = without_unsaid(maker, kind, &gone);
        (!gone.is_empty() || !puts.is_empty()).then_some(NewRows { puts, gone })
    });
    if !rows.any(Option::is_some) {
        return None;
    }
    let mut text = restamped(maker.shape, given, &EachKind::default(), &rows, maker.looks).unwrap_or_else(|| Arc::clone(given));
    if copies.any(|found| !found.is_empty()) {
        for part in &mut Arc::make_mut(&mut text).parts {
            if let Some((kind, ix)) = Kind::of_mark(part)
                && copies.get(kind).contains(&ix)
            {
                *part = kind.mark(0);
            }
        }
    }
    Some(Change { owner: at.owner, place, path: at.path, text: Some(text), rows })
}

/// The rows of `kind` past the first, but those of `gone`, that say at 0 a cell of [`UNSAID`], each without it. A row whose master or style gives the cell another way keeps it.
fn without_unsaid(maker: &RowMaker<'_, '_>, kind: Kind, gone: &BTreeSet<u32>) -> BTreeMap<u32, Arc<Row>> {
    let mut puts = BTreeMap::new();
    let Some((_, name)) = UNSAID.iter().find(|(of, _)| *of == kind) else { return puts };
    let Ok(Some(section)) = section_of(maker.shape, kind) else { return puts };
    let zero = Cell::constant(Value::from_text("0"));
    for row in section.rows.iter().filter(|row| !row.del && row.cells.get(*name) == Some(&zero)) {
        let Some(ix) = row.ix.filter(|ix| *ix > 0 && !gone.contains(ix)) else { continue };
        if !takes(maker.looks, row.cells.len()) {
            break;
        }
        if !maker.given.inherits(&maker.sheet, &CellAddr::in_row(kind.section(), None, RowKey::Ix(ix), name)) {
            let mut row = Row::clone(row);
            row.replace_cells(row.cells.iter().filter(|(held, _)| held.as_str() != *name).map(|(held, cell)| (held.clone(), cell.clone())).collect());
            puts.insert(ix, Arc::new(row));
        }
    }
    puts
}

/// Takes out of `copies` the rows that a style which the `.odg` named stands on: the style is held by a stamp of the cells of its row. A paragraph is on the row that its mark names, while the text has the
/// paragraphs that the `.odg` had; a run, and a paragraph of a text with others, is told by the stamp alone. `None` when the looks are used up.
fn without_styled(text: &Text, kind: Kind, copies: &mut BTreeMap<u32, &Arc<Row>>, looks: &Counter<usize>) -> Option<()> {
    let odf = text.ext.get().filter(|_| !copies.is_empty()).map(|data| &data.odf);
    let Some(paragraphs) = odf.map(|odf| odf.paragraphs.as_slice()).filter(|paragraphs| !paragraphs.is_empty()) else { return Some(()) };
    let mut step = |by: u64| if takes(looks, usize::try_from(by).unwrap_or(usize::MAX)) { Ok(()) } else { Err(()) };
    step(copies.len() as u64).ok()?;
    let mut stamps: BTreeMap<u32, Stamp> = copies.iter().map(|(ix, row)| (*ix, stamp_text_row(row))).collect();
    if kind == Kind::Paragraphs {
        let on = paragraph_rows(text, &mut step).ok()?;
        if on.len() == paragraphs.len() {
            for (ix, paragraph) in on.iter().zip(paragraphs) {
                if paragraph.style.stamp.is_some() && stamps.get(ix).copied() == paragraph.style.stamp {
                    copies.remove(ix);
                }
            }
            return Some(());
        }
    }
    let runs = paragraphs.iter().map(|paragraph| paragraph.runs.len().saturating_add(paragraph.style.held.len()).saturating_add(1));
    step(runs.fold(0, usize::saturating_add) as u64).ok()?;
    let styled: HashSet<Stamp> = match kind {
        Kind::Paragraphs => paragraphs.iter().filter_map(|paragraph| paragraph.style.stamp).collect(),
        _ => paragraphs.iter().flat_map(stamps_of_letters).collect(),
    };
    stamps.retain(|_, stamp| styled.contains(stamp));
    copies.retain(|ix, _| !stamps.contains_key(ix));
    Some(())
}

/// The stamps of the rows of letters that the styles of a paragraph and of its runs stand on.
fn stamps_of_letters(paragraph: &OdfParagraph) -> impl Iterator<Item = Stamp> {
    let of_its_own_words = paragraph.style.held.iter().filter(|value| !value.group.is_paragraph()).filter_map(|value| value.stamp);
    paragraph.runs.iter().filter_map(|run| run.style.stamp).chain(of_its_own_words)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/vsdx/src/pages/text_runs/on_first_rows/tests.rs"]
mod tests;
