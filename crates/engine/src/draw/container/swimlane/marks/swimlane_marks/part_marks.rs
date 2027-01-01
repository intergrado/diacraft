//! The marks of one part of a flowchart with lanes.

use diacraft_doc::{Cell, CellAddr, RowKey, Shape, SheetRef, Source, Value};

use super::changed::Changed;
use super::facts::{Facts, STYLE_NUMBER_ROW};
use super::unique_ids::UniqueIds;
use super::write::Write;
use crate::draw::Problem;
use crate::draw::container::lists::{Role, own_role};
use crate::draw::container::page::Page;
use crate::draw::container::settings::lock_cells;
use crate::draw::container::swimlane::marks::document_marks::ADD_ON;
use crate::draw::ties::OVERLAPS;
use crate::stencil::swimlane::{FRAME_HEADING_ROW, LANE_MARGIN_ROW, STENCIL_FILE, STENCIL_ROW, US_STENCIL_FILE, lane_container_style};
use crate::stencil::{Units, length, plain, text_cell};

/// `User.visVersion` of every part.
const VERSION: f64 = 15.0;
/// `ShapePlaceStyle` of every part.
const PLACE_STYLE: f64 = 15.0;

/// What the parts' event cells tell the add-on they name.
const ON_DROP: &str = "/cmd=20001";

/// The heading height of a list of lanes and of a list of phases: in millimetres in a metric drawing, in inches in a US one.
const LANES_HEADING: (f64, f64) = (10.0, 0.5);
const PHASES_HEADING: (f64, f64) = (5.0, 0.25);
/// A phase's margin where its frame holds none.
const PHASE_MARGIN: (f64, f64) = (7.5, 0.25);

/// Lengths that differ by less than this, in drawing units, are the same.
const EPS: f64 = 1.0e-6;

/// The marks a part lacks, found one after the other.
struct Marks<'p, 'a> {
    p: &'p Page<'a>,
    shape: &'a Shape,
    sheet: SheetRef,
    units: Units,
    cells: Vec<(CellAddr, Cell)>,
}

impl Marks<'_, '_> {
    fn number(&self, row: &str) -> Option<f64> {
        self.p.reader.worked().number_at(self.p.reader.resolver(), &self.sheet, &user(row))
    }

    fn text(&self, row: &str) -> Option<String> {
        let found = self.p.reader.resolver().resolve(&self.sheet, &user(row))?;
        self.p.reader.worked().text_of(&self.sheet, &user(row), &found)
    }

    fn has(&self, row: &str) -> bool {
        self.p.reader.is_set(&self.sheet, &user(row))
    }

    fn put(&mut self, row: &str, cell: Cell) {
        self.cells.push((user(row), cell));
    }

    /// Makes the row hold `number`.
    fn set_number(&mut self, row: &str, number: f64) {
        if self.number(row).is_none_or(|held| (held - number).abs() > EPS) {
            self.put(row, plain(number));
        }
    }

    /// Makes the row hold `text`.
    fn set_text(&mut self, row: &str, text: &str) {
        if self.text(row).as_deref() != Some(text) {
            self.put(row, text_cell(text));
        }
    }

    /// Gives the shape the cell when neither it nor its master holds one. (Another program leaves out of a part what its master says too, and a style says these cells for no part.)
    fn add_cell(&mut self, name: &str, cell: Cell) {
        let addr = CellAddr::direct(name);
        let of_master = || {
            let found = self.p.reader.resolver().resolve(&self.sheet, &addr);
            found.is_some_and(|found| found.value.cell.is_some() && matches!(found.value.source, Source::Master(_)))
        };
        if self.shape.sheet.cell(name).is_none() && !of_master() {
            self.cells.push((addr, cell));
        }
    }

    /// The length `(millimetres, inches)` as this drawing's units give it, where an inch is `unit` drawing units.
    fn length_of(&self, (millimetres, inches): (f64, f64), unit: f64) -> f64 {
        unit * if self.units == Units::Metric { millimetres / 25.4 } else { inches }
    }

