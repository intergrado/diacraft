//! The box of each shape that Ungroup leaves of a group, made to fit the figure that the shape draws (`docs/commands/shapes.md`).
//!
//! The box is the one round the paths of the sections that are seen, without the width of the line, in the shape's own frame. The rows of the figure, the connection points, the control handles and the
//! text block are written for it, so that each stands where it stood. A formula of the figure stays where it still gives its point once the handles are placed, so that a handle goes on working (the front of a
//! cube); else it is written over, which Update Alignment Box ([`super::fit`]) never does. A cell of the look that reads the box keeps the value it had. The cells are worked out on a copy, and a shape whose
//! figure does not land where it was keeps the box it has.

mod side;

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellName, Document, FormulaSlot, Lookup, SectionKey, ShapeRef, SheetRef, Value};
use kurbo::{Rect, Vec2};

use super::fit::{landed, rows_of};
use crate::calc_index::changes_between;
use crate::draw::pen::bounds::bounds;
use crate::draw::pen::vertices::{Model, read_paths, rewrite_rows};
use crate::draw::read::Reader;
use crate::draw::remap::{cells, frozen};
use crate::draw::settle::{commit, settle_carried};
use crate::draw::shapeops::Frame;
use crate::draw::{MAX_COORD, MAX_OWN_POINT_ROWS, Problem, shape_mut};
use crate::formatting::seen_sections;
use crate::stencil::number_text;
use side::Side;

/// How near the box a shape has must be to the box of its figure to fit it already, in inches.
const NEAR: f64 = 1.0e-6;

/// A side of a figure under this has no length, and two numbers no further apart are the same one: a cell holds nine places.
const SAME: f64 = 1.0e-9;

/// The most times the cells are worked out while those that moved are written: a cell written no longer moves, so each time is for the cells that read one written before it.
const MAX_ROUNDS: usize = 6;

/// How often the shapes are fitted: with the formulas of their figures, with those of the ones that did not land written over, and without the ones that still did not.
const TRIES: usize = 3;

/// The cells of the text block along each side of the box, and whether each is a place in the frame (a length stays as it is when the frame's corner moves).
const TEXT_BLOCK: [(&str, Side, bool); 6] = [
    ("TxtPinX", Side::Width, true),
    ("TxtPinY", Side::Height, true),
    ("TxtWidth", Side::Width, false),
    ("TxtHeight", Side::Height, false),
    ("TxtLocPinX", Side::Width, false),
    ("TxtLocPinY", Side::Height, false),
];

/// The cells of the box itself, which the fit gives.
const BOX: [&str; 6] = ["Width", "Height", "PinX", "PinY", "LocPinX", "LocPinY"];

/// What a cell must hold once the box is another.
enum Want {
    /// This number of drawing units along the side.
    Number(f64, Side),
    /// The value it had.
    Value(Cell),
}

/// A shape whose box is made to fit.
struct Fit {
    model: Model,
    frame: Frame,
    wants: Vec<(CellAddr, Want)>,
    /// Whether the formulas of the figure's points are written over.
    over: bool,
}

impl Fit {
    /// The fit of the shape `id` at `at`: `None` when its box is the one of its figure already, or nothing of it can be fitted.
    fn of(doc: &Document, page: u32, id: u32, at: &ShapeRef) -> Option<Fit> {
        let reader = Reader::new(doc);
        let sheet = SheetRef::Shape(at.clone());
        if reader.is_one_d(&sheet) {
            return None;
        }
        let seen: BTreeSet<Option<u32>> = seen_sections(reader.worked(), at).into_iter().collect();
        if seen.is_empty() {
            return None;
        }
        let model = read_paths(doc, page, id, at);
        if model.cut || model.sections.iter().any(|section| section.unkept.is_some()) {
            return None;
        }
        let frame = frame_of(&model, &seen)?;
        let wants = wants(&reader, &sheet, &model, &frame)?;
        Some(Fit { model, frame, wants, over: false })
    }

    /// Has the next try write every coordinate of the figure, whatever gave it: only the constructor of a curve that is not made of numbers is left. → whether that was not tried yet.
    fn write_over(&mut self) -> bool {
        for vr in self.model.sections.iter_mut().flat_map(|section| section.rows.iter_mut()) {
            vr.own.retain(|name| *name == "E");
        }
        !std::mem::replace(&mut self.over, true)
    }

