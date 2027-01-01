//! The tables of an `.odg` as they stand in an open drawing, each object shape a table was found for made the group of its cells, its rows as high as their words need; and as a save writes them,
//! the object shape again.

mod edits;
mod found;
mod frames;
mod heights;
mod widths;

pub(crate) use edits::edits;
pub(crate) use frames::set as set_frames;

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Document, MAX_SHAPE_DEPTH, Page, Shape, ShapeList, TableMark};
use diacraft_odg::table::fold::{Fold, TableObjects, Unlaid};
use diacraft_odg::table::{MAX_DRAWING_TABLE_CELLS, PageTable, group};

use super::OdgState;

/// What the open of a file's tables keeps for the saves.
#[derive(Clone, Debug, Default)]
pub(crate) struct Opened {
    /// The object shapes the tables took the places of, as the file holds them.
    pub objects: TableObjects,
    /// The shapes that laying the rows changed, as laid and as placed.
    pub unlaid: Unlaid,
    /// The heights of the tables that a save has written; a table it does not name has those it was opened with.
    pub files: heights::Files,
}

/// The placing of the tables of one drawing, in document order.
struct Placing<'a> {
    /// The tables of the page that is being looked through, by the `ID` of their object shape.
    wanted: HashMap<u32, &'a PageTable>,
    /// The `ID` the next member takes on this page.
    next: u32,
    /// The places the drawing's tables may still take.
    places_left: usize,
    objects: TableObjects,
}

/// A drawing and what it was, as a save writes them.
pub(crate) struct AsWritten {
    /// The drawing with each table's object shape again; `None` when it has no table.
    pub doc: Option<Document>,
    /// The same of the drawing as it was last read or saved.
    pub baseline: Option<Document>,
    /// What is said of tables that are no longer tables.
    pub note: Option<String>,
}

impl Placing<'_> {
    /// `shapes` with its tables placed; `None` when it holds none.
    fn list(&mut self, page: u32, shapes: &ShapeList, depth: usize) -> Option<ShapeList> {
        let mut placed: Option<ShapeList> = None;
        for (at, shape) in shapes.iter().enumerate() {
            let new = match self.wanted.remove(&shape.id) {
                Some(table) => self.table(page, table, shape),
                None if depth < MAX_SHAPE_DEPTH && !shape.children.is_empty() => {
                    self.list(page, &shape.children, depth.saturating_add(1)).map(|children| Arc::new(Shape { children, ..Shape::clone(shape) }))
                }
                None => None,
            };
            if let Some(new) = new {
                let _ = placed.get_or_insert_with(|| shapes.clone()).set(at, new);
            }
        }
        placed
    }

    /// The group for `table` in the place of `object`, when it is drawn from its cells.
    fn table(&mut self, page: u32, table: &PageTable, object: &Arc<Shape>) -> Option<Arc<Shape>> {
        let places = table.grid.rows.shown.len().checked_mul(table.grid.columns.shown.len())?;
        let left = self.places_left.checked_sub(places)?;
        let group = group(&table.grid, object, self.next)?;
        let members = u32::try_from(group.children.len()).ok()?;
        self.next = self.next.checked_add(members)?;
        self.places_left = left;
        self.objects.insert((page, object.id), Arc::clone(object));
        Some(Arc::new(group))
    }
}

/// Lays the rows of the tables of `objects` by what their words need and says which shapes that changed. A drawing whose rows cannot be laid stays as it was placed.
pub(crate) fn lay_out(doc: &mut Document, objects: &TableObjects) -> Unlaid {
    let mut tables: Vec<(u32, u32)> = objects.keys().copied().collect();
    tables.sort_unstable();
    let mut laid = doc.clone();
    if crate::draw::tables::lay_by_words(&mut laid, &tables).is_err() {
        log::warn!("the rows of the tables of a drawing were not laid by their words");
        return Unlaid::new();
    }
    let unlaid = changed_shapes(doc, &laid);
    *doc = laid;
    unlaid
}

/// The shapes of `laid` that are not those of `placed`, each with the one of `placed`. Laying adds and takes out no shape.
fn changed_shapes(placed: &Document, laid: &Document) -> Unlaid {
    let mut changed = Unlaid::new();
    for (was, now) in placed.pages.iter().zip(laid.pages.iter()).filter(|(was, now)| !Arc::ptr_eq(was, now)) {
        changed_in(now.id, (&was.shapes, &now.shapes), 0, &mut changed);
    }
    changed
}

