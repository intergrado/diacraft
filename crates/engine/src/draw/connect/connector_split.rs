//! A shape dropped or moved onto a connector splits it.
//!
//! The rules are in `docs/commands/connectors.md`, "A shape dropped on a connector": the split and the place of the shape (`place.rs`),
//! the three switches and what an unheld one reads, where the shape lands and when a
//! split is tried, after the other hooks of a drop. A flow of BPMN is split only when BPMN allows both parts. The split is in the caller's edit, one undo step with
//! the drop or the move, and changes the document only when the whole of it works. The search reads only the chunks of the page's list that the
//! session's page index says may hold a one-dimensional shape, and of the lines there the routes of the nearest by their ends first,
//! [`MAX_ROUTE_ROWS`] rows in all.

pub(crate) mod heal;
mod place;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, FormulaSlot, Owner, Resolver, Section, Shape, ShapeRef, SheetRef, Value};
use diacraft_sort::SharedSort as _;

use crate::draw::connectors::{Which, connector_info, glue_end_as, glue_whole_unsettled};
use crate::draw::obstacle::{flags_of, obj_kind};
use crate::draw::pen::oned::keeps_its_path;
use crate::draw::read::{Pose, Reader, route_marker};
use crate::draw::reroute::con_fixed;
use crate::draw::routable::points_only_at;
use crate::draw::route::P;
use crate::draw::route_clear::twice_the_area;
use crate::draw::scan;
use crate::draw::worked::Worked;
use crate::draw::{Problem, require_shape, require_shape_indexed};
use crate::solutions::process::flow_gate;

/// What a drop or a move says, before the reason, of a connector that the shape landed on and that could not be split there: the window shows such a note.
pub const NOT_SPLIT: &str = "the connector under the shape was not split: ";

/// The most shapes of a page the search for a connector looks at: a page is a person's, and the search never goes past it.
const MAX_LOOKED: usize = 20_000;

/// How near a side of the shape's box an end of the connector may be and still count as on it: a millionth of a drawing unit, so that an end glued to the side of the next
/// shape, which a box filling the gap touches, is not taken for one outside.
const ON_SIDE: f64 = 1.0e-6;

/// The rows of routes the search for a connector under a shape reads at most, all connectors together: the nearest first, so a page of thousands of connectors, or of
/// routes of thousands of rows, costs no more than this; a connector whose route would pass it is passed over.
const MAX_ROUTE_ROWS: usize = 16_384;

/// What a split made: the connector cut at the shape and the one added past it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Split {
    pub cut: u32,
    pub added: u32,
}

/// A line of the page that may be split: how near the line between its ends passes the middle of the shape, its place in the page's list, its `ID`, its sheet and its ends.
struct Line {
    by_ends: f64,
    place: u32,
    id: u32,
    sheet: SheetRef,
    ends: (P, P),
}

/// The connector a shape landed on: its `ID`, and the leg of its path the shape landed on where that is a level or upright line, which the shape is put on.
struct Landing {
    connector: u32,
    leg: Option<place::Leg>,
}

/// The box of the points the rows of a route hold, in the frame of its connector, by its low and high corners (`low` is past `high` where there is no point), and the most a bow
/// stands off its chord. `None` where the values do not say: a curve's row, or a cell that holds no number.
type HeldBox = Option<(P, P, f64)>;

/// The page's switch: `PageShapeSplit` reads 1 (a page that holds none reads the root's, else 0).
fn page_allows(reader: &Reader<'_>, page: u32) -> bool {
    flags_of(reader.number(&SheetRef::Page(page), "PageShapeSplit")) != 0
}

/// A shape's switch `name`: what the cell reads where some sheet on the way holds it, else `unheld`.
fn reads_on(reader: &Reader<'_>, sheet: &SheetRef, name: &str, unheld: bool) -> bool {
    if reader.is_set(sheet, &CellAddr::direct(name)) { flags_of(reader.number(sheet, name)) != 0 } else { unheld }
}

