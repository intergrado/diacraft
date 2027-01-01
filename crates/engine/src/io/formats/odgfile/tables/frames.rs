//! The height of each table's frame in the two drawings that a save gives the writer: in the drawing that is saved the height the file is to have, and in the drawing it was read or saved as the height
//! the file has, so that the writer writes a height only where the two differ. The top left corner keeps its place.
//!
//! The writer compares what it is given with the object shape the last save gave it, or that the read of the file made: a table that nothing was done to is given that very shape, and the frame of a
//! changed one takes its values where the two are the same. That shape is measured in the group as it was then, and opening fits a group again to a table it raised: it is taken only where its top left
//! corner is the table's.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, MAX_SHAPE_DEPTH, Page, RowKey, SectionKey, Shape, ShapeList, Sheet, Value};

use super::AsWritten;

/// A value this near to the file's is the file's, in drawing units: what working a frame out again leaves of rounding.
const NEAR: f64 = 1e-7;

/// Two heights this near are one.
const SAME: f64 = 1e-12;

/// The height of one table's frame for the two drawings, in drawing units.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Frame {
    /// What the saved file is to have.
    pub written: f64,
    /// What the file holds now; `None` for a table that is not in it.
    pub held: Option<f64>,
    /// The table is as the drawing was read or saved.
    pub unchanged: bool,
}

/// The frames of the tables of a drawing, by page `ID` and the `ID` of the table's object shape.
pub(crate) type Frames = HashMap<(u32, u32), Frame>;

/// The frames of each page, by the `ID` of the object shape.
type ByPage = HashMap<u32, HashMap<u32, Frame>>;

/// What is made of one table's object shape: its page's `ID`, the shape and its frame.
type Make<'a> = dyn FnMut(u32, &Arc<Shape>, Frame) -> Option<Arc<Shape>> + 'a;

/// Gives the object shapes of the two drawings of `written` the heights of `frames`, each drawing in one pass over its pages. `given` is the pages that the file's writer holds, the newest of a page first.
pub(crate) fn set(written: &mut AsWritten, frames: &Frames, given: &[Arc<Page>]) {
    let mut pages = ByPage::new();
    for (&(page, shape), &frame) in frames {
        pages.entry(page).or_default().insert(shape, frame);
    }
    let last = last_given(given, &pages);
    // What the file holds comes first: the drawing that is saved takes its very values where the two are the same.
    let mut held: HashMap<(u32, u32), Arc<Shape>> = HashMap::new();
    if let Some(baseline) = written.baseline.as_mut() {
        change(baseline, &pages, &mut |page, shape, frame| {
            let key = (page, shape.id);
            if let Some(last) = last.get(&key).filter(|last| frame.unchanged && same_corner(last, shape)) {
                return other(shape, last);
            }
            let new = at_height(shape, frame.held?).map(Arc::new);
            held.insert(key, Arc::clone(new.as_ref().unwrap_or(shape)));
            new
        });
    }
    if let Some(doc) = written.doc.as_mut() {
        change(doc, &pages, &mut |page, shape, frame| {
            let key = (page, shape.id);
            let last = last.get(&key);
            if let Some(last) = last.filter(|last| frame.unchanged && same_corner(last, shape)) {
                return other(shape, last);
            }
            let made = at_height(shape, frame.written);
            let Some(held) = last.or_else(|| held.get(&key)) else { return made.map(Arc::new) };
            let mut new = made.unwrap_or_else(|| Shape::clone(shape));
            snap(&mut new, held);
            (new != **shape).then(|| Arc::new(new))
        });
    }
}

/// The object shape of each table of `frames` among the pages the writer holds.
fn last_given(given: &[Arc<Page>], frames: &ByPage) -> HashMap<(u32, u32), Arc<Shape>> {
    let mut last = HashMap::new();
    for page in given {
        let Some(wanted) = frames.get(&page.id) else { continue };
        let _ = changed(
            &page.shapes,
            (page.id, wanted),
            &mut |page, shape, _| {
                // An object shape has no members, and the first page of an `ID` is the newest.
                if shape.children.is_empty() {
                    last.entry((page, shape.id)).or_insert_with(|| Arc::clone(shape));
                }
                None
            },
            0,
        );
    }
    last
}

/// Where the top left corner of the frame of `shape` is, in the group around it. A change of height leaves it there.
fn corner(shape: &Shape) -> Option<(f64, f64)> {
    let above = number(shape, "Height")? - number(shape, "LocPinY")?;
    let flip = if number(shape, "FlipY").is_none_or(|flip| flip == 0.0) { 1.0 } else { -1.0 };
    let (sin, cos) = number(shape, "Angle").unwrap_or(0.0).sin_cos();
    Some((number(shape, "PinX")? - sin * above * flip, number(shape, "PinY")? + cos * above * flip))
}

/// Whether the frames of `a` and `b` have their top left corners in one place.
fn same_corner(a: &Shape, b: &Shape) -> bool {
    corner(a).zip(corner(b)).is_some_and(|((x, y), (to_x, to_y))| (x - to_x).abs() <= NEAR && (y - to_y).abs() <= NEAR)
}

/// `last` in the place of `shape`; `None` when the two are the same.
fn other(shape: &Arc<Shape>, last: &Arc<Shape>) -> Option<Arc<Shape>> {
    (!Arc::ptr_eq(shape, last) && **shape != **last).then(|| Arc::clone(last))
}