/// Adds to `changed` the shapes of one list that are not as placed, and those of the groups among them. The cells of a table are not asked: the table is saved from its group.
fn changed_in(page: u32, (placed, laid): (&ShapeList, &ShapeList), depth: usize, changed: &mut Unlaid) {
    for (was, shape) in placed.iter().zip(laid.iter()).filter(|(was, shape)| !Arc::ptr_eq(was, shape)) {
        changed.insert((page, shape.id), (Arc::clone(shape), Arc::clone(was)));
        let table = shape.ext.get().and_then(|data| TableMark::of(&data.odf)).is_some();
        if !table && depth < MAX_SHAPE_DEPTH && !shape.children.is_empty() {
            changed_in(page, (&was.children, &shape.children), depth.saturating_add(1), changed);
        }
    }
}

/// Puts the group of its cells in the place of each object shape of `doc` that `tables` names, and says which object shapes it took. A table that is not drawn from its cells stays the object shape:
/// one past what is left for the drawing does not count.
pub(crate) fn place(doc: &mut Document, tables: &[PageTable]) -> TableObjects {
    let mut pages: HashMap<u32, HashMap<u32, &PageTable>> = HashMap::new();
    for table in tables {
        pages.entry(table.page).or_default().insert(table.shape, table);
    }
    let mut placing = Placing { wanted: HashMap::new(), next: 0, places_left: MAX_DRAWING_TABLE_CELLS, objects: TableObjects::new() };
    let mut placed: Vec<(usize, Arc<Page>)> = Vec::new();
    for (at, page) in doc.pages.iter().enumerate() {
        let Some(wanted) = pages.remove(&page.id) else { continue };
        placing.wanted = wanted;
        let Some(next) = highest(&page.shapes, 0).checked_add(1) else { continue };
        placing.next = next;
        if let Some(shapes) = placing.list(page.id, &page.shapes, 0) {
            placed.push((at, Arc::new(Page { shapes, ..Page::clone(page) })));
        }
    }
    for (at, page) in placed {
        // The place is one of the list's own, so it is there to be set.
        let _ = doc.pages.set(at, page);
    }
    placing.objects
}

/// `doc` and `baseline` with each table the object shape of its frame again, `opened` what the open kept of the file's, for a save into that file: a table that was no longer one in `baseline` was said
/// when it was written, and is not said again.
pub(crate) fn as_written(doc: &Document, baseline: Option<&Document>, opened: &Opened) -> AsWritten {
    let mut fold = Fold::new(&opened.objects).unlaid(&opened.unlaid);
    // What the drawing was comes first: what the two share is folded once, stays shared and is counted here.
    let baseline = baseline.and_then(|baseline| fold.document(baseline));
    let before = fold.made_ordinary();
    let doc = fold.document(doc);
    let ordinary = fold.made_ordinary().saturating_sub(before);
    said(doc, baseline, ordinary)
}

/// What a save into the file is given of its tables: the two drawings with each table the object shape of its frame, at the height that the save writes, and what is written into the tables.
pub(crate) fn for_save(doc: &Document, baseline: Option<&Document>, state: &OdgState) -> (AsWritten, edits::Planned) {
    let opened = state.tables();
    let mut written = as_written(doc, baseline, opened);
    let planned = edits(doc, baseline, opened);
    frames::set(&mut written, &planned.frames, state.held_pages());
    (written, planned)
}

/// [`as_written`] for a file that is written anew from the drawing: every table of `doc` that is no longer one is said, also one that `baseline` holds the same, as after a `.vsdx` was read.
pub(crate) fn as_written_anew(doc: &Document, baseline: Option<&Document>, objects: &TableObjects) -> AsWritten {
    let mut fold = Fold::new(objects);
    let doc = fold.document(doc);
    let ordinary = fold.made_ordinary();
    let baseline = baseline.and_then(|baseline| fold.document(baseline));
    said(doc, baseline, ordinary)
}

/// The two folded drawings, with the words for the `ordinary` tables.
fn said(doc: Option<Document>, baseline: Option<Document>, ordinary: usize) -> AsWritten {
    let note = (ordinary > 0).then(|| {
        crate::counted!(
            ordinary,
            "{n} table was changed by another program, and is saved as a group of shapes",
            "{n} tables were changed by another program, and are saved as groups of shapes"
        )
    });
    AsWritten { doc, baseline, note }
}

/// The highest shape `ID` among `shapes` and their members.
fn highest(shapes: &ShapeList, depth: usize) -> u32 {
    shapes.iter().fold(0, |most, shape| {
        let inside = if depth < MAX_SHAPE_DEPTH { highest(&shape.children, depth.saturating_add(1)) } else { 0 };
        most.max(shape.id).max(inside)
    })
}