/// Whether a 1-D shape is a connector: its `ObjType` holds the routable flag and not "neither", or it carries DiaCraft's route marker.
pub(crate) fn is_connector(reader: &Reader<'_>, sheet: &SheetRef) -> bool {
    obj_kind(flags_of(reader.number(sheet, "ObjType"))).routable || reader.is_routed(sheet)
}

/// [`is_connector`] for a reader that keeps a resolver and the worked cells of its own, as the window's scene does.
pub fn reads_as_connector(res: &Resolver<'_>, worked: &Worked<'_>, sheet: &SheetRef) -> bool {
    let obj_type = worked.number_at(res, sheet, &CellAddr::direct("ObjType")).unwrap_or(0.0);
    let marked = res.resolve(sheet, &route_marker()).is_some_and(|found| found.formula.cell.is_some() || found.value.cell.is_some());
    obj_kind(flags_of(obj_type)).routable || marked
}

/// What lines the shapes `ids` of `page` hold, as the connector commands take them: `(connectors, other lines)`, whether one of them is a connector and whether one is a
/// one-dimensional shape that is not. A page or a shape that is not there holds neither.
pub fn line_kinds(doc: &Document, page: u32, ids: &[u32]) -> (bool, bool) {
    let Ok((_, found)) = scan::named(doc, page, ids) else { return (false, false) };
    let reader = Reader::new(doc);
    found.iter().map(|(_, at)| SheetRef::Shape(at.clone())).filter(|sheet| reader.is_one_d(sheet)).fold((false, false), |(wires, others), sheet| {
        let wire = is_connector(&reader, &sheet);
        (wires || wire, others || !wire)
    })
}

/// Whether the shape at `sheet` may cut a connector it lands on: 2-D, and `ShapeSplit` reads 1 (1 where nothing holds it).
pub(crate) fn splits(reader: &Reader<'_>, sheet: &SheetRef) -> bool {
    !reader.is_one_d(sheet) && reads_on(reader, sheet, "ShapeSplit", true)
}

/// Whether the shape at `sheet` may be cut: 1-D, and `ShapeSplittable` reads 1 (1 for a connector where nothing holds it).
pub(crate) fn splittable(reader: &Reader<'_>, sheet: &SheetRef) -> bool {
    reader.is_one_d(sheet) && reads_on(reader, sheet, "ShapeSplittable", is_connector(reader, sheet))
}

/// Whether the 1-D shape at `sheet` is a connector or a pipeline: what a delete takes with a shape it is glued to, and what is joined to another of its kind. Every
/// other line stays: a dimension line, a drawn line, a figure that no one routes.
pub(crate) fn goes_as_connector(reader: &Reader<'_>, sheet: &SheetRef) -> bool {
    is_connector(reader, sheet) || splittable(reader, sheet)
}

/// The distance from `p` to the segment `a`-`b`.
pub(crate) fn distance(p: P, a: P, b: P) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let length = dx * dx + dy * dy;
    let t = if length > 0.0 { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / length).clamp(0.0, 1.0) } else { 0.0 };
    (p.0 - (a.0 + t * dx)).hypot(p.1 - (a.1 + t * dy))
}

/// Whether the 1-D shape `id` of page `page`, from `begin` to `end`, draws that straight line (a straight pipeline): every point its rows pass through lies on it,
/// and no arc bows off it, to within the height of its line jumps (the page's [`crate::draw::jumps::height`], or a taller jump of its own). A shape with no `Geometry` of its own or
/// its master's draws the line from its begin to its end. A route that is no path of lines (a curve) is not straight, nor is one that is too long to read.
pub(crate) fn runs_straight(doc: &Document, page: u32, id: u32, begin: P, end: P) -> bool {
    let reader = Reader::new(doc);
    let Some(at) = crate::draw::page_index::find_shape(doc, page, id) else { return false };
    line_points(&reader, page, &SheetRef::Shape(at)).is_some_and(|(points, reach)| points.iter().all(|p| distance(*p, begin, end) <= reach))
}