/// Puts what `make` makes of each shape of `doc` that `pages` names in its place.
fn change(doc: &mut Document, pages: &ByPage, make: &mut Make<'_>) {
    let mut made: Vec<(usize, Arc<Page>)> = Vec::new();
    for (at, page) in doc.pages.iter().enumerate() {
        let Some(wanted) = pages.get(&page.id) else { continue };
        if let Some(shapes) = changed(&page.shapes, (page.id, wanted), make, 0) {
            made.push((at, Arc::new(Page { shapes, ..Page::clone(page) })));
        }
    }
    for (at, page) in made {
        // The place is one of the list's own, so it is there to be set.
        let _ = doc.pages.set(at, page);
    }
}

/// `shapes` with what `make` makes of the shapes of `wanted` among them and their members; `None` when all stay as they are.
fn changed(shapes: &ShapeList, (page, wanted): (u32, &HashMap<u32, Frame>), make: &mut Make<'_>, depth: usize) -> Option<ShapeList> {
    let mut out: Option<ShapeList> = None;
    for (at, shape) in shapes.iter().enumerate() {
        let made = match wanted.get(&shape.id) {
            Some(&frame) => make(page, shape, frame),
            None if depth < MAX_SHAPE_DEPTH && !shape.children.is_empty() => {
                let children = changed(&shape.children, (page, wanted), make, depth.saturating_add(1));
                children.map(|children| Arc::new(Shape { children, ..Shape::clone(shape) }))
            }
            None => None,
        };
        if let Some(made) = made {
            let _ = out.get_or_insert_with(|| shapes.clone()).set(at, made);
        }
    }
    out
}

fn number(shape: &Shape, name: &str) -> Option<f64> {
    shape.sheet.cell(name).and_then(|cell| cell.value.as_ref()?.number())
}

/// `cell` holding `number` in full: a value rounded here would be written as a place or a height that the file does not have. Its unit and its formula stay, so that a save of what was just saved writes them again;
/// a cell that holds the number already stays as it is.
fn holding(cell: Option<&Cell>, number: f64) -> Cell {
    let mut cell = cell.cloned().unwrap_or_default();
    if cell.value.as_ref().and_then(Value::number).is_none_or(|old| (old - number).abs() > SAME) {
        cell.value = Some(Value::from_number(number).unwrap_or_else(|| Value::from_text("0")));
    }
    cell
}

/// The frame `shape` `total` high, its top left corner where it was; `None` when it is that high or has no height to work from.
fn at_height(shape: &Shape, total: f64) -> Option<Shape> {
    let (old, loc) = (number(shape, "Height")?, number(shape, "LocPinY")?);
    if old <= 0.0 || (old - total).abs() <= SAME {
        return None;
    }
    let mut out = shape.clone();
    let sheet = Arc::make_mut(&mut out.sheet);
    for (name, value) in crate::draw::tables::frame_of(shape, old, total) {
        sheet.cells.put(name, holding(shape.sheet.cell(name), value));
    }
    // A pin in the middle follows the height by itself; its value is written here too.
    sheet.cells.put("LocPinY", holding(shape.sheet.cell("LocPinY"), loc / old * total));
    scale_points(sheet, total / old);
    Some(out)
}

/// Gives each number of `shape`'s frame that is as near as rounding to the number of `held` that very number. The cell is else the shape's own: its formula and its unit are what the
/// drawing holds now.
fn snap(shape: &mut Shape, held: &Shape) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    let taking = |mine: Option<&Cell>, held: &Cell| {
        let number = |cell: &Cell| cell.value.as_ref().and_then(Value::number);
        let mine = mine.filter(|mine| number(mine).zip(number(held)).is_some_and(|(a, b)| (a - b).abs() <= NEAR))?;
        Some(Cell { value: held.value.clone(), ..mine.clone() })
    };
    for name in ["PinX", "PinY", "Height", "LocPinY"] {
        if let Some(cell) = held.sheet.cell(name).and_then(|cell| taking(sheet.cell(name), cell)) {
            sheet.cells.put(name, cell);
        }
    }
    // The rows are those of one frame, in one order.
    for ((row, cell), (of, mine)) in points(&held.sheet).into_iter().zip(points(sheet)) {
        if row == of
            && let Some(cell) = taking(Some(&mine), &cell)
        {
            // The row is there, so the write finds it.
            let _ = sheet.set_cell(&CellAddr::in_row("Connection", None, row, "Y"), cell);
        }
    }
}

/// The height of each connection point of a sheet, by its row.
fn points(sheet: &Sheet) -> Vec<(RowKey, Cell)> {
    let Some(section) = sheet.section(&SectionKey::new("Connection", None)) else { return Vec::new() };
    section.rows.iter().filter_map(|row| Some((row.key("Connection")?, row.cells.get("Y")?.clone()))).collect()
}

/// Puts the frame's connection points at the same share of the new height.
fn scale_points(sheet: &mut Sheet, scale: f64) {
    for (row, cell) in points(sheet) {
        let Some(y) = cell.value.as_ref().and_then(Value::number) else { continue };
        // The row is there, so the write finds it.
        let _ = sheet.set_cell(&CellAddr::in_row("Connection", None, row, "Y"), holding(Some(&cell), y * scale));
    }
}