    /// Writes the figure's rows and the box.
    fn write_box(&self, doc: &mut Document) -> Result<(), Problem> {
        rewrite_rows(doc, &self.model, &self.frame)?;
        let share = |now: f64, side: f64, new: f64| if side.abs() <= SAME { now } else { now / side * new };
        let (was, loc) = (self.model.size, self.model.pose.loc);
        let local = (share(loc.0, was.0, self.frame.width), share(loc.1, was.1, self.frame.height));
        let by = self.model.pose.up_vector((self.frame.min.x + local.0 - loc.0, self.frame.min.y + local.1 - loc.1));
        let pin = (self.model.pose.pin.0 + by.0, self.model.pose.pin.1 + by.1);
        for (name, value) in [("Width", self.frame.width), ("Height", self.frame.height), ("PinX", pin.0), ("PinY", pin.1)] {
            self.put(doc, &CellAddr::direct(name), |unit| length(value, unit))?;
        }
        for (name, side, value) in [("LocPinX", Side::Width, local.0), ("LocPinY", Side::Height, local.1)] {
            self.put(doc, &CellAddr::direct(name), |unit| self.share(side, value, unit))?;
        }
        Ok(())
    }

    /// Writes each cell that the new box put elsewhere, or gave another value: the handles first, alone, as the other cells may read them. → whether there was one.
    fn hold(&self, doc: &mut Document) -> Result<bool, Problem> {
        let sheet = SheetRef::Shape(self.model.at.clone());
        let moved: Vec<&(CellAddr, Want)> = {
            let reader = Reader::new(doc);
            let own: HashMap<CellAddr, &Cell> =
                reader.doc().shape(&self.model.at).map(|shape| cells(&shape.sheet).into_iter().collect()).unwrap_or_default();
            let value_of = |addr: &CellAddr| own.get(addr).and_then(|cell| cell.value.as_ref());
            let has_moved = |addr: &CellAddr, want: &Want| match want {
                Want::Number(value, _) => (reader.addr_number(&sheet, addr) - value).abs() > SAME,
                Want::Value(cell) => value_of(addr) != cell.value.as_ref(),
            };
            let moved: Vec<&(CellAddr, Want)> = self.wants.iter().filter(|(addr, want)| has_moved(addr, want)).collect();
            let handles: Vec<&(CellAddr, Want)> = moved.iter().copied().filter(|(addr, _)| is_handle(addr)).collect();
            if handles.is_empty() { moved } else { handles }
        };
        for (addr, want) in &moved {
            self.put(doc, addr, |unit| match want {
                Want::Number(value, side) => self.share(*side, *value, unit),
                Want::Value(cell) => cell.clone(),
            })?;
        }
        Ok(!moved.is_empty())
    }

    /// A length as a share of the side of the box, which follows the box when it is sized; the number alone along a side of no length.
    fn share(&self, side: Side, value: f64, unit: Arc<str>) -> Cell {
        let whole = side.of(&self.frame);
        let share = value / whole;
        if whole.abs() <= SAME || !share.is_finite() {
            return length(value, unit);
        }
        Cell::with_formula(&format!("{}*{share}", side.cell()), Some(Value::from_text(&number_text(value)))).with_unit(&unit)
    }