/// The points of the path of lines the 1-D shape `sheet` of page `page` draws, none where no sheet on the way holds a `Geometry` (the shape draws the line from its begin to its
/// end), and how far its line jumps may stand off the line. `None` for a curve (a row that is no line, or an arc that bows past that height) and for a route too long to read.
fn line_points(reader: &Reader<'_>, page: u32, sheet: &SheetRef) -> Option<(Vec<P>, f64)> {
    let section = diacraft_doc::SectionKey::new("Geometry", Some(0));
    let rows = match reader.resolver().effective_rows_within(sheet, &section, crate::draw::hand::MAX_ROWS) {
        None => return Some((Vec::new(), ON_SIDE)),
        // Rows past the limit are too long to read, and no line is made of them.
        Some(rows) => rows.ok()?,
    };
    let (points, bow) = crate::draw::hand::drawn_path(reader, sheet, &rows, &reader.pose(sheet)).ok()??;
    let jumps = crate::draw::jumps::height(reader, page).max(crate::draw::jumps::tallest_jump(reader, sheet, &section, &rows));
    (bow <= jumps + ON_SIDE).then_some((points, jumps + ON_SIDE))
}

/// Whether `p` is in the box of four corners (in order round it), its sides counted in, within [`ON_SIDE`]: an end there would leave a part of the split with no length. A box of no
/// area holds nothing.
fn within(corners: &[P; 4], p: P) -> bool {
    // The box's turn, from its area: the sign every side's cross product has for a point inside.
    let area = twice_the_area(corners);
    if area == 0.0 || !area.is_finite() {
        return false;
    }
    let turn = area.signum();
    for k in 0..4 {
        let (Some(a), Some(b)) = (corners.get(k), corners.get((k + 1) % 4)) else { return false };
        let length = (b.0 - a.0).hypot(b.1 - a.1);
        if length == 0.0 || !length.is_finite() {
            return false;
        }
        // How far `p` is in from this side, along its normal.
        let depth = turn * ((b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0)) / length;
        if depth.is_nan() || depth < -ON_SIDE {
            return false;
        }
    }
    true
}

/// The ends of 1-D shape `sheet`, its begin and its end, or `None` when a number is not finite.
fn ends_of(reader: &Reader<'_>, sheet: &SheetRef) -> Option<(P, P)> {
    let n = |name: &str| reader.number(sheet, name);
    let (begin, end) = ((n("BeginX"), n("BeginY")), (n("EndX"), n("EndY")));
    [begin.0, begin.1, end.0, end.1].iter().all(|v| v.is_finite()).then_some((begin, end))
}

/// The path the 1-D shape `sheet` of the page draws on the page: every point of its route where it is a path of lines (a shape of the page's own list, whose parent is the page; the
/// vertices of a `PolylineTo` included), else the line from its begin to its end. `Err` for a route of more rows than `rows_left`, or whose constructors are too long to read, and then
/// it is passed over. The count given is what the route costs of `rows_left`: its rows, or its points where they are more.
fn path_within(reader: &Reader<'_>, sheet: &SheetRef, ends: (P, P), rows_left: usize) -> Result<(Vec<P>, usize), usize> {
    let section = diacraft_doc::SectionKey::new("Geometry", Some(0));
    let (route, read) = match reader.resolver().effective_rows_within(sheet, &section, rows_left.min(crate::draw::hand::MAX_ROWS)) {
        Some(Err(rows)) => return Err(rows),
        Some(Ok(rows)) => {
            let read = rows.len();
            match crate::draw::hand::drawn_path(reader, sheet, &rows, &reader.pose(sheet)) {
                Ok(path) => (
                    path.map(|(points, _)| {
                        let cost = read.max(points.len());
                        (points, cost)
                    }),
                    read,
                ),
                Err(()) => return Err(read),
            }
        }
        None => (None, 0),
    };
    Ok(match route {
        Some((points, cost)) if points.len() >= 2 => (points, cost),
        _ => (vec![ends.0, ends.1], read),
    })
}

