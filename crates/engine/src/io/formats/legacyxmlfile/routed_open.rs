//! **The paths of the connectors that the file holds none of** (`docs/commands/file.md`). Programs other than the format's own write connectors that have a begin, an end and a `Geom` with no row, or no
//! `Geom` at all. Nothing of such a connector would be drawn, and the reference application routes it when it opens the file. So each is routed here, as an import routes one of its kind between these ends.
//!
//! **One that is glued to nothing and is level or upright is the straight line between its ends**, and not the step that a new one takes between two free places: what the file draws is a line.
//!
//! **Only the rows of its path and the place of its words are taken** from a copy of the drawing that is routed: its ends, its line, its arrowheads, its layer and every other cell stay as the file has them. **None stays invisible**: one that the
//! routing makes no route for, or that is past `most`, or that comes after the steps of the evaluator are spent, gets the straight line from its begin to its end. **The open is no edit**: the path is part of the drawing as it is read, with
//! nothing to undo.
//!
//! **Cost**: one walk of the shapes for a drawing with no such connector. Else one routing of each page that has them, within the steps and the memory that the working out of the pages has left.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellName, Document, MAX_SHAPE_DEPTH, Owner, Section, ShapeList, ShapeRef, SheetRef, Value};
use diacraft_vdx::Error;

use crate::calc_index::{InUse, KeptIndex};
use crate::draw::connector_split::is_connector;
use crate::draw::{self, Reader};
use crate::drawiofile::room::Room;

/// The section a path is in.
const PATH: &str = "Geometry";

/// The cells that place the words of a connector.
const WORDS: [&str; 4] = ["TxtPinX", "TxtPinY", "TxtLocPinX", "TxtLocPinY"];

/// The most `Geometry` sections of a connector, and rows of one of them, that are looked through for a row that draws: a connector with more is held to have a path, which a connector with none does not come near. The most read of one connector is
/// their product, whatever a master gives it.
const MAX_LOOKED: usize = 16;

/// Two ends less than this apart across the page or up and down, in drawing units, are level or upright.
const IN_LINE: f64 = 1.0e-6;

/// A connector to give a path: its page, its `ID` and where it is.
struct Pathless {
    page: u32,
    id: u32,
    at: ShapeRef,
}

/// Gives a path to each connector of the pages of `doc` that has none, the first `most` of them routed, within `steps` of the evaluator and the `memory` of the read.
pub(super) fn route(doc: &mut Document, memory: u64, mut steps: u64, most: usize) -> Result<(), Error> {
    let found = pathless(doc);
    if found.is_empty() {
        return Ok(());
    }
    let room = Room::new(doc, memory).ok_or(Error::NoRoom)?;
    // The commits of many pages do not each walk the whole drawing for the cells that read across pages.
    let kept = KeptIndex::default();
    let _index = InUse::enter(&kept);
    room.enter(|| {
        let mut left = most;
        for of_page in found.chunk_by(|a, b| a.page == b.page) {
            let tried = of_page.len().min(left);
            left = left.saturating_sub(tried);
            give_paths(doc, of_page, tried, &mut steps);
        }
    });
    // The routes have only to fit beside what is read, as the model: what the routing held of its own is let go.
    Room::new(doc, memory).map(|_| ()).ok_or(Error::NoRoom)
}

/// Gives the connectors of one page, `of_page`, their paths, the first `tried` of them routed, taking the steps of the routing off `steps`.
fn give_paths(doc: &mut Document, of_page: &[Pathless], tried: usize, steps: &mut u64) {
    let Some(page) = of_page.first().map(|one| one.page) else { return };
    let mut drawn = doc.clone();
    if tried > 0 && *steps > 0 {
        let ids = routed(doc, page, of_page.get(..tried).unwrap_or(of_page));
        // A page that the engine will not route is as it was: its connectors get the straight line.
        let _ = draw::route_imported(&mut drawn, page, &ids, &HashMap::new(), steps);
    }
    let straight: Vec<&ShapeRef> = {
        let reader = Reader::new(&drawn);
        of_page.iter().map(|one| &one.at).filter(|at| !has_path_or_is_hidden(&reader, at)).collect()
    };
    for at in straight {
        // A connector whose ends or frame are no numbers gets none: no line can be drawn to nowhere.
        let _ = draw::draw_straight(&mut drawn, page, at);
    }
    for one in of_page {
        take(doc, &drawn, page, &one.at);
    }
}

