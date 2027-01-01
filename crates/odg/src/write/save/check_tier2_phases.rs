//! The phases of the read-back check of tier 2: each page indexed once, and each page's glue rows prepared once.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Shape, ShapeList, Value};

use crate::ReadReport;
use crate::ext::names::Gone;
use crate::ext::native::cells_back::carried_reads_back;
use crate::ext::payload::Tier2;
use crate::write::elements::groups::tolerance;
use crate::write::{WriteError, WriteWork};

/// The cells that say where a shape stands and how large it is: the only ones whose values a refusal gives, since a message never holds the content of a drawing ([`WriteError`]) and a
/// cell such as `Comment` holds a person's words.
const PLACES: [&str; 11] = ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY", "Angle", "BeginX", "BeginY", "EndX", "EndY"];

/// A page read again, indexed by element ordinal and by shape ID ([`page_index`]).
pub(in crate::write) struct PageIndex<'a> {
    /// The `ID` of the shape of each element.
    ids: HashMap<u32, u32>,
    /// Each shape by its `ID`, with how far its places may be from the ones carried.
    by_id: HashMap<u32, (&'a Shape, f64)>,
}

/// The `Connect` rows of a page, by what a glued end of a segment held as a polyline is carried as.
pub(in crate::write) type GlueKey<'a> = (u32, bool, u32, Option<u32>, Option<u32>, &'a str);

impl<'a> PageIndex<'a> {
    /// The shape of the element `ordinal`, with how far its places may be from the ones carried.
    pub(in crate::write) fn shape(&self, ordinal: &u32) -> Option<(&'a Shape, f64)> {
        self.ids.get(ordinal).and_then(|id| self.by_id.get(id)).copied()
    }
}

/// Indexes a page read again once: the `ID` of each element ordinal, and each shape by its `ID`, members of a group included.
///
/// Each page read again is indexed once: the `ID` of each element ordinal, and each shape by its `ID`, members of a group included (a search of the page for each shape that carries tier 2 would be a pass over the page for
/// each of them).
pub(in crate::write) fn page_index<'a>(
    doc: &'a Document,
    report: &ReadReport,
    page_at: usize,
    work: &mut WriteWork,
) -> Result<PageIndex<'a>, WriteError> {
    let failed = |words: &str| WriteError::SelfCheck(words.to_owned());
    let shapes = report.index.page(page_at).ok_or_else(|| failed("a page whose shape carries tier 2 is not read again"))?;
    let page = doc.pages.get(page_at).ok_or_else(|| failed("a page whose shape carries tier 2 is not read again"))?;
    let held = shapes.ordinal_map().len();
    work.order_steps = work.order_steps.saturating_add(held as u64);
    work.charge_steps(held.saturating_mul(2))?;
    let ids: HashMap<u32, u32> = shapes.ordinal_map().iter().map(|(id, o)| (*o, *id)).collect();
    Ok(PageIndex { ids, by_id: places_off(&page.shapes) })
}

/// Each shape of `shapes` by its `ID`, members of groups included (the first of an `ID`), with how far its places may be from the ones carried.
///
/// A shape of a group comes with what the save allowed the frames of the groups round it ([`share`], one for each), and its own for a group, whose place is read as the
/// middle of its members' box. A shape of no group comes with 0.
fn places_off(shapes: &ShapeList) -> HashMap<u32, (&Shape, f64)> {
    let mut by_id: HashMap<u32, (&Shape, f64)> = HashMap::new();
    // Each shape with the shares of the groups round it.
    let mut stack: Vec<(&Arc<Shape>, f64)> = shapes.iter().map(|shape| (shape, 0.0)).collect();
    while let Some((shape, round)) = stack.pop() {
        let own = if shape.children.is_empty() { 0.0 } else { share(shape) };
        by_id.entry(shape.id).or_insert((&**shape, if round > 0.0 { round + own } else { 0.0 }));
        stack.extend(shape.children.iter().map(|child| (child, round + own)));
    }
    by_id
}

/// What the save allows the frame of `group` to be off the box of its members ([`tolerance`] of its larger side: the width and the height of a group that is read again
/// are that box's).
fn share(group: &Shape) -> f64 {
    let side = |name: &str| group.sheet.cell(name).and_then(|c| c.value.as_ref()?.number()).filter(|n| n.is_finite()).map_or(0.0, f64::abs);
    tolerance(side("Width").max(side("Height")))
}

/// Makes the `Connect` rows of a page, by what a glued end of a segment held as a polyline is carried as.
///
/// The `Connect` rows of a page, by what a glued end of a segment held as a polyline is carried as: made once for a page that has such a shape.
pub(in crate::write) fn glue_rows<'a>(doc: &'a Document, page_at: usize, work: &mut WriteWork) -> Result<HashSet<GlueKey<'a>>, WriteError> {
    let failed = |words: &str| WriteError::SelfCheck(words.to_owned());
    let page = doc.pages.get(page_at).ok_or_else(|| failed("a page whose shape carries tier 2 is not read again"))?;
    work.charge_steps(page.connects.len())?;
    let set = page
        .connects
        .iter()
        .map(|c| {
            (c.from_sheet, c.from_cell.as_deref() == Some("BeginX"), c.to_sheet, c.to_part, c.from_part, c.to_cell.as_deref().unwrap_or_default())
        })
        .collect();
    Ok(set)
}

/// The cell `name` in words. One of [`PLACES`] comes with the number the model has for it and the one the file gives: `PinX: 0.5, and 0.4 without its formula in the file`.
fn said_of(name: &str, carried: &Cell, read: Option<&Cell>) -> String {
    let number = |cell: &Cell| cell.value.as_ref().and_then(Value::number);
    let (Some(read), Some(was)) = (read, number(carried).filter(|_| PLACES.contains(&name))) else { return name.to_owned() };
    let is = number(read).map_or_else(|| "no number".to_owned(), |is| is.to_string());
    let formula = if carried.formula.text() == read.formula.text() { "" } else { " without its formula" };
    format!("{name}: {was}, and {is}{formula} in the file")
}

/// `what` did not read back of the shape `read`, with the name of the first cell that the check refuses ([`carried_reads_back`], with `off`) or the first thing gone that is held:
/// a report that gives the words of the refusal then says where to look.
pub(in crate::write) fn named(what: &str, carried: &Tier2, read: &Shape, off: f64) -> String {
    let cells = &read.sheet.cells;
    let other = |name: &CellName, cell: &Cell| cells.get(name).is_none_or(|back| !carried_reads_back(carried, name, cell, back, off));
    let held = |gone: &&Gone| match gone {
        Gone::Cell(name) => cells.contains_key(name.as_str()),
        Gone::Section(key) => read.sheet.sections.iter().any(|section| section.name == key.name && section.ix == key.ix),
        _ => false,
    };
    let name = match what {
        "a cell" => carried.cells.iter().find(|(name, cell)| other(name, cell)).map(|(name, cell)| said_of(name.as_str(), cell, cells.get(name))),
        "something said to be gone" => carried.gone.iter().find(held).map(Gone::token),
        _ => None,
    };
    name.map_or_else(|| what.to_owned(), |name| format!("{what} ({name})"))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/save/check_tier2_phases/tests.rs"]
mod tests;