/// The shapes shape `id` (at `at`) is held by, which it never splits: those its own formulas name, in a cell of its own, of a section or of a row (a door that sits in a wall),
/// and those its ends are glued to.
fn held_by(doc: &Document, page: u32, id: u32, at: &ShapeRef) -> HashSet<u32> {
    let mut held: HashSet<u32> = doc
        .shape(at)
        .map(|shape| {
            let sheet = &shape.sheet;
            let of_sections = sheet.sections.iter().flat_map(|s| s.cells.values().chain(s.rows.iter().flat_map(|row| row.cells.values())));
            sheet
                .cells
                .values()
                .chain(of_sections)
                .filter_map(|cell| match &cell.formula {
                    FormulaSlot::Local(formula) => Some(crate::draw::sheet_refs(&formula.source)),
                    _ => None,
                })
                .flatten()
                .map(|(_, _, named)| named)
                .collect()
        })
        .unwrap_or_default();
    if let Some(p) = doc.page(page) {
        held.extend(p.connects.iter().filter(|c| c.to_sheet == id).map(|c| c.from_sheet));
        held.extend(p.connects.iter().filter(|c| c.from_sheet == id).map(|c| c.to_sheet));
    }
    held
}

/// What the rows of `route` hold.
fn held_box(route: &Section) -> HeldBox {
    let (mut low, mut high, mut bow) = ((f64::INFINITY, f64::INFINITY), (f64::NEG_INFINITY, f64::NEG_INFINITY), 0.0_f64);
    for row in route.rows.iter().filter(|row| !row.del) {
        crate::tally::draw::split_route_row_read();
        let cell = |name: &str| row.cells.get(name).and_then(|c| c.value.as_ref()).and_then(Value::number);
        if !matches!(row.row_type.as_deref(), Some("MoveTo" | "LineTo" | "ArcTo")) {
            return None;
        }
        let (x, y) = (cell("X")?, cell("Y")?);
        (low, high) = ((low.0.min(x), low.1.min(y)), (high.0.max(x), high.1.max(y)));
        bow = bow.max(cell("A").map_or(0.0, f64::abs));
    }
    Some((low, high, bow))
}

/// Whether the route of the line `shape` may pass within `reach` of `middle`, read off the values its own cells hold, so that no cell is worked out for a line far off. It may
/// where the values do not say: the shape of a master, a curve's row, a cell that holds no number. The rows of a section that connectors share are read once (`looked`, by where
/// the section is).
fn may_pass(shape: &Shape, middle: P, reach: f64, looked: &mut HashMap<*const Section, HeldBox>) -> bool {
    let held = |name: &str| shape.sheet.cell(name).and_then(|c| c.value.as_ref()).and_then(Value::number);
    let route = shape.sheet.sections.iter().find(|s| s.name.as_str() == "Geometry" && s.ix == Some(0));
    let (None, Some(route)) = (shape.master, route) else { return true };
    let at = |x: &str, y: &str| Some((held(x)?, held(y)?));
    let (Some(pin), Some(loc), Some(begin), Some(end)) = (at("PinX", "PinY"), at("LocPinX", "LocPinY"), at("BeginX", "BeginY"), at("EndX", "EndY"))
    else {
        return true;
    };
    let flip = |name: &str| held(name).is_some_and(|v| v != 0.0);
    let pose = Pose { pin, loc, angle: held("Angle").unwrap_or(0.0), flip_x: flip("FlipX"), flip_y: flip("FlipY") };
    let Some((near, past, bow)) = *looked.entry(Arc::as_ptr(route)).or_insert_with(|| held_box(route)) else { return true };
    // A path with no leg of its own is the line from the begin to the end, so both are in the box.
    let (mut low, mut high) = ((begin.0.min(end.0), begin.1.min(end.1)), (begin.0.max(end.0), begin.1.max(end.1)));
    if near.0 <= past.0 {
        // The corners of the box of the rows, each carried onto the page: the box of the carried corners holds every carried point.
        for corner in [near, (past.0, near.1), past, (near.0, past.1)] {
            let p = pose.up(corner);
            (low, high) = ((low.0.min(p.0), low.1.min(p.1)), (high.0.max(p.0), high.1.max(p.1)));
        }
    }
    let far = reach + bow + ON_SIDE;
    !(middle.0 < low.0 - far || middle.0 > high.0 + far || middle.1 < low.1 - far || middle.1 > high.1 + far)
}

