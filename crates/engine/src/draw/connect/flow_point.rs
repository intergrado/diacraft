//! The own connection point of a flow, held half way along the flow's path while something is put on it: an end glued to it, or the pin of a shape such as the envelope of a message
//! (`docs/commands/connectors.md`, "The own point of a flow").
//!
//! The master of a flow has the point in the middle of its frame, beside the line, facing one way. A flow that something stands on holds the point on its path by a formula, so whatever
//! way the flow is routed the point is on it, what is there goes with it, and a line comes to it from any side. **Where the point of such a flow is on the page** is asked of
//! [`drawn_place`] by the one reader of connection points, before anything stands on it too: what a person is offered is where it will be.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use diacraft_calc::{Budget, EvalResult, Value as Calc, evaluate_text};
use diacraft_doc::{Cell, CellAddr, CellEdit, CellWrite, Connect, Document, Owner, Page, RowKey, ShapeRef, SheetRef, Source, WriteOrigin};

use crate::draw::Problem;
use crate::draw::connector_glue::DrawnPath;
use crate::draw::connectors::TO_PART_BASE;
use crate::draw::layers::Locks;
use crate::draw::pin_glue::PinGlue;
use crate::draw::read::Reader;
use crate::draw::route::P;
use crate::draw::scan::Located;
use crate::draw::{find_named, units_per_inch};
use crate::solutions::process::graph::is_flow;
use crate::stencil::{length_formula, plain};

/// The connection point that is a flow's own: the first, and the one its master has.
pub(crate) const OWN_POINT: u32 = 0;

/// The place half way along a flow's path, as the formulas of its own point name it.
const HALF_WAY: &str = "POINTALONGPATH(Geometry1.Path,0.5)";

/// How far, in drawing units, a cell of a flow's own may be from what its master's formula comes to and still say the master's place: an `.odg` holds a point to a small part of its box.
const SAME_PLACE: f64 = 1.0e-3;

/// The most steps of the evaluator that one formula of a master's point is worked out in.
const FORMULA_STEPS: u64 = 1_000;

/// What holding the points of flows did.
#[derive(Debug, Default)]
pub(in crate::draw) struct Held {
    /// The cells written.
    pub(in crate::draw) cells: Vec<(SheetRef, CellAddr)>,
    /// The connectors with an end on one of the points.
    pub(in crate::draw) connectors: BTreeSet<u32>,
    /// The flows whose points they are.
    pub(in crate::draw) flows: Vec<u32>,
}

/// What stands on the own point of one shape: the connectors with an end there, and the shapes whose pin is there.
#[derive(Debug, Default)]
struct Standing {
    ends: BTreeSet<u32>,
    pins: BTreeSet<u32>,
}

/// The cells that hold the own point of a flow half way along its path, facing no way. `(x, y)` is where the point is now, in the flow's own frame.
pub(crate) fn cells_on_path((x, y): P) -> [(CellAddr, Cell); 4] {
    let on_path = |pick: &str, value: f64| length_formula(&format!("{pick}({HALF_WAY})"), value);
    [("X", on_path("PNTX", x)), ("Y", on_path("PNTY", y)), ("DirX", plain(0.0)), ("DirY", plain(0.0))].map(|(name, cell)| (own_cell(name), cell))
}

/// The cell `name` of the own point of a flow.
pub(crate) fn own_cell(name: &str) -> CellAddr {
    CellAddr::in_row("Connection", None, RowKey::Ix(OWN_POINT), name)
}

/// Whether the connector at `sheet` holds its own point half way along its path ([`cells_on_path`]).
pub(in crate::draw) fn holds_its_point(reader: &Reader<'_>, sheet: &SheetRef) -> bool {
    let found = reader.resolver().resolve(sheet, &own_cell("X"));
    let formula = found.and_then(|found| found.formula.cell).and_then(|cell| cell.formula.text());
    formula.is_some_and(|text| text.contains(HALF_WAY))
}

