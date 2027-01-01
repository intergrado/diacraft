//! **How deep the strip of a title is, as a VSDX file says it to other programs** (of `docs/commands/containers.md`).
//!
//! The outline of a container that DiaCraft draws is made of shares of its box, the forms that an `.odg` can hold, and is made again for each size. Another program that pulls at a side of the container
//! keeps the shares, so the strip of the title would get deeper or thinner. In a VSDX file the inner edge of the strip is a length from the side that the title is on, and so is the corner of a
//! flowchart's frame above the titles of its lanes.
//!
//! * **The lengths are the file's and not the drawing's**: [`put_in`] writes them into the copy that is saved, and [`taken_out`] gives a drawing that is read its shares again, for the size it has now.
//! * Only a cell that comes back as it was is changed, and only its formula: a value stays as it is.
//! * A drawing that is as its file has it is written as it was read.

use std::sync::Arc;

use diacraft_doc::{Cell, Cells, Document, FormulaSlot, MAX_SHAPE_DEPTH, Master, Page, Section, Shape, ShapeList, Value};

use super::list_heads::word_of;
use super::untouched::is_the_same_drawing;
use crate::draw::container::swimlane::marks::lane_masters;
use crate::stencil::container::{Bars, HEADING_ROW, STYLE_ROW, Side, StyleSpec, find_style};
use crate::stencil::number_text;

/// The place of the corner's rectangle among the outline's sections, after the title's.
const CORNER: usize = 1;

/// Two lengths closer than this are the same.
const SAME: f64 = 1.0e-6;

/// Which way the cells are changed: shares into lengths, for a file, or lengths into shares, for the drawing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    Out,
    Back,
}

/// A side of the box: the cell with its extent, the cell of a point along it, the extent, and whether lengths are taken from its far end.
#[derive(Clone, Copy)]
struct Axis {
    extent: &'static str,
    point: &'static str,
    long: f64,
    is_far: bool,
}

impl Axis {
    /// `cell`, a point on the axis, changed the way `way`; `None` for one that has another form, and for one that would not come back as it was.
    fn turned(self, cell: &Cell, way: Way) -> Option<Cell> {
        let at = cell.value.as_ref()?.number().filter(|at| *at > 0.0 && *at < self.long)?;
        let share = format!("{}*{}", self.extent, number_text(at / self.long));
        let length = self.is_far.then(|| format!("{}-{}", self.extent, number_text(self.long - at)));
        let is_said = |formula: Option<&str>| match (&cell.formula, formula) {
            (FormulaSlot::Local(held), Some(formula)) => &*held.source == formula,
            (FormulaSlot::Absent, None) => true,
            _ => false,
        };
        let formula = match way {
            Way::Out if is_said(Some(&share)) => length,
            Way::Back if is_said(length.as_deref()) => Some(share),
            _ => return None,
        };
        let with = |formula: String| Cell::with_formula(&formula, cell.value.clone()).formula;
        Some(Cell { formula: formula.map_or(FormulaSlot::Absent, with), ..cell.clone() })
    }
}

/// The drawing with the strips of its titles as lengths, `None` when it has none that is a share. `file` is the drawing as its file reads, for a save into that file.
pub(crate) fn put_in(doc: &Document, file: Option<&Document>) -> Option<Document> {
    let with = changed(doc, Way::Out)?;
    (!file.is_some_and(|file| is_the_same_drawing(doc, file))).then_some(with)
}

/// The drawing with the strips of its titles as shares of the boxes again, `None` when none is a length.
pub(crate) fn taken_out(doc: &Document) -> Option<Document> {
    changed(doc, Way::Back)
}

fn changed(doc: &Document, way: Way) -> Option<Document> {
    let mut out: Option<Document> = None;
    for at in 0..doc.masters.len() {
        // A master of a flowchart's or a pool's part is in the drawing only for a part that inherits its outline: the share of the master's box would be another one of the part's.
        let is_inherited = way == Way::Back && doc.masters.get(at).is_some_and(|master| lane_masters::is_one(master));
        if let Some(shapes) = doc.masters.get(at).filter(|_| !is_inherited).and_then(|master| list_changed(&master.shapes, way, 0)) {
            let master: &mut Master = Arc::make_mut(out.get_or_insert_with(|| doc.clone()).masters.get_mut(at)?);
            master.edit_shapes(|held| *held = shapes);
        }
    }
    for at in 0..doc.pages.len() {
        if let Some(shapes) = doc.pages.get(at).and_then(|page| list_changed(&page.shapes, way, 0)) {
            let page: &mut Page = Arc::make_mut(out.get_or_insert_with(|| doc.clone()).pages.get_mut(at)?);
            page.edit_shapes(|held| *held = shapes);
        }
    }
    out
}