/// The connector shape `id` of page `page` landed on and may split, or `None`. **What it reads**: only
/// the chunks of the page's list that may hold a 1-D shape (the session's page index keeps which), so a drop on a page of boxes reads none of them; of the lines there, the
/// ends of each, and the routes of the nearest by their ends within [`MAX_ROUTE_ROWS`] rows in all.
fn landed_on(doc: &Document, page: u32, id: u32) -> Result<Option<Landing>, Problem> {
    let reader = Reader::new(doc);
    // Found through the session's page index: the shape just dropped is the last of the list, and a walk to it would read the whole page.
    let Some(at) = crate::draw::page_index::find_shape(doc, page, id) else { return Ok(None) };
    let sheet = SheetRef::Shape(at.clone());
    if at.path.len() != 1 || !page_allows(&reader, page) || !splits(&reader, &sheet) {
        return Ok(None);
    }
    let corners = reader.corners(&at);
    if !corners.iter().all(|p| p.0.is_finite() && p.1.is_finite()) {
        return Ok(None);
    }
    let middle = ((corners[0].0 + corners[2].0) / 2.0, (corners[0].1 + corners[2].1) / 2.0);
    let side = |a: P, b: P| (b.0 - a.0).hypot(b.1 - a.1);
    let reach = side(corners[0], corners[1]).min(side(corners[1], corners[2])) / 4.0;
    if !(reach.is_finite() && reach > 0.0) {
        return Ok(None);
    }
    let Some(list) = reader.resolver().shapes(Owner::Page(page)) else { return Ok(None) };
    let Some(chunks) = crate::draw::page_index::ask(|index| index.chunks_with_ends(doc, page)) else { return Ok(None) };
    if chunks.is_empty() {
        return Ok(None);
    }
    let held = held_by(doc, page, id, &at);
    // The lines that may be split, with their ends and how near the line between their ends passes the middle.
    let mut lines: Vec<Line> = Vec::new();
    let mut looked = HashMap::new();
    'chunks: for chunk in chunks {
        let first = chunk.saturating_mul(diacraft_doc::CHUNK);
        for place in first..first.saturating_add(diacraft_doc::CHUNK) {
            if place >= MAX_LOOKED {
                break 'chunks;
            }
            let Some(shape) = list.get(place) else { break };
            if shape.id == id || held.contains(&shape.id) || !shape.sheet.cells.has_end("BeginX") || !may_pass(shape, middle, reach, &mut looked) {
                continue;
            }
            let Ok(place) = u32::try_from(place) else { break 'chunks };
            let other = SheetRef::Shape(ShapeRef { owner: Owner::Page(page), path: vec![place] });
            if !splittable(&reader, &other) {
                continue;
            }
            let Some(ends) = ends_of(&reader, &other) else { continue };
            lines.push(Line { by_ends: distance(middle, ends.0, ends.1), place, id: shape.id, sheet: other, ends });
        }
    }
    lines.shared_sort_by(|a, b| a.by_ends.total_cmp(&b.by_ends));
    let mut found: Vec<(f64, u32, &SheetRef, Landing)> = Vec::new();
    let mut rows_left = MAX_ROUTE_ROWS;
    for line in &lines {
        let Ok((path, rows)) = path_within(&reader, &line.sheet, line.ends, rows_left) else { continue };
        rows_left = rows_left.saturating_sub(rows);
        if path.iter().any(|p| !(p.0.is_finite() && p.1.is_finite())) {
            continue;
        }
        let (Some(first), Some(last)) = (path.first(), path.last()) else { continue };
        if within(&corners, *first) || within(&corners, *last) {
            continue;
        }
        let near = path.windows(2).filter_map(|leg| Some(distance(middle, *leg.first()?, *leg.get(1)?))).fold(f64::INFINITY, f64::min);
        if near <= reach {
            found.push((near, line.place, &line.sheet, Landing { connector: line.id, leg: place::leg_of(&path, middle) }));
        }
    }
    // The nearest first, and of two as near the topmost (the later in the page's order).
    found.shared_sort_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)));
    for (_, _, sheet, mut landing) in found {
        if crate::draw::layers::first_locked(doc, page, &[landing.connector])?.is_none() {
            // A curve has no legs, though the line between its ends may look like one.
            landing.leg = landing.leg.filter(|_| line_points(&reader, page, sheet).is_some());
            return Ok(Some(landing));
        }
    }
    Ok(None)
}

