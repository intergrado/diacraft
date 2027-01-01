//! The numbers of a shape's connection points: 0, 1, 2 with no gap.
//!
//! A file of the drawing names a point by its place among the points the shape really has, and DiaCraft names it by its row's `IX`, so the two are one only while no
//! number is missing. So the points behind one that goes move up, and a point that comes takes the first number free. A row that moves can no longer be the master's:
//! it is written as a row of the shape's own with every cell (`local`), and the rows the master gives behind the last point are deleted rows. Every
//! formula and `Connect` row of the page that names a point follows it (`conn_refs`). A section whose rows have names is keyed by them and is left as it is.
//!
//! An edit that changes which points a shape has writes the rows that will move ([`take_moved`]) at their old numbers, lets what names them follow, and then puts every
//! row at its new number ([`lay_out`]).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_calc::row_refs::RowName;
use diacraft_doc::{Cell, Document, MAX_SHAPE_DEPTH, Owner, Row, RowKey, SectionKey, ShapeRef, SheetRef};

use super::Loaded;
use super::local::{self, ELEMENT, Inherited};
use crate::draw::conn_marker::{Marker, Term};
use crate::draw::conn_refs::{Fate, MAX_MAPPED_ROWS, RowEntry, RowMap, ScanWork, renumber_connects, renumber_page};
use crate::draw::sheet_rows::{default_cell, plain};
use crate::draw::{Problem, Reader};

/// The points of a shape as they are numbered before an edit of which points it has, and after it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Numbering {
    /// The numbers, before, of the points that stay, rising.
    stay: Vec<u32>,
    /// The number a new point takes, if one comes.
    new: Option<u32>,
}

impl Numbering {
    /// The numbering of the points of the shape at `at`. `None` when its rows have names, or are more than a call renumbers.
    pub(crate) fn of(reader: &Reader<'_>, at: &ShapeRef) -> Option<Numbering> {
        let rows = reader.resolver().effective_row_keys(&SheetRef::Shape(at.clone()), &SectionKey::new(ELEMENT, None))?;
        let number = |key: &RowKey| match key {
            RowKey::Ix(ix) => Some(*ix),
            RowKey::Name(_) => None,
        };
        // A section with no row left is keyed as the rows the layers give are.
        if rows.is_empty() && local::inherited(reader, at).keys.iter().any(|key| number(key).is_none()) {
            return None;
        }
        let stay: Vec<u32> = rows.iter().map(|row| number(&row.key)).collect::<Option<_>>()?;
        (stay.len() <= MAX_MAPPED_ROWS).then(|| Numbering::over(stay.into_iter()))
    }

    /// The numbering of points numbered `numbers`.
    pub(crate) fn over(numbers: impl Iterator<Item = u32>) -> Numbering {
        let mut stay: Vec<u32> = numbers.collect();
        stay.sort_unstable();
        stay.dedup();
        Numbering { stay, new: None }
    }

    /// The numbering after the points `gone` are taken away.
    pub(crate) fn without(mut self, gone: &[u32]) -> Numbering {
        let gone: HashSet<u32> = gone.iter().copied().collect();
        self.stay.retain(|number| !gone.contains(number));
        self
    }

    /// The numbering with a new point at `place`, after the last one when `place` is past it.
    pub(crate) fn with_new(mut self, place: usize) -> Numbering {
        self.new = u32::try_from(place.min(self.stay.len())).ok();
        self
    }

    /// The numbering with a new point after the last one, and its number.
    pub(crate) fn with_last(mut self) -> (Numbering, u32) {
        let last = u32::try_from(self.stay.len()).unwrap_or(u32::MAX);
        self.new = Some(last);
        (self, last)
    }

    /// The number the point numbered `old` takes, if it stays.
    pub(crate) fn number(&self, old: u32) -> Option<u32> {
        let rank = u32::try_from(self.stay.binary_search(&old).ok()?).ok()?;
        Some(if self.new.is_some_and(|new| rank >= new) { rank.saturating_add(1) } else { rank })
    }

    /// The place among the points of the one numbered `old`.
    pub(crate) fn place_of(&self, old: u32) -> Option<usize> {
        self.stay.binary_search(&old).ok()
    }

    /// The number of the new point.
    pub(crate) fn new_number(&self) -> Option<u32> {
        self.new
    }

    /// How many points the shape has afterwards.
    pub(crate) fn count(&self) -> u32 {
        u32::try_from(self.stay.len()).unwrap_or(u32::MAX).saturating_add(u32::from(self.new.is_some()))
    }