    /// Puts the cell that `make` gives for the unit the cell at `addr` has.
    fn put(&self, doc: &mut Document, addr: &CellAddr, make: impl FnOnce(Arc<str>) -> Cell) -> Result<(), Problem> {
        let shape = shape_mut(doc, self.model.page, &self.model.at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
        let held = if let Lookup::Found(cell) = shape.sheet.lookup(addr) { cell.unit.clone() } else { None };
        let unit = held.unwrap_or_else(|| Arc::from("IN"));
        shape.counted_sheet().set_cell(addr, make(unit))?;
        Ok(())
    }
}

fn length(value: f64, unit: Arc<str>) -> Cell {
    Cell::constant(Value::from_text(&number_text(value))).with_unit(&unit)
}

/// The box round the paths of the sections `seen` of `model`, in its frame. A side on which they have no length keeps the box the shape has. `None` when the shape has that box already.
fn frame_of(model: &Model, seen: &BTreeSet<Option<u32>>) -> Option<Frame> {
    let paths = model.sections.iter().enumerate().filter(|(_, section)| seen.contains(&Some(section.ix)) || section.ix == 0 && seen.contains(&None));
    let drawn = paths.filter_map(|(si, _)| bounds(&rows_of(model, si))).reduce(|a, b| a.union(b))?;
    let (width, height) = model.size;
    let (x0, x1) = if drawn.width() > SAME { (drawn.x0, drawn.x1) } else { (0.0, width) };
    let (y0, y1) = if drawn.height() > SAME { (drawn.y0, drawn.y1) } else { (0.0, height) };
    if ![x0, y0, x1, y1].iter().all(|v| v.is_finite() && v.abs() <= MAX_COORD) {
        return None;
    }
    let fits = x0.abs() <= NEAR && y0.abs() <= NEAR && (x1 - width).abs() <= NEAR && (y1 - height).abs() <= NEAR;
    (!fits).then(|| Frame::of(Rect::new(x0, y0, x1, y1)))
}

/// What the other cells of the shape must hold in the box `frame`: each place where it stood, and each cell of the look the value it had. `None` for a shape of more rows of points than are read.
fn wants(reader: &Reader<'_>, sheet: &SheetRef, model: &Model, frame: &Frame) -> Option<Vec<(CellAddr, Want)>> {
    let res = reader.resolver();
    let by = Vec2::new(-frame.min.x, -frame.min.y);
    let mut wants: Vec<(CellAddr, Want)> = Vec::new();
    let mut want = |addr: CellAddr, side: Side, is_place: bool| {
        let shift = match side {
            _ if !is_place => 0.0,
            Side::Width => by.x,
            Side::Height => by.y,
        };
        if res.resolve(sheet, &addr).is_some_and(|found| found.value.cell.is_some() || found.formula.cell.is_some()) {
            let now = reader.addr_number(sheet, &addr);
            if now.is_finite() {
                wants.push((addr, Want::Number(now + shift, side)));
            }
        }
    };
    for (name, side, is_place) in TEXT_BLOCK {
        want(CellAddr::direct(name), side, is_place);
    }
    for section in ["Connection", "Control"] {
        let Some(rows) = res.effective_rows_within(sheet, &SectionKey::new(section, None), MAX_OWN_POINT_ROWS) else { continue };
        for row in rows.ok()? {
            for (cell, side) in [("X", Side::Width), ("Y", Side::Height), ("XDyn", Side::Width), ("YDyn", Side::Height)] {
                if row.cells.iter().any(|(name, _)| name.as_str() == cell) {
                    want(CellAddr::in_row(section, None, row.key.clone(), cell), side, true);
                }
            }
        }
    }
    let shape = reader.doc().shape(&model.at)?;
    let look = cells(&shape.sheet).into_iter().filter(|(addr, cell)| is_look(addr) && matches!(cell.formula, FormulaSlot::Local(_)));
    wants.extend(look.filter_map(|(addr, cell)| Some((addr, Want::Value(frozen(cell)?)))));
    Some(wants)
}

/// Whether the cell is one of a control handle.
fn is_handle(addr: &CellAddr) -> bool {
    addr.section.as_ref().is_some_and(|section| section.name.as_str() == "Control")
}

/// Whether the cell is one of the shape's look or of its words, which another box is not to change: not the box, the text block, a row of the figure, a point, nor what the shape carries (its data,
/// its `User` rows, its menu).
fn is_look(addr: &CellAddr) -> bool {
    match &addr.section {
        None => !BOX.iter().chain(TEXT_BLOCK.iter().map(|(name, ..)| name)).any(|name| addr.cell == CellName::new(name)),
        Some(section) => match section.name.as_str() {
            "Geometry" => addr.row.is_none(),
            "Connection" | "Control" | "User" | "Property" | "Actions" | "Scratch" | "Hyperlink" | "ActionTag" | "Layer" => false,
            _ => true,
        },
    }
}

/// The sheets of the shapes of `fits` with the new boxes, worked out on a copy of `doc`.
fn worked_out(doc: &Document, page: u32, fits: &[Fit]) -> Result<Document, Problem> {
    let mut trial = doc.clone();
    let mut last = doc.clone();
    for fit in fits {
        fit.write_box(&mut trial)?;
    }
    for _ in 0..MAX_ROUNDS {
        let changes = changes_between(&last, &trial, page);
        commit(&mut trial, page, &changes)?;
        last = trial.clone();
        let mut moved = false;
        for fit in fits {
            moved |= fit.hold(&mut trial)?;
        }
        if !moved {
            break;
        }
    }
    Ok(trial)
}

/// Makes the box of each of the shapes `shapes` of `page` fit the figure it draws. → those that got another box. What is glued to them keeps its place.
pub(crate) fn fit_figures(doc: &mut Document, page: u32, shapes: &[(u32, ShapeRef)]) -> Result<Vec<ShapeRef>, Problem> {
    let mut fits: Vec<Fit> = shapes.iter().filter_map(|(id, at)| Fit::of(doc, page, *id, at)).collect();
    // The shapes are fitted together, so that the page is worked out for all of them at once. One that does not land is tried with its formulas written over, and then left out.
    for _ in 0..TRIES {
        if fits.is_empty() {
            break;
        }
        let trial = worked_out(doc, page, &fits)?;
        let mut all_landed = true;
        fits.retain_mut(|fit| {
            let has_landed = landed(doc, &trial, &fit.model, &[], &fit.frame);
            all_landed &= has_landed;
            has_landed || fit.write_over()
        });
        if !all_landed {
            continue;
        }
        let before = doc.clone();
        for Fit { model, .. } in &fits {
            let sheet = trial.shape(&model.at).map(|shape| Arc::clone(&shape.sheet));
            let shape = shape_mut(doc, page, &model.at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
            shape.sheet = sheet.ok_or_else(|| Problem::failed("the shape went away"))?;
        }
        let changes = changes_between(&before, doc, page);
        settle_carried(doc, Some(&before), page, &changes)?;
        return Ok(fits.into_iter().map(|fit| fit.model.at).collect());
    }
    Ok(Vec::new())
}