/// Holds the own point of each flow of DiaCraft's on page `page` that is still where the flow's master has it, where something stands on it and the edit concerns the flow: it names the
/// flow or a shape that the flow is glued to, or what stands there or a shape that is glued to it. `named` are the shapes the edit concerns, and `changed` those of them that the step changed,
/// which `located` has found. The caller works out what reads the cells written. The flows are looked up in `located`.
pub(in crate::draw) fn hold(doc: &mut Document, page: u32, located: &mut Located, named: &HashSet<u32>, changed: &[u32]) -> Result<Held, Problem> {
    let stood = stood_on(doc, page, located, named, changed);
    if stood.is_empty() {
        return Ok(Held::default());
    }
    located.find(doc, page, stood.keys().copied())?;
    let mut held = Held::default();
    let mut writes: Vec<(SheetRef, CellWrite)> = Vec::new();
    {
        let reader = Reader::new(doc);
        let mut locks = Locks::default();
        for (id, on) in stood {
            let Some(at) = located.get(&id).filter(|at| has_the_masters_point(&reader, at)) else { continue };
            let sheet = SheetRef::Shape(at.clone());
            // A shape on a locked layer is not edited.
            let Some(shape) = doc.shape(at) else { continue };
            if locks.of(reader.worked(), page, shape, || sheet.clone())?.is_some() {
                continue;
            }
            let now = (reader.addr_number(&sheet, &own_cell("X")), reader.addr_number(&sheet, &own_cell("Y")));
            for (addr, cell) in cells_on_path(now) {
                held.cells.push((sheet.clone(), addr.clone()));
                writes.push((sheet.clone(), CellWrite { addr, edit: CellEdit::Cell(cell), origin: WriteOrigin::AutomationForce }));
            }
            held.connectors.extend(on.ends);
            held.flows.push(id);
        }
    }
    if !writes.is_empty() {
        doc.write_batch(writes)?;
    }
    Ok(held)
}

/// What stands on an own point of page `page` where the edit of the shapes `named` concerns it ([`hold`]), by the shape that has the point. The rows of the page say what does. A pin typed
/// into a cell has no row until the file is opened again: those of the shapes `changed` are read from their formulas, on a page where something is glued at all. No page is walked for this.
fn stood_on(doc: &Document, page: u32, located: &Located, named: &HashSet<u32>, changed: &[u32]) -> BTreeMap<u32, Standing> {
    let Some(p) = doc.page(page).filter(|p| !p.connects.is_empty()) else { return BTreeMap::new() };
    let linked: HashSet<u32> =
        p.connects.iter().filter(|c| named.contains(&c.from_sheet) || named.contains(&c.to_sheet)).map(|c| c.from_sheet).collect();
    let mut stood: BTreeMap<u32, Standing> = BTreeMap::new();
    for c in p.connects.iter().filter(|c| stands_on_an_own_point(c)) {
        let on = stood.entry(c.to_sheet).or_default();
        let there = if c.is_an_end() { &mut on.ends } else { &mut on.pins };
        there.insert(c.from_sheet);
    }
    for id in changed {
        let glue = located.get(id).and_then(|at| doc.shape(at)).and_then(|shape| PinGlue::of(shape));
        if let Some(glue) = glue.filter(|glue| glue.index == OWN_POINT) {
            stood.entry(glue.target).or_default().pins.insert(*id);
        }
    }
    let concerns = |id: &u32| named.contains(id) || linked.contains(id);
    stood.retain(|flow, on| concerns(flow) || on.ends.iter().chain(&on.pins).any(concerns));
    stood
}

/// Whether the row says an end or a pin that stands on the own point of the shape it names.
fn stands_on_an_own_point(row: &Connect) -> bool {
    row.to_part == Some(TO_PART_BASE + OWN_POINT) && (row.is_an_end() || row.from_cell.as_deref() == Some("PinX"))
}