/// Shape `id` of page `page` has just been dropped or moved where it is: splits the connector it landed on, with new `ID`s above `above` and
/// every `ID` of the page. `Ok(None)` when there is nothing to split; the document is changed only when the whole split works. `is_new` says that the shape was dropped: what a new BPMN shape
/// lacks is no reason yet to refuse the two parts of a flow.
pub(crate) fn on_arrive(doc: &mut Document, page: u32, (id, is_new): (u32, bool), above: u32) -> Result<Option<Split>, Problem> {
    let Some(landing) = landed_on(doc, page, id)? else { return Ok(None) };
    flow_gate::split(doc, page, landing.connector, id, is_new)?;
    let at = require_shape_indexed(doc, page, id)?;
    if points_only_at(&Reader::new(doc), &at) {
        return Err(Problem::bad(format!("shape {id} takes glue at its connection points only: name one, or give a place")));
    }
    let mut trial = doc.clone();
    place::put_on_line(&mut trial, page, id, &landing);
    let split = split(&mut trial, page, id, landing.connector, above)?;
    *doc = trial;
    Ok(Some(split))
}

/// Whether connector `cut`, cut at a shape, is one of DiaCraft's whose route is kept by its setting and not by being a drawn line.
fn reroutes_after_a_cut(doc: &Document, page: u32, cut: u32) -> bool {
    let reader = Reader::new(doc);
    reader.find(page, cut).is_some_and(|at| {
        let sheet = SheetRef::Shape(at.clone());
        reader.is_routed(&sheet) && con_fixed(&reader, &sheet) && !keeps_its_path(&reader, &at)
    })
}

/// Splits connector `cut` at shape `at`.
fn split(doc: &mut Document, page: u32, at: u32, cut: u32, above: u32) -> Result<Split, Problem> {
    let before = doc.clone();
    let old_end = connector_info(doc, page, cut).end;
    let [_, by_guides] = crate::snap::hold::held_ends(doc, page, cut);
    let (end_at, own_text) = {
        let reader = Reader::new(doc);
        let shape = require_shape(doc, page, cut)?;
        let sheet = SheetRef::Shape(shape.clone());
        let held = doc.shape(&shape).is_some_and(|s| s.text.is_some());
        ((reader.number(&sheet, "EndX"), reader.number(&sheet, "EndY")), held)
    };
    // The second part: a copy of the connector where it is, its own text left on the first.
    let pasted = crate::draw::clipboard::duplicate_shapes(doc, page, &[cut], (0.0, 0.0), above)?;
    let added = *pasted.ids.first().ok_or_else(|| Problem::failed("the copy of the connector was not made"))?;
    if own_text {
        crate::draw::text_edit::set_text(doc, page, added, "")?;
    }
    // The second part ends where the first ended, glued there as it was; then each begins or ends at the shape.
    glue_end_as(doc, page, added, Which::End, old_end, end_at)?;
    glue_whole_unsettled(doc, page, cut, Which::End, at)?;
    glue_whole_unsettled(doc, page, added, Which::Begin, at)?;
    // The cut connector's end is elsewhere by a change of its glue and not by a move: one of ours that keeps its route is given a new one, as the new part is.
    let again: &[u32] = if reroutes_after_a_cut(doc, page, cut) { &[cut] } else { &[] };
    crate::draw::settle::settle_forced(doc, &before, page, &[cut, added], &[], again)?;
    // An end that guides held is held again, on the second part.
    if let Some(guides) = by_guides {
        crate::snap::hold::hold_end(doc, page, added, Which::End, guides)?;
    }
    Ok(Split { cut, added })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/connect/connector_split/tests.rs"]
mod tests;
