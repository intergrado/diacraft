//! Guides: the shapes a person drags out of a ruler to lay a drawing out along, and the guide points dragged out of the corner where the rulers meet
//! (`docs/commands/page.md`, "Guides").
//!
//! A guide is a page shape with `Type="Guide"` whose geometry is one `InfiniteLine` row along its own x axis, so a
//! vertical guide is a turned shape; its `NonPrinting` and `ShapePermeable` cells keep it
//! out of prints and of connectors' way, and a page's extents leave it out. A guide point
//! has its pin at the point and no `Geometry` section, and a shape snaps to it on both axes at once; a file's `Guide`
//! shape is a point when it has no `Geometry` section and no width (`super::page`). **Glue to a guide** is [`super::hold`]: a shape held by its
//! `Alignment` cells and a `Connect` row follows the guide by
//! recalculation when [`move_guide`] or [`move_guide_point`] writes its pin, and is released where it is when the guide is deleted.
//! A guide's own `LockMoveX` and `LockMoveY` hold the axes of a move asked for: a held axis is not written, and is told.

mod guide_moved;
mod guide_point_info;
mod move_together;
mod pin_move;
mod slanted_guide_info;
mod turn;

pub use guide_moved::GuideMoved;
pub use guide_point_info::GuidePointInfo;
pub use slanted_guide_info::SlantedGuideInfo;

pub(crate) use pin_move::move_guide_pin;
pub(crate) use turn::{GuideTurn, is_slanted, turn_guide};

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Owner, Row, Section, Shape, ShapeRef, ShapeType, Sheet, SheetRef, Value};

use super::grid::Axis;
use super::page::{GuideLine, GuidePoint, MAX_GUIDES, SlantedGuide, SnapPage};
use crate::draw::guard_hold::Guarded;
use crate::draw::move_lock::{Held, MoveLock, held_one};
use crate::draw::{Problem, Reader, angle_text, checked, page_mut, require_page, settle, units_per_inch, write_length};
use crate::stencil::number_text;

/// A guide, for the commands: its `ID`, its axis, its place and its pin in paper inches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GuideInfo {
    pub id: u32,
    pub axis: Axis,
    pub at: f64,
    /// (`PinX`, `PinY`).
    pub pin: (f64, f64),
}

/// The guides of a page: the lines that lie along an axis, the lines at any other angle, the points, and how many guides were left out (past the cap, or with no line that can be read).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PageGuides {
    pub lines: Vec<GuideInfo>,
    pub slanted: Vec<SlantedGuideInfo>,
    pub points: Vec<GuidePointInfo>,
    pub left_out: usize,
}

/// A guide of a page: a line along an axis, a line at any other angle or a point.
enum Found {
    Line(GuideLine),
    Slanted(SlantedGuide),
    Point(GuidePoint),
}

fn length(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n))).with_unit("IN")
}

fn plain(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n)))
}

fn put(cells: &mut std::collections::BTreeMap<CellName, Cell>, name: &str, cell: Cell) {
    cells.insert(CellName::new(name), cell);
}