/// The `ID`s of those of the connectors `tried` of page `page` that are routed: all but the loose ones whose ends are level or upright, which are straight.
fn routed(doc: &Document, page: u32, tried: &[Pathless]) -> Vec<u32> {
    let glued: HashSet<u32> = doc.page(page).into_iter().flat_map(|page| page.connects.iter().map(|row| row.from_sheet)).collect();
    let reader = Reader::new(doc);
    let is_in_line = |one: &Pathless| {
        let sheet = SheetRef::Shape(one.at.clone());
        [("BeginX", "EndX"), ("BeginY", "EndY")]
            .iter()
            .any(|(begin, end)| (reader.number(&sheet, begin) - reader.number(&sheet, end)).abs() < IN_LINE)
    };
    tried.iter().filter(|one| glued.contains(&one.id) || !is_in_line(one)).map(|one| one.id).collect()
}

/// The connectors of the pages that have a begin, an end and no path, page by page in document order.
fn pathless(doc: &Document) -> Vec<Pathless> {
    let reader = Reader::new(doc);
    let mut found = Vec::new();
    for page in &doc.pages {
        // The list being walked and the place of the next shape in it, one frame for each level.
        let mut stack: Vec<(&ShapeList, usize)> = vec![(&page.shapes, 0)];
        let mut path: Vec<u32> = Vec::new();
        while let Some(frame) = stack.last_mut() {
            let (list, place) = *frame;
            let Some(shape) = list.get(place) else {
                stack.pop();
                continue;
            };
            frame.1 = place.saturating_add(1);
            let depth = stack.len();
            path.truncate(depth.saturating_sub(1));
            path.push(u32::try_from(place).unwrap_or(u32::MAX));
            if shape.del {
                continue;
            }
            let at = ShapeRef { owner: Owner::Page(page.id), path: path.clone() };
            if lacks_path(&reader, &at) {
                found.push(Pathless { page: page.id, id: shape.id, at });
            }
            if depth < MAX_SHAPE_DEPTH && !shape.children.is_empty() {
                stack.push((&shape.children, 0));
            }
        }
    }
    found
}

/// Whether the shape at `at` is a connector that has a begin and an end and no path.
fn lacks_path(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    let sheet = SheetRef::Shape(at.clone());
    // A connector has the flag 2 in its `ObjType`, and not 4.
    reader.is_one_d(&sheet) && is_connector(reader, &sheet) && !has_path_or_is_hidden(reader, at)
}

/// Whether the shape at `at` keeps what it draws: a `Geometry` section has a row that draws, its own or one it takes from its master, or one with no row says `NoLine` or `NoShow`, so that it was hidden on purpose.
fn has_path_or_is_hidden(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    let sheet = SheetRef::Shape(at.clone());
    let resolver = reader.resolver();
    let Some(Ok(sections)) = resolver.effective_sections_within(&sheet, PATH, MAX_LOOKED) else { return true };
    sections.iter().any(|key| match resolver.effective_rows_within(&sheet, key, MAX_LOOKED) {
        Some(Ok(rows)) if rows.is_empty() => {
            ["NoLine", "NoShow"].iter().any(|flag| reader.addr_number(&sheet, &CellAddr::in_section(PATH, key.ix, flag)) != 0.0)
        }
        Some(Ok(rows)) => rows.iter().any(|row| row.row_type.as_deref().is_some_and(|kind| !matches!(kind, "MoveTo" | "RelMoveTo"))),
        Some(Err(_)) | None => true,
    })
}

/// Gives the connector at `at` the path and the place of its words that the copy `drawn` has for it. **The path is a line and no area**: it has `NoFill` 1, whatever the shape or its style says, so that a shape with a fill is not filled and other
/// programs show its arrowheads.
fn take(doc: &mut Document, drawn: &Document, page: u32, at: &ShapeRef) {
    let Some(from) = drawn.shape(at) else { return };
    let Some(held) = from.sheet.sections.iter().find(|section| section.name.as_str() == PATH && section.ix == Some(0)) else { return };
    if !held.rows.iter().any(|row| !row.del) {
        return;
    }
    let mut section = Section::clone(held);
    section.del = false;
    if section.put_cell(&CellName::new("NoFill"), Cell::constant(Value::from_text("1"))).is_err() {
        return;
    }
    let Some(to) = draw::shape_mut(doc, page, &at.path) else { return };
    let mut counted = to.counted_sheet();
    let section = Arc::new(section);
    match counted.sheet.sections.iter_mut().find(|slot| slot.name.as_str() == PATH && slot.ix == Some(0)) {
        Some(slot) => *slot = section,
        None => {
            counted.insert_geometry_section(0, section);
        }
    }
    for name in WORDS {
        if let Some(cell) = from.sheet.cells.get(name) {
            // A cell that the shape has no room for keeps what it holds.
            let _ = counted.set_cell(&CellAddr::direct(name), cell.clone());
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/legacyxmlfile/routed_open/tests.rs"]
mod tests;