/// The shapes of `page` that stand on the own point of a flow whose point is not yet on its line ([`drawn_place`]): the connectors with an end there, and the shapes whose pin is. An edit
/// of one of them puts the flow's point on the line, and the connector's end with it.
pub(crate) fn beside_their_lines(doc: &Document, page: &Page) -> Result<Vec<u32>, Problem> {
    let standing: Vec<(u32, u32)> = page.connects.iter().filter(|c| stands_on_an_own_point(c)).map(|c| (c.from_sheet, c.to_sheet)).collect();
    if standing.is_empty() {
        return Ok(Vec::new());
    }
    let flows: HashSet<u32> = standing.iter().map(|(_, flow)| *flow).collect();
    let found = find_named(doc, page.id, &flows)?;
    let reader = Reader::new(doc);
    let beside: HashSet<u32> = found.iter().filter(|(_, at)| drawn_place(&reader, at).is_some()).map(|(id, _)| *id).collect();
    Ok(standing.into_iter().filter(|(_, flow)| beside.contains(flow)).map(|(from, _)| from).collect())
}

/// Where on the page the own point of the flow at `at` is drawn while the flow still has its master's point: half way along its path, where it is held once something stands on it.
/// `None` for a shape that keeps the point its rows say: not a flow of DiaCraft's, a point that a person moved, a flow on a locked layer, and one whose
/// path cannot be read.
pub(crate) fn drawn_place(reader: &Reader<'_>, at: &ShapeRef) -> Option<P> {
    let Owner::Page(page) = at.owner else { return None };
    if !has_the_masters_point(reader, at) {
        return None;
    }
    let shape = reader.doc().shape(at)?;
    // A layer list that cannot be read locks nothing that can be told: the flow keeps the point it has, as an edit would leave it.
    if Locks::default().of(reader.worked(), page, shape, || SheetRef::Shape(at.clone())).ok()?.is_some() {
        return None;
    }
    let path = DrawnPath::of(reader, at, units_per_inch(reader.doc(), page))?;
    path.at(path.length() / 2.0, None::<usize>)
}

/// Whether the shape at `at` is a flow that DiaCraft routes and whose own point is where its master has it: a person who moved the point, and a file that placed it elsewhere, have a place of
/// their own, and a flow that holds its point on its path has that.
fn has_the_masters_point(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    // Only a one-dimensional shape has a begin of its own. Asked first, and of the shape's own sheet alone, so that a shape that is none costs nothing more, however many styles a cell that it
    // does not hold would be looked for in.
    if reader.doc().shape(at).is_none_or(|shape| !shape.sheet.cells.has_end("BeginX")) {
        return false;
    }
    let sheet = SheetRef::Shape(at.clone());
    let is_a_flow = reader.is_one_d(&sheet) && reader.is_routed(&sheet) && !holds_its_point(reader, &sheet) && is_flow(reader, at);
    is_a_flow && says_the_masters_place(reader, at, "X") && says_the_masters_place(reader, at, "Y")
}

/// Whether the cell `name` of the own point of the shape at `at` says the place its master has: it is the master's, or a cell of the shape's own that comes to what the master's formula works
/// out to on this shape. A file that cannot leave a cell to the master, as an `.odg`, gives the shape the master's place in cells of its own.
fn says_the_masters_place(reader: &Reader<'_>, at: &ShapeRef, name: &str) -> bool {
    let sheet = SheetRef::Shape(at.clone());
    let addr = own_cell(name);
    let Some(found) = reader.resolver().resolve(&sheet, &addr) else { return false };
    if matches!(found.formula.source, Source::Master(_)) {
        return true;
    }
    let Some(step) = reader.resolver().master_step(at).ok().flatten() else { return false };
    let given = reader.resolver().resolve(&SheetRef::Shape(step.shape), &addr);
    let Some(formula) = given.and_then(|found| found.formula.cell).and_then(|cell| cell.formula.text()) else { return false };
    let worked = evaluate_text(reader.doc(), &sheet, Some(&addr), formula, &Budget::with_steps(FORMULA_STEPS));
    matches!(worked.result, EvalResult::Value(Calc::Number(place)) if (place.stored - reader.addr_number(&sheet, &addr)).abs() <= SAME_PLACE)
}