/// The list with the strips of its shapes, and of the shapes in its groups, changed. `None` when there is none to change.
fn list_changed(list: &ShapeList, way: Way, depth: usize) -> Option<ShapeList> {
    if depth >= MAX_SHAPE_DEPTH {
        return None;
    }
    let mut out: Option<ShapeList> = None;
    for (place, shape) in list.iter().enumerate() {
        let (sections, members) = (outline_changed(shape, way), list_changed(&shape.children, way, depth.saturating_add(1)));
        if sections.is_none() && members.is_none() {
            continue;
        }
        let shape = Arc::make_mut(out.get_or_insert_with(|| list.clone()).get_mut(place)?);
        for (at, section) in sections.into_iter().flatten() {
            *Arc::make_mut(&mut shape.sheet).sections.get_mut(at)? = Arc::new(section);
        }
        if let Some(members) = members {
            shape.edit_members(|held| *held = members);
        }
    }
    out
}

/// The sections of the outline of `shape` that change, by their place in its sheet. `None` for a shape without a strip of ours.
fn outline_changed(shape: &Shape, way: Way) -> Option<Vec<(usize, Section)>> {
    let style = word_of(&shape.sheet, STYLE_ROW).and_then(|id| find_style(id.trim())).filter(|style| style.strip || style.bars != Bars::None)?;
    let side = word_of(&shape.sheet, HEADING_ROW).and_then(|held| Value::from_text(held).number()).map_or(Side::Top, Side::from_number);
    let extent = |name: &str| shape.sheet.cell(name)?.value.as_ref()?.number().filter(|n| n.is_finite() && *n > 0.0);
    let (wide, high) = (extent("Width")?, extent("Height")?);
    let outline: Vec<(usize, &Section)> = shape
        .sheet
        .sections
        .iter()
        .enumerate()
        .filter(|(_, section)| section.name.as_str() == "Geometry")
        .map(|(at, section)| (at, &**section))
        .collect();
    let across = Axis { extent: "Width", point: "X", long: wide, is_far: side == Side::Right };
    let up = Axis { extent: "Height", point: "Y", long: high, is_far: side == Side::Top };
    let (deep, other) = if side.is_vertical() { (across, up) } else { (up, across) };
    let edge = inner_edge(style, side, &outline)?.get(deep.point)?.clone();
    // One that does not turn is of another make: the outline stays.
    deep.turned(&edge, way)?;
    let is_the_edge = |cell: &Cell| {
        let at = |cell: &Cell| cell.value.as_ref().and_then(Value::number);
        cell.formula == edge.formula && at(cell).zip(at(&edge)).is_some_and(|(a, b)| (a - b).abs() <= SAME)
    };
    let mut out = Vec::new();
    for (n, (at, section)) in outline.iter().enumerate() {
        // (Where the frame has none, the box stands in its place, which has no point between two sides.)
        let is_corner = n == CORNER && style.bars == Bars::StripAndCorner;
        let mut with = Section::clone(section);
        let mut is_changed = false;
        for row in with.rows.iter_mut() {
            let mut turned = Vec::new();
            if let Some(cell) = row.cells.get(deep.point).filter(|cell| is_corner || is_the_edge(cell)) {
                turned.extend(deep.turned(cell, way).map(|cell| (deep.point, cell)));
            }
            if is_corner && let Some(cell) = row.cells.get(other.point) {
                // The corner lies at the end of the side that it is nearer to.
                let is_far = cell.value.as_ref().and_then(Value::number).is_some_and(|at| at > other.long / 2.0);
                turned.extend(Axis { is_far, ..other }.turned(cell, way).map(|cell| (other.point, cell)));
            }
            is_changed |= !turned.is_empty();
            // (A cell in the place of the one of its name: no other moves.)
            for (name, cell) in turned {
                Arc::make_mut(row).cells.put(name, cell);
            }
        }
        if is_changed {
            out.push((*at, with));
        }
    }
    Some(out)
}

/// The cells of a point on the inner edge of the strip: a corner of the heading's bar, which is the first section, or the first end of the line under the heading, which is the last.
fn inner_edge<'s>(style: &StyleSpec, side: Side, outline: &[(usize, &'s Section)]) -> Option<&'s Cells> {
    let (section, row) = if style.bars == Bars::None {
        (outline.last()?.1, 0)
    } else {
        let row = match side {
            Side::Top | Side::Right => 0,
            Side::Left => 1,
            Side::Bottom => 2,
        };
        (outline.first()?.1, row)
    };
    Some(&section.rows.get(row)?.cells)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/across/title_strips/tests.rs"]
mod tests;