    /// The drawing units to an inch that the metric length of `lengths` in the row says the part was made with, in a US drawing: DiaCraft wrote that length there whatever the units. A part is made
    /// at the page's paper inch, or at its master's own.
    fn made_metric(&self, row: &str, lengths: (f64, f64)) -> Option<f64> {
        let held = self.number(row).filter(|_| self.units == Units::Us)?;
        [self.p.k, 1.0].into_iter().find(|unit| (held - lengths.0 / 25.4 * unit).abs() < EPS)
    }

    /// The heading height of a list, where it has none or the metric one of a US drawing.
    fn heading(&mut self, lengths: (f64, f64)) {
        let unit = if self.has(FRAME_HEADING_ROW) { self.made_metric(FRAME_HEADING_ROW, lengths) } else { Some(self.p.k) };
        if let Some(unit) = unit {
            self.put(FRAME_HEADING_ROW, length(self.length_of(lengths, unit)));
        }
    }

    /// The stencil file of the part of a flowchart that is no pool: the metric one of a US drawing is the US one.
    fn stencil_file(&mut self) {
        let file = if self.units == Units::Metric { STENCIL_FILE } else { US_STENCIL_FILE };
        if self.text(STENCIL_ROW).is_none_or(|held| held == STENCIL_FILE && file != STENCIL_FILE) {
            self.put(STENCIL_ROW, text_cell(file));
        }
    }
}

/// What the part `id` that DiaCraft made, which is `role` of the structure `facts` (none for a part that stands alone), lacks of its marks.
pub(super) fn of_ours(
    p: &Page<'_>,
    id: u32,
    role: Role,
    facts: Option<&Facts>,
    units: Units,
    changed: Option<&Changed>,
    ids: &mut UniqueIds,
) -> Result<Option<Write>, Problem> {
    p.work.charge(32)?;
    let Some((at, sheet)) = p.at(id).zip(p.sheet(id)) else { return Ok(None) };
    let Some(shape) = p.shape_ref(id).and_then(|at| p.doc.shape(&at)) else { return Ok(None) };
    let mut marks = Marks { p, shape, sheet, units, cells: Vec::new() };
    ids.ensure(p, id);
    if !marks.has("visVersion") {
        marks.put("visVersion", plain(VERSION));
    }
    if facts.is_some_and(|facts| !facts.pool) {
        marks.stencil_file();
    }
    marks.add_cell("ShapePlaceStyle", plain(PLACE_STYLE));
    marks.add_cell("DisplayLevel", plain(level_of(role)));
    if matches!(role, Role::Frame | Role::Lane | Role::Phase) {
        for name in ["EventDrop", "EventMultiDrop"] {
            marks.add_cell(name, Cell::with_formula(&format!("RUNADDONWARGS(\"{ADD_ON}\",\"{ON_DROP}\")"), Some(Value::from_text("0"))));
        }
    }
    if let Some(facts) = facts {
        of_role(&mut marks, id, role, facts, changed, ids)?;
    }
    Ok((!marks.cells.is_empty()).then_some(Write { at, cells: marks.cells, unique_id: None }))
}

