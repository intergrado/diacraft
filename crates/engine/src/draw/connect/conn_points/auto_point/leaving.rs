//! The points that glue made go with their last end, in the step of the edit that takes it off.
//!
//! [`leave`] runs after every edit, whatever command made it, and costs one look at each page whose glue the edit left as it was. A point goes when an end held it before the edit, nothing holds
//! it now, its row is the shape's own and says that glue made it (`AutoGen` 1), and no formula of the page names it. The points after it move up and what names them follows, as when a person
//! deletes a row (`sheet.delete_row`, `conn_points::numbers`); the section stays, with no row if none is left.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{CellName, Document, Row, RowKey, Section, SectionKey, ShapeRef, SheetRef, Source, Value, section_class};

use super::super::layout::close_gaps;
use super::super::local::{self, ELEMENT};
use super::super::numbers::{Numbering, lay_out, take_moved};
use super::is_made_by_glue;
use crate::draw::conn_refs::{Fate, NamedRows, RowEntry, RowMap, ScanWork, index_of, renumber_connects, renumber_page, rows_named};
use crate::draw::{Problem, Reader, page_index, shape_mut};

/// The points of one shape that go.
struct Leaving {
    id: u32,
    at: ShapeRef,
    /// The numbers of the points that go, in rising order.
    gone: Vec<u32>,
    /// Every connection point of the shape: its number, and its name in a section whose rows have names.
    rows: Vec<(u32, Option<Arc<str>>)>,
}

impl Leaving {
    /// The points of shape `id` of page `page` that go, of those in `free`, which the edit took the last end off. `None` when none does.
    fn of(reader: &Reader<'_>, page: u32, id: u32, free: &BTreeSet<u32>) -> Option<Leaving> {
        let at = page_index::find_shape(reader.doc(), page, id)?;
        let key = SectionKey::new(ELEMENT, None);
        let own = reader.doc().shape(&at)?.sheet.section(&key).filter(|section| !section.del)?;
        let keys = reader.resolver().effective_row_keys(&SheetRef::Shape(at.clone()), &key)?;
        let numbered = keys.iter().enumerate().filter_map(|(place, row)| Some((number_of(&row.key, place)?, &row.key)));
        // A numbered point of the shape's own may stand at a number the master gives, so the master's own made points are told by where they stand.
        let by_name = keys.iter().any(|row| matches!(row.key, RowKey::Name(_)));
        let given: HashSet<RowKey> = local::inherited(reader, &at).keys.into_iter().collect();
        let masters = made_by_the_layers(reader, &at);
        let (mut gone, mut rows, mut after) = (Vec::new(), Vec::new(), false);
        for (number, key) in numbered {
            if by_name && given.contains(key) {
                after |= !gone.is_empty();
            } else if free.contains(&number) && own.row(key).is_some_and(|row| !row.del && is_made_by_glue(row) && !masters.contains(&spot(row))) {
                gone.push(number);
            }
            rows.push((number, if let RowKey::Name(name) = key { Some(Arc::clone(name)) } else { None }));
        }
        // The named rows of a master keep their places, so none that stands before one of them goes.
        (!gone.is_empty() && !after && gone.is_sorted()).then_some(Leaving { id, at, gone, rows })
    }

    /// Keeps the points that formulas name.
    fn spare(&mut self, named: &NamedRows) {
        let by_name = |(number, name): &(u32, Option<Arc<str>>)| {
            name.as_ref().is_some_and(|name| named.names.contains(&name.to_ascii_lowercase())).then_some(*number)
        };
        let spared: HashSet<u32> = if named.names.is_empty() { HashSet::new() } else { self.rows.iter().filter_map(by_name).collect() };
        self.gone.retain(|number| !named.numbers.contains(number) && !spared.contains(number));
    }

    fn goes(&self, number: u32) -> bool {
        self.gone.binary_search(&number).is_ok()
    }

    /// Whether a point that stays stands after one that goes, and so takes another number.
    fn moves_any(&self) -> bool {
        self.gone.first().is_some_and(|first| self.rows.iter().any(|(number, _)| number > first && !self.goes(*number)))
    }