    /// The points that take another number, as (before, after).
    pub(crate) fn moves(&self) -> Vec<(u32, u32)> {
        self.stay.iter().filter_map(|&old| self.number(old).filter(|to| *to != old).map(|to| (old, to))).collect()
    }

    /// What the walk of the references is told when the points `gone` go and nothing took them.
    pub(crate) fn row_map(&self, gone: &[u32]) -> Result<RowMap, Problem> {
        let kept = self.stay.iter().filter_map(|&old| Some(RowEntry { index: old, name: None, fate: Fate::Kept(self.number(old)?) }));
        let went = gone.iter().map(|&index| RowEntry { index, name: None, fate: Fate::Removed(None) });
        RowMap::new(kept.chain(went).collect())
    }
}

/// The marker of a shape whose points take the numbers of `after`: the terms of the rows that stay, renumbered; those of removed rows dropped, never mapped.
/// Each term is of the row the shape's reading found it names (`Loaded::term_rows`: the exact spelling first, and a row that spells the name in
/// another case only when none has it), the row the term's generation was taken for, so a row that spells a name in another case keeps its own term.
pub(super) fn renumbered_marker(loaded: &Loaded, after: &Numbering) -> Result<Marker, Problem> {
    let mut terms = Vec::new();
    for (term, row) in loaded.marker.terms().iter().zip(&loaded.term_rows) {
        let Some(now) = row.and_then(|index| after.number(index)) else { continue };
        let row = match &term.row {
            RowName::Number(_) => RowName::Number(now.saturating_add(1)),
            other => other.clone(),
        };
        terms.push(Term { row, generation: term.generation });
    }
    Marker::with_terms(terms)
}

/// Writes each row that `moves` and reads cells of a layer as a row of the shape's own, at the number it has now, with every cell it reads: what a row that moves
/// holds can no longer be the master's row of its number. A row that only the shape holds is whole as it is.
pub(crate) fn take_moved(doc: &mut Document, at: &ShapeRef, moves: &[(u32, u32)]) -> Result<(), Problem> {
    let mut taken: HashMap<u32, Row> = {
        let reader = Reader::new(doc);
        let given: HashSet<RowKey> = local::inherited(&reader, at).keys.into_iter().collect();
        let moving: HashSet<u32> = moves.iter().map(|&(old, _)| old).filter(|old| given.contains(&RowKey::Ix(*old))).collect();
        if moving.is_empty() {
            return Ok(());
        }
        let rows = local::current_rows(&reader, at, usize::MAX);
        rows.into_iter().filter_map(|row| row.ix.filter(|ix| moving.contains(ix)).map(|ix| (ix, row))).collect()
    };
    let mut rows = own_rows(doc, at);
    for row in &mut rows {
        if let Some(whole) = row.ix.filter(|_| !row.del).and_then(|ix| taken.remove(&ix)) {
            *row = Arc::new(whole);
        }
    }
    rows.extend(taken.into_values().map(Arc::new));
    local::put_section(doc, at, rows)
}

/// The rows the shape holds itself: none where it has no section of its own, or has deleted it.
fn own_rows(doc: &Document, at: &ShapeRef) -> Vec<Arc<Row>> {
    let key = SectionKey::new(ELEMENT, None);
    let section = doc.shape(at).and_then(|shape| shape.sheet.section(&key)).filter(|section| !section.del);
    section.map(|section| section.rows.iter().map(Arc::clone).collect()).unwrap_or_default()
}

/// No cell of the row the layers give at the number of `row` shows through it: the row holds each at its default.
fn mask(row: &mut Row, inherited: &Inherited) -> Result<(), Problem> {
    let Some(names) = row.key(ELEMENT).and_then(|key| inherited.masks.get(&key)) else { return Ok(()) };
    for name in names {
        if !row.cells.contains_key(name) {
            let cell: Cell = default_cell(ELEMENT, name.as_str()).unwrap_or_else(|| plain("0"));
            row.put_cell(name, cell).map_err(|error| Problem::failed(error.to_string()))?;
        }
    }
    Ok(())
}