/// What the part says of its structure.
fn of_role(marks: &mut Marks<'_, '_>, id: u32, role: Role, facts: &Facts, changed: Option<&Changed>, ids: &mut UniqueIds) -> Result<(), Problem> {
    let upright = f64::from(u8::from(facts.upright));
    match role {
        Role::Frame => {
            marks.set_number("numLanes", count(facts.lanes));
            marks.set_number("CFFVertical", upright);
            if let Some(style) = facts.style {
                marks.set_number(STYLE_NUMBER_ROW, count(style));
            }
        }
        Role::Lanes => {
            if !facts.pool {
                marks.heading(LANES_HEADING);
            }
            marks.set_number("visRotateLabel", f64::from(u8::from(facts.turned)));
            overlap(marks, id, facts.structure.phases)?;
        }
        Role::Phases => {
            marks.heading(PHASES_HEADING);
            // The reference holds the list of phases locked on the page. No rule of DiaCraft's asks that lock about a phase.
            if marks.number("msvSDContainerLocked").is_none_or(|on| on == 0.0) {
                for (row, cell) in lock_cells(true) {
                    marks.put(row, cell);
                }
            }
            overlap(marks, id, Some(facts.structure.lanes))?;
        }
        Role::Lane => {
            let list = ids.of_shape(marks.p, facts.structure.lanes);
            marks.set_text("SwimlaneListGUID", &list);
            if let Some(style) = facts.style {
                marks.set_number("msvSDContainerStyle", lane_container_style(style));
            }
            if let Some(settings) = &facts.settings {
                marks.set_text("visCFFSettings", settings);
            }
        }
        Role::Phase => {
            marks.set_number("CFFVertical", upright);
            phase_margin(marks, id, facts, changed);
        }
        Role::Other => {}
    }
    Ok(())
}

/// A phase's margin is its frame's: of a phase that follows it in the edit, and of one that holds the metric margin of a US drawing.
fn phase_margin(marks: &mut Marks<'_, '_>, id: u32, facts: &Facts, changed: Option<&Changed>) {
    let follows = facts.structure.frame.zip(changed).is_some_and(|(frame, changed)| changed.follows_margin(frame, id));
    let unit = if follows { Some(marks.p.k) } else { marks.made_metric(LANE_MARGIN_ROW, PHASE_MARGIN) };
    let Some(unit) = unit else { return };
    let margin = facts.margin.unwrap_or_else(|| marks.length_of(PHASE_MARGIN, unit));
    if marks.number(LANE_MARGIN_ROW).is_none_or(|held| (held - margin).abs() > EPS) {
        marks.put(LANE_MARGIN_ROW, length(margin));
    }
}

/// The two lists of a frame name each other as lists that overlap: the list `id` names `other`, when DiaCraft made that too and the ties of `id` can be written again.
fn overlap(marks: &mut Marks<'_, '_>, id: u32, other: Option<u32>) -> Result<(), Problem> {
    let Some(other) = other.filter(|other| *other != id) else { return Ok(()) };
    if own_role(marks.p, other)?.is_none() {
        return Ok(());
    }
    if let Some(mut ties) = marks.p.plain_ties(id)?
        && ties.add(OVERLAPS, other)
    {
        marks.cells.push((CellAddr::direct("Relationships"), Cell::with_formula(&ties.print(), Some(Value::from_text("0")))));
    }
    Ok(())
}

/// What the part `id` that another program made is given: a frame's count of its lanes, where it holds one that is another number.
pub(super) fn of_another(p: &Page<'_>, id: u32, facts: &Facts) -> Result<Option<Write>, Problem> {
    p.work.charge(4)?;
    if facts.structure.frame != Some(id) {
        return Ok(None);
    }
    let Some((at, sheet)) = p.at(id).zip(p.sheet(id)) else { return Ok(None) };
    let lanes = count(facts.lanes);
    let held = p.reader.worked().number_at(p.reader.resolver(), &sheet, &user("numLanes"));
    Ok(held.filter(|held| (held - lanes).abs() > EPS).map(|_| Write { at, cells: vec![(user("numLanes"), plain(lanes))], unique_id: None }))
}

/// The band of the drawing order the part is in: the frame and the list of lanes lie behind the lanes, these behind the phases and their list, and all of them behind the shapes on them.
fn level_of(role: Role) -> f64 {
    match role {
        Role::Frame | Role::Lanes => -30_080.0,
        Role::Lane => -30_040.0,
        Role::Phases | Role::Phase => -30_020.0,
        Role::Other => 0.0,
    }
}

/// A count of lanes as a number.
fn count(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

fn user(row: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(row), "Value")
}