    /// Takes the points out of the shape and closes the numbers up, with every reference to a point that takes another number.
    fn take_out(&self, doc: &mut Document, page: u32, work: &mut ScanWork) -> Result<(), Problem> {
        let numbering = Numbering::of(&Reader::new(doc), &self.at);
        if let Some(numbering) = numbering {
            return self.take_out_numbered(doc, page, &numbering.without(&self.gone), work);
        }
        if self.moves_any() {
            let entry = |(index, name): &(u32, Option<Arc<str>>)| RowEntry {
                index: *index,
                name: name.as_ref().map(|name| name.to_string()),
                fate: close_gaps(&self.gone, *index).map_or(Fate::Removed(None), Fate::Kept),
            };
            let map = RowMap::new(self.rows.iter().map(entry).collect())?;
            renumber_page(doc, page, self.id, &map, work)?;
            renumber_connects(doc, page, self.id, &map, work)?;
        }
        let shape = shape_mut(doc, page, &self.at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
        let counted = shape.counted_sheet();
        let sections = &mut counted.sheet.sections;
        let place = sections.iter().position(|section| section.name.as_str() == ELEMENT && section.ix.is_none());
        let held = place.and_then(|place| sections.get_mut(place)).ok_or_else(|| Problem::failed("the shape went away"))?;
        self.close_up(Arc::make_mut(held));
        Ok(())
    }

    /// [`Leaving::take_out`] for points that are numbered: a row of the master's that moves up is the shape's own from here.
    fn take_out_numbered(&self, doc: &mut Document, page: u32, numbering: &Numbering, work: &mut ScanWork) -> Result<(), Problem> {
        let moves = numbering.moves();
        take_moved(doc, &self.at, &moves)?;
        if !moves.is_empty() {
            let map = numbering.row_map(&self.gone)?;
            renumber_page(doc, page, self.id, &map, work)?;
            renumber_connects(doc, page, self.id, &map, work)?;
        }
        lay_out(doc, &self.at, numbering, &self.gone, None)
    }

    /// Takes the rows of the points out of the shape's own `section`, and numbers those after them again.
    fn close_up(&self, section: &mut Section) {
        let named: HashMap<&str, u32> = self.rows.iter().filter_map(|(number, name)| Some((name.as_deref()?, *number))).collect();
        let number = |key: Option<RowKey>| match key? {
            RowKey::Ix(ix) => Some(ix),
            RowKey::Name(name) => named.get(name.as_ref()).copied(),
        };
        let goes = |row: &diacraft_doc::Row| !row.del && number(row.key(ELEMENT)).is_some_and(|number| self.goes(number));
        let places: Vec<usize> = section.rows.iter().enumerate().filter(|(_, row)| goes(row)).map(|(place, _)| place).collect();
        section.remove_rows(&places);
        for row in section.rows.iter_mut() {
            if let Some(RowKey::Ix(ix)) = row.key(ELEMENT)
                && let Some(to) = close_gaps(&self.gone, ix).filter(|to| *to != ix)
            {
                Arc::make_mut(row).ix = Some(to);
            }
        }
    }
}

/// Where a point's row puts it: the formula, or the number, of its `X` and of its `Y`.
fn spot(row: &Row) -> [Option<String>; 2] {
    ["X", "Y"].map(|name| {
        let cell = row.cells.get(&CellName::new(name))?;
        let formula = cell.formula.text().map(str::to_owned);
        formula.or_else(|| cell.value.as_ref().and_then(Value::number).map(|number| number.to_string()))
    })
}

/// Where the points stand that the layers under the shape give as made by glue.
fn made_by_the_layers(reader: &Reader<'_>, at: &ShapeRef) -> HashSet<[Option<String>; 2]> {
    let key = SectionKey::new(ELEMENT, None);
    let layers = reader.resolver().lookup_layers(&SheetRef::Shape(at.clone()), section_class(ELEMENT)).unwrap_or_default();
    let under = layers.into_iter().filter(|(source, _)| !matches!(source, Source::Local));
    let sections = under.filter_map(|(_, layer)| layer.section(&key).filter(|section| !section.del));
    sections.flat_map(|section| section.rows.iter().filter(|row| !row.del && is_made_by_glue(row)).map(|row| spot(row))).collect()
}

/// The number that `Connections.X<number + 1>` and the glue of an end name the row `key` by, the row at `place` of its section.
fn number_of(key: &RowKey, place: usize) -> Option<u32> {
    match key {
        RowKey::Ix(ix) => Some(*ix),
        RowKey::Name(_) => u32::try_from(place).ok(),
    }
}

/// The connection points of page `page` that something is glued to: the `ID` of the shape and the number of the point.
fn held(doc: &Document, page: u32) -> BTreeSet<(u32, u32)> {
    doc.page(page).map_or_else(BTreeSet::new, |on| on.connects.iter().filter_map(|c| Some((c.to_sheet, index_of(c.to_part?)?))).collect())
}

/// The points that the edit which made `doc` of `before` took the last end off, by page and shape.
fn let_go(doc: &Document, before: &Document) -> Vec<(u32, BTreeMap<u32, BTreeSet<u32>>)> {
    let mut out = Vec::new();
    for page in doc.pages.iter() {
        let Some(was) = before.page(page.id) else { continue };
        let same = match (page.connects.shared_list(), was.connects.shared_list()) {
            (Some(now), Some(then)) => Arc::ptr_eq(now, then),
            (_, then) => then.is_none(),
        };
        if same {
            continue;
        }
        let mut free: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();
        for (shape, number) in held(before, page.id).difference(&held(doc, page.id)) {
            free.entry(*shape).or_default().insert(*number);
        }
        if !free.is_empty() {
            out.push((page.id, free));
        }
    }
    out
}

/// Takes away the points that glue made and that the edit which made `doc` of `before` took the last end off, in the step of that edit.
pub(crate) fn leave(doc: &mut Document, before: &Document) {
    let mut work = ScanWork::new();
    for (page, free) in let_go(doc, before) {
        let mut going: Vec<Leaving> = {
            let reader = Reader::new(doc);
            free.iter().filter_map(|(id, numbers)| Leaving::of(&reader, page, *id, numbers)).collect()
        };
        if going.is_empty() {
            continue;
        }
        // A page with more formulas than a call looks through keeps its points: what names them is not known, and the edit itself is right without this.
        let Ok(named) = rows_named(doc, page, &mut work) else { return };
        for shape in &mut going {
            if let Some(named) = named.get(&shape.id) {
                shape.spare(named);
            }
        }
        for shape in going.iter().filter(|shape| !shape.gone.is_empty()) {
            // Made on a copy, which shares all it does not change, so that a shape whose references cannot be written again keeps its points whole.
            let mut next = doc.clone();
            if shape.take_out(&mut next, page, &mut work).is_ok() {
                *doc = next;
            }
        }
    }
}
