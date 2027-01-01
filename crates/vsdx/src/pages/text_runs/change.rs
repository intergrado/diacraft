//! What a shape is written with once its runs have their numbers, and the putting of it into the copy of the drawing.

use std::cell::Cell as Counter;
use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::restamp::{GivenRow, restamp};
use diacraft_doc::{Document, MAX_ROWS_PER_SECTION, Owner, Row, Section, SectionKey, Shape, Text};

use super::each_kind::{EachKind, RunRows};
use super::kind::Kind;
use super::new_rows::{NewRows, section_of};
use super::takes;
use crate::pages::place::shape_mut;

/// What a shape is written with in place of what it holds.
#[derive(Debug)]
pub(super) struct Change {
    pub(super) owner: Owner,
    /// The place of the page or the master in its list.
    pub(super) place: usize,
    /// Where the shape is on it.
    pub(super) path: Vec<u32>,
    /// Its text with the marks numbered, where one mark or more is another.
    pub(super) text: Option<Arc<Text>>,
    pub(super) rows: EachKind<Option<NewRows>>,
}

impl Change {
    pub(super) fn is_empty(&self) -> bool {
        self.text.is_none() && !self.rows.any(Option::is_some)
    }

    /// Puts the change into `out`, a copy of the drawing that it was found in.
    pub(super) fn write(&self, out: &mut Document) {
        let list = match self.owner {
            Owner::Page(_) => out.pages.get_mut(self.place).map(|page| &mut Arc::make_mut(page).shapes),
            Owner::Master(_) => out.masters.get_mut(self.place).map(|master| &mut Arc::make_mut(master).shapes),
        };
        let Some(shape) = list.and_then(|list| shape_mut(list, &self.path)) else { return };
        if let Some(text) = &self.text {
            shape.text = Some(Arc::clone(text));
        }
        for kind in Kind::ALL {
            if let Some(rows) = self.rows.get(kind) {
                put_rows(shape, kind, rows);
            }
        }
    }
}

/// Puts the rows of one section into `shape`. A section that is left with nothing goes.
fn put_rows(shape: &mut Shape, kind: Kind, rows: &NewRows) {
    let mut counted = shape.counted_sheet();
    if !rows.gone.is_empty() || !rows.puts.is_empty() {
        // Refused only where the shape holds as many sections as one may, and it then has no row to take out either.
        let Ok(section) = counted.section_mut(&SectionKey::new(kind.section(), None)) else { return };
        put_in_section(section, rows);
    }
    counted.remove_sections(|section| {
        section.name.as_str() == kind.section() && section.ix.is_none() && !section.del && section.rows.is_empty() && section.cells.is_empty()
    });
}

/// Puts the rows where rows of their numbers stand, and the others after the rows of the section, **all at once** (`text_rows.rs` says why); the rows are then in the order of their numbers. Where there are no
/// others, each row stays where it stands: a file of another program can hold them in any order.
fn put_in_section(section: &mut Section, rows: &NewRows) {
    section.retain_rows(|row| row.ix.is_none_or(|ix| !rows.gone.contains(&ix)));
    let mut new = rows.puts.clone();
    for held in section.rows.iter_mut() {
        if let Some(row) = held.ix.and_then(|ix| new.remove(&ix)) {
            *held = row;
        }
    }
    let old = section.rows.len();
    section.rows.extend(new.into_values().take(MAX_ROWS_PER_SECTION.saturating_sub(old)));
    let made: Vec<usize> = (old..section.rows.len()).collect();
    if made.is_empty() {
        return;
    }
    section.passthrough.children_inserted(section.cells.len(), old, &made, true);
    section.sort_rows_by_key(|row| row.ix);
}

/// The text `text` of `shape`, with the marks it had, whose styles that an `.odg` named for its paragraphs and runs are stamped by the rows that the runs stand on now: `runs` are the rows they stood on, where they
/// have other numbers, and `rows` are the rows made. The style of a paragraph is told by the number of its row too, so the text is given its new marks after this. `None` where no such row is another, and when
/// the looks are used up: the styles are then written from the rows.
pub(super) fn restamped(
    shape: &Shape,
    text: &Arc<Text>,
    runs: &RunRows,
    rows: &EachKind<Option<NewRows>>,
    looks: &Counter<usize>,
) -> Option<Arc<Text>> {
    if text.ext.get().is_none_or(|data| data.odf.paragraphs.is_empty()) {
        return None;
    }
    let mut held: Vec<(bool, Arc<Row>)> = Vec::new();
    let mut given: Vec<GivenRow> = Vec::new();
    for kind in [Kind::Letters, Kind::Paragraphs] {
        let paragraph = kind == Kind::Paragraphs;
        let Ok(Some(section)) = section_of(shape, kind) else { continue };
        held.extend(section.rows.iter().map(|row| (paragraph, Arc::clone(row))));
        let Some(puts) = rows.get(kind).as_ref().map(|rows| &rows.puts) else { continue };
        // The first run that stood on each row, by the number of the row.
        let runs = runs.get(kind).as_deref();
        if !takes(looks, runs.map_or(0, <[u32]>::len).saturating_add(section.rows.len())) {
            return None;
        }
        let mut firsts: HashMap<u32, u32> = HashMap::new();
        for (place, old) in (0u32..).zip(runs.into_iter().flatten()) {
            firsts.entry(*old).or_insert(place);
        }
        for row in section.rows.iter().filter(|row| !row.del) {
            // The runs that stood on one row stand on rows of the same cells, but where the first of them still stands on the first row: that one is as it was, and so are the styles that name it.
            let now = if runs.is_some() { row.ix.and_then(|ix| firsts.get(&ix).copied()) } else { row.ix };
            if let Some(new) = now.and_then(|now| puts.get(&now)).filter(|new| new.cells != row.cells) {
                given.push(GivenRow::whole(paragraph, row, Row::clone(new)));
            }
        }
    }
    if given.is_empty() {
        return None;
    }
    let mut out = Arc::clone(text);
    let mut step = |by| if takes(looks, usize::try_from(by).unwrap_or(usize::MAX)) { Ok(()) } else { Err(()) };
    restamp(&mut out, &given, &held, &mut step).ok().map(|()| out)
}
