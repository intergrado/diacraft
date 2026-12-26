//! What an edit changed that the marks of the flowcharts with lanes follow.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cell, Document, FormulaSlot, Page, Section, Shape};

use crate::stencil::swimlane::{FLOWCHART_STYLE_ROW, FRAME_MARGIN_ROW, LANE_MARGIN_ROW, LANES, PHASE, PHASES, ROLE_ROW};

/// What an edit changed on one page.
#[derive(Default)]
pub(super) struct Changed {
    /// The parts whose rows, members or turn of the title are others than they were, and those that were made.
    pub(super) parts: Vec<u32>,
    /// The parts that were made.
    pub(super) made: HashSet<u32>,
    /// The margin that a frame and a phase had before the edit, in drawing units: of the parts of the page when the margin of a frame changed, and empty otherwise.
    margins: HashMap<u32, f64>,
    /// The frames that were given another style.
    pub(super) restyled: HashSet<u32>,
}

impl Changed {
    /// The change that made the parts `parts`.
    pub(super) fn of_new(parts: &[u32]) -> Changed {
        Changed { parts: parts.to_vec(), made: parts.iter().copied().collect(), ..Changed::default() }
    }

    /// Whether the phase `phase` follows the margin of its frame `frame`: it was made by the edit, or it had the margin the frame had before the edit changed that.
    pub(super) fn follows_margin(&self, frame: u32, phase: u32) -> bool {
        self.made.contains(&phase)
            || matches!((self.margins.get(&frame), self.margins.get(&phase)), (Some(frame), Some(phase)) if (frame - phase).abs() < 1.0e-6)
    }
}

/// The pages of `doc` where the edit that began with `before` changed a part of a flowchart with lanes, or the members of a list, and what it changed there. A page the edit did not touch is passed
/// by its shared allocation, and so is each chunk of a page's shapes.
pub(super) fn pages(doc: &Document, before: &Document) -> Vec<(u32, Changed)> {
    let mut out = Vec::new();
    let mut masters: Option<HashSet<u32>> = None;
    for page in doc.pages.iter() {
        let was = before.pages.iter().find(|p| p.id == page.id);
        if was.is_some_and(|was| Arc::ptr_eq(was, page)) {
            continue;
        }
        let masters = masters.get_or_insert_with(|| masters_of_parts(doc));
        let changed = on_page(page, was.map(Arc::as_ref), masters);
        if !changed.parts.is_empty() {
            out.push((page.id, changed));
        }
    }
    out
}

/// The masters whose shape is a part of a structure: an instance of one is a part too.
pub(super) fn masters_of_parts(doc: &Document) -> HashSet<u32> {
    doc.masters.iter().filter(|m| m.shapes.iter().any(|shape| role_of(shape).is_some())).map(|m| m.id).collect()
}

/// Whether the shape says it is a part of a structure that DiaCraft made, itself or by its master, one of `masters`.
pub(super) fn is_part(shape: &Shape, masters: &HashSet<u32>) -> bool {
    role_of(shape).is_some() || shape.master.is_some_and(|master| masters.contains(&master))
}

fn on_page(page: &Page, was: Option<&Page>, masters: &HashSet<u32>) -> Changed {
    let (now, then) = (page.shapes.chunk_arcs(), was.map_or(&[][..], |was| was.shapes.chunk_arcs()));
    let shared: HashSet<*const Vec<Arc<Shape>>> = then.iter().map(Arc::as_ptr).collect();
    let kept: HashSet<*const Vec<Arc<Shape>>> = now.iter().map(Arc::as_ptr).filter(|chunk| shared.contains(chunk)).collect();
    let mut old: HashMap<u32, &Arc<Shape>> = HashMap::new();
    for shape in then.iter().filter(|chunk| !kept.contains(&Arc::as_ptr(chunk))).flat_map(|chunk| chunk.iter()) {
        old.entry(shape.id).or_insert(shape);
    }
    let mut out = Changed::default();
    let mut margin_changed = false;
    for shape in now.iter().filter(|chunk| !kept.contains(&Arc::as_ptr(chunk))).flat_map(|chunk| chunk.iter()) {
        let part = is_part(shape, masters);
        match old.get(&shape.id) {
            Some(was) if Arc::ptr_eq(was, shape) => {}
            Some(was) => {
                // (A lane says in no row that the words of its title are turned: their angle does.)
                let is_other = |cell: &str| was.sheet.cell(cell) != shape.sheet.cell(cell);
                if (part && (rows_differ(was, shape) || is_other("TxtAngle"))) || (is_list(shape, part) && is_other("Relationships")) {
                    out.parts.push(shape.id);
                }
                if part && cell(was, FLOWCHART_STYLE_ROW) != cell(shape, FLOWCHART_STYLE_ROW) {
                    out.restyled.insert(shape.id);
                }
                margin_changed |= part && number(was, FRAME_MARGIN_ROW) != number(shape, FRAME_MARGIN_ROW);
            }
            None if part => {
                out.parts.push(shape.id);
                out.made.insert(shape.id);
            }
            None => {}
        }
    }
    if margin_changed {
        let shapes = was.into_iter().flat_map(|was| was.shapes.iter());
        out.margins =
            shapes.filter_map(|shape| Some((shape.id, number(shape, if is_phase(shape) { LANE_MARGIN_ROW } else { FRAME_MARGIN_ROW })?))).collect();
    }
    out
}

/// The `User` rows of the shape itself.
fn rows_of(shape: &Shape) -> Option<&Arc<Section>> {
    shape.sheet.sections.iter().find(|section| section.name.as_str() == "User")
}

fn rows_differ(was: &Shape, now: &Shape) -> bool {
    match (rows_of(was), rows_of(now)) {
        (Some(was), Some(now)) => !Arc::ptr_eq(was, now) && was != now,
        (was, now) => was.is_some() != now.is_some(),
    }
}

/// What the shape's own row says it is in a structure.
fn role_of(shape: &Shape) -> Option<&str> {
    let row = rows_of(shape)?.rows.iter().find(|row| row.name.as_deref() == Some(ROLE_ROW))?;
    row.cells.get("Value")?.value.as_ref().map(|value| value.text())
}

fn is_phase(shape: &Shape) -> bool {
    role_of(shape) == Some(PHASE)
}

/// The number the shape's own `User` row `name` holds.
fn number(shape: &Shape, name: &str) -> Option<f64> {
    cell(shape, name)?.value.as_ref()?.number()
}

/// The cell of the shape's own `User` row `name`.
fn cell<'a>(shape: &'a Shape, name: &str) -> Option<&'a Cell> {
    rows_of(shape)?.rows.iter().find(|row| row.name.as_deref() == Some(name))?.cells.get("Value")
}

/// Whether a change of the shape's ties may be one of a list's members: the shape is a part of DiaCraft's, or its ties hold the members of a list (code 2).
fn is_list(shape: &Shape, part: bool) -> bool {
    let ties = shape.sheet.cell("Relationships").map(|cell| &cell.formula);
    match role_of(shape) {
        Some(role) => [LANES, PHASES].contains(&role),
        None => part || matches!(ties, Some(FormulaSlot::Local(formula)) if formula.source.contains("DEPENDSON(2")),
    }
}