/// Puts the rows of the shape at their numbers in `numbering`: the rows of the points `gone` go, a row that moves takes its number, `added` comes at the number it
/// holds, and each row the layers give behind the last point is a deleted row. [`take_moved`] has made the rows that move the shape's own.
pub(crate) fn lay_out(doc: &mut Document, at: &ShapeRef, numbering: &Numbering, gone: &[u32], added: Option<Row>) -> Result<(), Problem> {
    let inherited = local::inherited(&Reader::new(doc), at);
    let gone: HashSet<u32> = gone.iter().copied().collect();
    let count = numbering.count();
    let mut live: Vec<Arc<Row>> = Vec::new();
    let mut marks: HashMap<u32, Arc<Row>> = HashMap::new();
    for row in own_rows(doc, at) {
        match row.ix {
            Some(ix) if row.del => {
                // A mark below the last point stands where a point now is.
                if ix >= count && inherited.keys.contains(&RowKey::Ix(ix)) {
                    marks.entry(ix).or_insert(row);
                }
            }
            Some(ix) if gone.contains(&ix) => {}
            Some(ix) => match numbering.number(ix).filter(|to| *to != ix) {
                Some(to) => {
                    let mut moved = (*row).clone();
                    moved.ix = Some(to);
                    mask(&mut moved, &inherited)?;
                    live.push(Arc::new(moved));
                }
                None => live.push(row),
            },
            None => live.push(row),
        }
    }
    if let Some(mut row) = added {
        mask(&mut row, &inherited)?;
        live.push(Arc::new(row));
    }
    for key in &inherited.keys {
        if let RowKey::Ix(ix) = key
            && *ix >= count
        {
            marks.entry(*ix).or_insert_with(|| Arc::new(Row { del: true, ix: Some(*ix), ..Row::default() }));
        }
    }
    live.extend(marks.into_values());
    local::put_section(doc, at, live)
}

/// Numbers the points of the shape at `at`, on page `page`, from 0 with no gap, and what names them follows. Answers the numbering when one of them moved.
pub(crate) fn close_up(doc: &mut Document, page: u32, at: &ShapeRef, work: &mut ScanWork) -> Result<Option<Numbering>, Problem> {
    let (numbering, id) = {
        let reader = Reader::new(doc);
        let found = Numbering::of(&reader, at).filter(|numbering| !numbering.moves().is_empty());
        let (Some(numbering), Some(shape)) = (found, doc.shape(at)) else { return Ok(None) };
        (numbering, shape.id)
    };
    if !matches!(at.owner, Owner::Page(_)) {
        return Ok(None);
    }
    take_moved(doc, at, &numbering.moves())?;
    let map = numbering.row_map(&[])?;
    renumber_page(doc, page, id, &map, work)?;
    renumber_connects(doc, page, id, &map, work)?;
    lay_out(doc, at, &numbering, &[], None)?;
    Ok(Some(numbering))
}

/// Those of `shapes`, on a page, whose points leave a number out. **They are asked together**, so that the shapes of a master are listed once for all of them: a shape's points hang on
/// its own rows and its master's, and closing the gap of one changes neither for another.
fn with_gaps(doc: &Document, shapes: impl IntoIterator<Item = ShapeRef>) -> Vec<ShapeRef> {
    let reader = Reader::new(doc);
    shapes.into_iter().filter(|at| Numbering::of(&reader, at).is_some_and(|numbering| !numbering.moves().is_empty())).collect()
}

/// [`close_up`] for those of `shapes`, on page `page`, that hold points of their own, after what their master gives has changed. A shape with none has the master's numbers.
pub(crate) fn close_own<'s>(
    doc: &mut Document,
    page: u32,
    shapes: impl IntoIterator<Item = &'s ShapeRef>,
    work: &mut ScanWork,
) -> Result<(), Problem> {
    let key = SectionKey::new(ELEMENT, None);
    let holds_points = |at: &&ShapeRef| {
        let own = doc.shape(at).and_then(|shape| shape.sheet.section(&key));
        own.is_some_and(|section| !section.del && !section.rows.is_empty())
    };
    let own: Vec<ShapeRef> = shapes.into_iter().filter(holds_points).cloned().collect();
    if own.is_empty() {
        return Ok(());
    }
    for at in with_gaps(doc, own) {
        close_up(doc, page, &at, work)?;
    }
    Ok(())
}

/// Closes the gaps of a dropped shape and its members, as [`close_up`] does for a shape of a page.
pub(crate) fn close_dropped(doc: &mut Document, page: u32, at: &ShapeRef, work: &mut ScanWork) -> Result<(), Problem> {
    let mut shapes = vec![ShapeRef { owner: Owner::Page(page), path: at.path.clone() }];
    let mut next = 0_usize;
    while let Some(shape_at) = shapes.get(next).cloned() {
        next = next.saturating_add(1);
        if shape_at.path.len() < MAX_SHAPE_DEPTH {
            let children = doc.shape(&shape_at).map_or(0, |shape| shape.children.len());
            shapes.extend((0..children).map_while(|child| Some(shape_at.child(u32::try_from(child).ok()?))));
        }
    }
    for at in with_gaps(doc, shapes) {
        close_up(doc, page, &at, work)?;
    }
    Ok(())
}