/// The cells every guide holds, with its pin at `pin` (drawing units) and turned by `angle` radians: what a line and a point share (
/// ours: no specification gives the cells of a guide a person makes). `PinX` and `PinY`; `Width` and `Height` 0 (it covers no area); `LocPinX` and
/// `LocPinY` 0 (the pin is the geometry's origin); `Angle`; the flips 0; and `NonPrinting`, `ShapePermeableX`, `ShapePermeableY` and
/// `ShapePermeablePlace` of 1, written on the shape itself because a new drawing has no guide style to give them. Its style links are the root
/// style's.
fn guide_sheet(pin: (f64, f64), angle: f64) -> Sheet {
    let mut sheet = Sheet { links: diacraft_doc::Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    let cells = &mut sheet.cells;
    put(cells, "PinX", length(pin.0));
    put(cells, "PinY", length(pin.1));
    put(cells, "Width", length(0.0));
    put(cells, "Height", length(0.0));
    put(cells, "LocPinX", length(0.0));
    put(cells, "LocPinY", length(0.0));
    // Thirteen places, as a file holds an angle: at nine, a quarter turn tilts the line by 3E-10, which a shape held to it far up the page follows
    // (`INTERSECTX` works with the angle as written: 1E-7 inch at 500 inches).
    put(cells, "Angle", Cell::constant(Value::from_text(&angle_text(angle))).with_unit("RAD"));
    for flat in ["FlipX", "FlipY"] {
        put(cells, flat, plain(0.0));
    }
    for flag in ["NonPrinting", "ShapePermeableX", "ShapePermeableY", "ShapePermeablePlace"] {
        put(cells, flag, plain(1.0));
    }
    sheet
}

/// The guide shape `id` along `axis` at `at` drawing units (a vertical guide is at x = `at`, a level one at y = `at`): a horizontal guide's pin is at
/// the page's left edge, and a vertical guide's, turned a quarter turn, at its bottom edge; one `Geometry` section of `NoFill` 1 and `NoSnap` 1
/// (nothing snaps to the guide's own path: it is a guide, snapped to as one) and the `InfiniteLine` row.
pub(crate) fn guide_shape(id: u32, axis: Axis, at: f64) -> Shape {
    let (pin, angle) = match axis {
        Axis::X => ((at, 0.0), std::f64::consts::FRAC_PI_2),
        Axis::Y => ((0.0, at), 0.0),
    };
    let mut sheet = guide_sheet(pin, angle);
    let mut section = Section::new("Geometry", Some(0));
    for (flag, value) in [("NoFill", 1.0), ("NoLine", 0.0), ("NoShow", 0.0), ("NoSnap", 1.0), ("NoQuickDrag", 0.0)] {
        put(&mut section.cells, flag, plain(value));
    }
    let mut row = Row { ix: Some(1), row_type: Some(Arc::from("InfiniteLine")), ..Row::default() };
    for (name, n) in [("X", 0.0), ("Y", 0.0), ("A", 1.0), ("B", 0.0)] {
        put(&mut row.cells, name, length(n));
    }
    section.rows.push(Arc::new(row));
    sheet.sections.push(Arc::new(section));
    Shape { kind: ShapeType::Guide, sheet: Arc::new(sheet), ..Shape::new(id) }
}

/// The guide point shape `id` at `at` drawing units: its pin there, no size, no turn and **no `Geometry` section**, as the reference application's
/// sheet of one shows; the flips and the four flags are written as a line guide's are (ours).
pub(crate) fn guide_point_shape(id: u32, at: (f64, f64)) -> Shape {
    Shape { kind: ShapeType::Guide, sheet: Arc::new(guide_sheet(at, 0.0)), ..Shape::new(id) }
}

/// The `ID` of a new guide on `page`, above every `ID` on it and above `above`; refused where the page holds as many guides, or shapes, as it may.
fn new_guide_id(doc: &Document, page: u32, above: u32) -> Result<u32, Problem> {
    new_guide_ids(doc, page, above, 1)
}

/// The `ID` of the first of `n` new guides on `page`, which take `n` whole numbers one after the other above every `ID` on it and above `above`; refused where the page would
/// hold more guides, or shapes, than it may.
fn new_guide_ids(doc: &Document, page: u32, above: u32, n: usize) -> Result<u32, Problem> {
    let existing = SnapPage::read(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    if existing
        .guides
        .len()
        .saturating_add(existing.slanted.len())
        .saturating_add(existing.points.len())
        .saturating_add(existing.guides_left_out)
        .saturating_add(n)
        > MAX_GUIDES
    {
        return Err(Problem::failed(format!("a page holds at most {MAX_GUIDES} guides")));
    }
    let (highest, count) = crate::draw::page_stats(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    if count.saturating_add(n) > diacraft_doc::MAX_SHAPES_PER_PAGE {
        return Err(Problem::failed(format!("a page holds at most {} shapes", diacraft_doc::MAX_SHAPES_PER_PAGE)));
    }
    let first = highest.max(above).checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left on the page"))?;
    let last = u32::try_from(n.saturating_sub(1)).ok().and_then(|more| first.checked_add(more));
    last.map(|_| first).ok_or_else(|| Problem::failed("no shape ids are left on the page"))
}

/// The pin of a new guide ([`guide_shape`]) along `axis` at `at` paper inches.
fn pin_of_new(axis: Axis, at: f64) -> (f64, f64) {
    if axis == Axis::X { (at, 0.0) } else { (0.0, at) }
}

/// Adds a guide along `axis` at `at` paper inches to a page; its `ID` is above every `ID` on the page and above `above`. → the guide.
pub fn add_guide(doc: &mut Document, page: u32, axis: Axis, at: f64, above: u32) -> Result<GuideInfo, Problem> {
    require_page(doc, page)?;
    let k = units_per_inch(doc, page);
    let at = checked("at", at)?;
    let drawing = checked("at", at * k)?;
    let id = new_guide_id(doc, page, above)?;
    page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?.push_shape(Arc::new(guide_shape(id, axis, drawing)));
    Ok(GuideInfo { id, axis, at, pin: pin_of_new(axis, at) })
}

/// Adds a guide along `axis` at each of `ats` paper inches to a page, in one pass over it: the `ID`s are whole numbers one after the other above every `ID` on the page and above
/// `above`, in the order of `ats`. Nothing is added when the page cannot take them all. → the guides.
pub(crate) fn add_guides(doc: &mut Document, page: u32, axis: Axis, ats: &[f64], above: u32) -> Result<Vec<GuideInfo>, Problem> {
    require_page(doc, page)?;
    let k = units_per_inch(doc, page);
    let mut drawing = Vec::with_capacity(ats.len());
    for at in ats {
        drawing.push((checked("at", *at)?, checked("at", at * k)?));
    }
    let first = new_guide_ids(doc, page, above, ats.len())?;
    let shapes = page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?;
    let mut out = Vec::with_capacity(drawing.len());
    for (id, (at, units)) in (first..).zip(drawing) {
        shapes.push_shape(Arc::new(guide_shape(id, axis, units)));
        out.push(GuideInfo { id, axis, at, pin: pin_of_new(axis, at) });
    }
    Ok(out)
}

/// Adds a guide point at (`x`, `y`) paper inches to a page; its `ID` is above every `ID` on the page and above `above`. → the point.
pub fn add_guide_point(doc: &mut Document, page: u32, x: f64, y: f64, above: u32) -> Result<GuidePointInfo, Problem> {
    require_page(doc, page)?;
    let k = units_per_inch(doc, page);
    let (x, y) = (checked("x", x)?, checked("y", y)?);
    let drawing = (checked("x", x * k)?, checked("y", y * k)?);
    let id = new_guide_id(doc, page, above)?;
    page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?.push_shape(Arc::new(guide_point_shape(id, drawing)));
    Ok(GuidePointInfo { id, x, y })
}

/// The top-level guide `id` of a page: its path, and what it is.
fn find_guide(doc: &Document, page: u32, id: u32) -> Result<(diacraft_doc::ShapeRef, Found), Problem> {
    require_page(doc, page)?;
    let snap = SnapPage::read(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    let found = snap
        .guides
        .iter()
        .find(|g| g.id == id)
        .map(|g| Found::Line(*g))
        .or_else(|| snap.slanted.iter().find(|g| g.id == id).map(|g| Found::Slanted(*g)))
        .or_else(|| snap.points.iter().find(|p| p.id == id).map(|p| Found::Point(*p)))
        .ok_or_else(|| Problem::bad(format!("page {page} has no guide {id}")))?;
    let at = doc
        .find_shape(Owner::Page(page), id)
        .filter(|at| {
            doc.page(page)
                .and_then(|p| at.path.first().and_then(|i| p.shapes.get(usize::try_from(*i).ok()?)).map(|s| s.kind == ShapeType::Guide))
                .unwrap_or(false)
        })
        .ok_or_else(|| Problem::bad(format!("page {page} has no guide {id}")))?;
    Ok((at, found))
}

/// What the move locks and guards of the guide at `at` leave of a move by `by` drawing units: the distance, what the locks held of it,
/// and, added to `guarded`, the cells the guards kept.
fn hold_guide(doc: &Document, at: &ShapeRef, id: u32, by: (f64, f64), guarded: &mut Guarded) -> ((f64, f64), Option<Held>) {
    let reader = Reader::new(doc);
    let sheet = SheetRef::Shape(at.clone());
    let (kept, axes) = MoveLock::of(&reader, &sheet).hold(by);
    let guard =
        MoveLock { x: kept.0 != 0.0 && guarded.keeps(&reader, &sheet, id, "PinX"), y: kept.1 != 0.0 && guarded.keeps(&reader, &sheet, id, "PinY") };
    (guard.hold(kept).0, axes.any().then(|| held_one(doc, at, id, axes, kept == (0.0, 0.0))))
}

/// Moves a line guide to `at` paper inches along its axis: its pin moves by the difference, so that a guide that came from a file moves as it is. → whether
/// it moved (a guide already there is not touched, and one its lock holds neither).
pub fn move_guide(doc: &mut Document, page: u32, id: u32, at: f64) -> Result<GuideMoved, Problem> {
    let at = checked("at", at)?;
    let (path, found) = find_guide(doc, page, id)?;
    let line = match found {
        Found::Line(line) => line,
        Found::Slanted(_) => return Err(Problem::bad(format!("guide {id} is neither level nor upright: move it with `x` and `y`"))),
        Found::Point(_) => return Err(Problem::bad(format!("guide {id} is a guide point: move it with `x` and `y`"))),
    };
    let k = units_per_inch(doc, page);
    let delta = checked("at", (at - line.at) * k)?;
    if delta == 0.0 {
        return Ok(GuideMoved::default());
    }
    let by = if line.axis == Axis::X { (delta, 0.0) } else { (0.0, delta) };
    let mut guarded = Guarded::default();
    let (kept, held) = hold_guide(doc, &path, id, by, &mut guarded);
    if held.is_some() || kept == (0.0, 0.0) {
        return Ok(GuideMoved { moved: false, locked: held.into_iter().collect(), guarded });
    }
    let before = doc.clone();
    let sheet = SheetRef::Shape(path);
    let cell = if line.axis == Axis::X { "PinX" } else { "PinY" };
    let now = Reader::new(doc).number(&sheet, cell);
    write_length(doc, &sheet, cell, checked(cell, now + delta)?)?;
    settle(doc, &before, page, &[id], &[])?;
    Ok(GuideMoved { moved: true, ..GuideMoved::default() })
}

/// Moves a guide point, or the pin of a guide that is neither level nor upright, to (`x`, `y`) paper inches: the pin moves by the difference on the axes its locks leave free, a line keeps
/// its angle, and the shapes held to it follow. → whether it moved.
pub fn move_guide_point(doc: &mut Document, page: u32, id: u32, x: f64, y: f64) -> Result<GuideMoved, Problem> {
    let (x, y) = (checked("x", x)?, checked("y", y)?);
    let (path, found) = find_guide(doc, page, id)?;
    let from = match found {
        Found::Point(point) => point.at,
        Found::Slanted(line) => line.pin,
        Found::Line(_) => return Err(Problem::bad(format!("guide {id} is a line: move it with `at`"))),
    };
    let k = units_per_inch(doc, page);
    let by = (checked("x", (x - from.0) * k)?, checked("y", (y - from.1) * k)?);
    if by == (0.0, 0.0) {
        return Ok(GuideMoved::default());
    }
    let mut guarded = Guarded::default();
    let (kept, held) = hold_guide(doc, &path, id, by, &mut guarded);
    let locked: Vec<Held> = held.into_iter().collect();
    if kept == (0.0, 0.0) {
        return Ok(GuideMoved { moved: false, locked, guarded });
    }
    let before = doc.clone();
    let sheet = SheetRef::Shape(path);
    for (cell, delta) in [("PinX", kept.0), ("PinY", kept.1)].into_iter().filter(|(_, delta)| *delta != 0.0) {
        let now = Reader::new(doc).number(&sheet, cell);
        write_length(doc, &sheet, cell, checked(cell, now + delta)?)?;
    }
    settle(doc, &before, page, &[id], &[])?;
    Ok(GuideMoved { moved: true, locked, guarded })
}

/// Moves the guides `ids` of a page by one offset (`dx`, `dy`, paper inches): a guide point and a line that is neither level nor upright by both, any other line across its own direction
/// only (a vertical one by `dx`, a level one by `dy`; what lies along it moves nothing). The page is read once for where each guide is now, the pins are written together and the page settled once. A shape held to a guide
/// follows it, as a move of that guide alone has it; a guide whose pin follows others that move with it keeps its formula, and one that does not follow by the whole offset is
/// written its place. A guide whose lock holds an axis is not written there and keeps its formula. One that is not a guide of the page refuses the whole. → what moved and what was held.
pub(crate) fn move_guides(doc: &mut Document, page: u32, ids: &[u32], dx: f64, dy: f64) -> Result<GuideMoved, Problem> {
    let (dx, dy) = (checked("dx", dx)?, checked("dy", dy)?);
    require_page(doc, page)?;
    let snap = SnapPage::read(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    let lines: HashMap<u32, GuideLine> = snap.guides.iter().map(|g| (g.id, *g)).collect();
    // The guides that move both ways: the points, and the lines along no axis.
    let free: HashSet<u32> = snap.points.iter().map(|p| p.id).chain(snap.slanted.iter().map(|g| g.id)).collect();
    if let Some(missing) = ids.iter().find(|id| !lines.contains_key(id) && !free.contains(id)) {
        return Err(Problem::bad(format!("page {page} has no guide {missing}")));
    }
    move_together::move_together(doc, page, ids, &lines, &free, (dx, dy))
}

/// Deletes a guide, a line or a point. **The shapes held to it stay where they are**, no longer held but by the other guide of a crossing: `hold::release_holders` writes the values their alignment cells hold in place of the
/// formulas that name the guide and takes out their rows, as `shape.delete` of the guide does (the square stayed where it was, and one Undo brought
/// the hold back, which the undo step does by restoring the drawing). Nothing is refused for the shapes.
pub fn delete_guide(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    delete_guides(doc, page, &[id])
}

/// Deletes the guides `ids` of a page together, all or none: guide points and lines, each named once however often `ids` names it. The page is read once and
/// walked once for the glue, whatever the number of guides. One that is not a guide of the page refuses the whole. The shapes held to any of them stay where they are, released,
/// as [`delete_guide`] says.
pub fn delete_guides(doc: &mut Document, page: u32, ids: &[u32]) -> Result<(), Problem> {
    require_page(doc, page)?;
    let snap = SnapPage::read(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    let known: HashSet<u32> =
        snap.guides.iter().map(|g| g.id).chain(snap.slanted.iter().map(|g| g.id)).chain(snap.points.iter().map(|p| p.id)).collect();
    if let Some(missing) = ids.iter().find(|id| !known.contains(id)) {
        return Err(Problem::bad(format!("page {page} has no guide {missing}")));
    }
    let wanted: HashSet<u32> = ids.iter().copied().collect();
    let before = doc.clone();
    // The shapes held to a guide stay where they are, released, so that no formula names a shape that is gone; a row that names a guide and no cell does goes too.
    let mut released = super::hold::release_holders(doc, page, &wanted, &wanted)?;
    if let Some(part) = doc.page(page)
        && part.connects.iter().any(|c| wanted.contains(&c.to_sheet))
    {
        let kept = part.connects.iter().filter(|c| !wanted.contains(&c.to_sheet)).cloned().collect();
        page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?.connects = diacraft_doc::Connects::from_vec(kept);
        released = true;
    }
    let part = doc.page(page).ok_or_else(|| Problem::failed("the page went away"))?;
    let mut at: Vec<usize> = part
        .shapes
        .iter()
        .enumerate()
        .filter(|(_, shape)| shape.kind == ShapeType::Guide && !shape.del && wanted.contains(&shape.id))
        .map(|(i, _)| i)
        .collect();
    // From the last: a shape taken out moves the ones after it up.
    at.reverse();
    let part = page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?;
    for index in at {
        part.remove_shape(index).ok_or_else(|| Problem::failed("a guide went away"))?;
    }
    // What the release wrote is worked out with the rest of the edit, as a deletion of a shape does it.
    if released {
        settle(doc, &before, page, &[], &[])?;
    }
    Ok(())
}

/// The guides of a page, in paper inches.
pub(crate) fn read_guides(doc: &Document, page: u32) -> Option<PageGuides> {
    let snap = SnapPage::read(doc, page)?;
    Some(PageGuides {
        lines: lines_with_pins(doc, page, &snap.guides),
        slanted: snap.slanted.iter().copied().map(SlantedGuideInfo::from).collect(),
        points: snap.points.iter().copied().map(GuidePointInfo::from).collect(),
        left_out: snap.guides_left_out,
    })
}

/// The line guides `lines` of a page with their pins, read in one pass over the page's top-level shapes.
fn lines_with_pins(doc: &Document, page: u32, lines: &[GuideLine]) -> Vec<GuideInfo> {
    let mut at: HashMap<u32, u32> = HashMap::new();
    if let Some(p) = doc.page(page) {
        for (i, shape) in p.shapes.iter().enumerate().filter(|(_, s)| s.kind == ShapeType::Guide) {
            if let Ok(i) = u32::try_from(i) {
                at.entry(shape.id).or_insert(i);
            }
        }
    }
    let (reader, k) = (Reader::new(doc), units_per_inch(doc, page));
    lines
        .iter()
        .map(|g| {
            let pin = at.get(&g.id).map_or_else(
                || pin_of_new(g.axis, g.at),
                |i| {
                    let sheet = SheetRef::Shape(ShapeRef::top(Owner::Page(page), *i));
                    (reader.number(&sheet, "PinX") / k, reader.number(&sheet, "PinY") / k)
                },
            );
            GuideInfo { id: g.id, axis: g.axis, at: g.at, pin }
        })
        .collect()
}

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../unit-tests/crates/engine/src/snap/guides/seams.rs"]
pub mod seams;
