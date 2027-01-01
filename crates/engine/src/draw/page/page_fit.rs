//! Auto Size: a page that grows by itself, a tile of its printer paper at a time, when a shape is put or moved past its edge
//! (and its V1).
//!
//! [`fit_page`] is called inside the edit of a command that puts a shape somewhere or changes where it reaches, so the growth is part of its one undo
//! step, with the shapes the command named or made and no other. A connector counts by its route, and after the last route of the edit
//! [`fit_routed`] takes in the connectors the edit routed (`edit_growth.rs`). The rules are in `docs/commands/page.md`, "Auto Size": the growth by whole tiles,
//! the shapes carried when the page grows on the left or the bottom, as its origin is its lower-left corner
//! (`draw::settle::settle_kept`), and the limits ([`MAX_PAGE_INCHES`], [`MAX_COORD`], [`MAX_SHIFT_SHAPES`]). With Auto Size off
//! the hook reads two cells; with it on it finds the shapes (one by the session's index of the page, `page_index.rs`, several by one walk) and writes
//! two cells. The first growth also writes the way the sheet is held and, for a paper that the page's size said, `PaperKind`.
//!
//! The other way, a page lets go of the sheets at its edges that hold nothing (`shrink.rs`), once at the end of the step of each edit.

mod edit_growth;
mod followers;
mod grown;
mod no_length;
mod sheet_way;
mod shrink;
mod span;
mod work;
mod zero;

pub(crate) use edit_growth::{ask_route_growth, begin_route_growth, end_route_growth, grown_so_far, note_routed_connectors, note_typing};
pub(crate) use grown::Grown;
pub(in crate::draw) use shrink::make_whole;
pub(crate) use shrink::shrink_pages;
pub(in crate::draw) use span::Span;
use std::collections::HashSet;

use diacraft_calc::Changes;
use diacraft_doc::formula_glue::pins_on_points;
use diacraft_doc::{CellAddr, CellEdit, CellWrite, Document, Owner, Resolver, SectionKey, ShapeRef, SheetRef, Value, WriteOrigin, WriteOutcome};
use diacraft_render::print::{Cut, PrintSetup};
use edit_growth::note_grown;
use followers::{Carried, kept_by_formula};
use grown::Added;
use no_length::NoLength;
use sheet_way::SheetWay;
use work::Work;

use crate::draw::auto_size::{auto_size_on, format_sheet};
use crate::draw::connector_split::is_connector;
use crate::draw::group::glued_ends;
use crate::draw::hand::base_route_within;
use crate::draw::lift::{Affine, Lift, lift_keeping};
use crate::draw::page_setup::{Geometry, MAX_PAGE_INCHES, geometry};
use crate::draw::paper::{Orientation, assumed_paper};
use crate::draw::read::Reader;
use crate::draw::reroute::MAX_CROSSING_ROWS;
use crate::draw::route::P;
use crate::draw::scan::scan;
use crate::draw::settle::settle_kept;
use crate::draw::{MAX_COORD, Problem};
use crate::snap::geometry::{PathBox, path_box};
use crate::stencil::number_text;

/// Most top-level shapes a growth on the left or the bottom carries.
pub const MAX_SHIFT_SHAPES: usize = 20_000;

/// Most rows that one growth reads of the routes too costly to draw in full, over all its connectors: a hundred routes of the most rows that are read of one.
const MAX_GROWTH_ROWS: usize = 100 * MAX_CROSSING_ROWS;

/// A shape's box within this many drawing units of the page's edge is not past it.
pub(in crate::draw) const EDGE: f64 = 1.0e-6;

/// How many sheets to add on each side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Sheets {
    left: u32,
    right: u32,
    bottom: u32,
    top: u32,
}

/// How many whole sheets of `sheet` take in `over` (drawing units past an edge): none for nothing, and `u32::MAX` for more than anything may have.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the sheets are a finite count from 0 to u32::MAX")]
fn sheets_for(over: f64, sheet: f64) -> u32 {
    if over.is_nan() || over <= EDGE {
        return 0;
    }
    let n = ((over - EDGE) / sheet).ceil();
    if n.is_finite() && n <= f64::from(u32::MAX) { n as u32 } else { u32::MAX }
}

/// The sheets to add before and after on one axis, none when the page would pass its limits.
fn axis(low: f64, high: f64, length: f64, (sheet, k): (f64, f64), may_shift: bool) -> (u32, u32) {
    let before = if may_shift { sheets_for(-low, sheet) } else { 0 };
    let after = sheets_for(high - length, sheet);
    if before == 0 && after == 0 {
        return (0, 0);
    }
    let total = length + (f64::from(before) + f64::from(after)) * sheet;
    if total / k > MAX_PAGE_INCHES || total > MAX_COORD { (0, 0) } else { (before, after) }
}

/// The corners of the route of the connector `sheet`, its jumps left out. `None` for a route that is no path of lines, and for one of more than [`MAX_CROSSING_ROWS`] rows or of more than
/// `rows_left`, which is not read: what it reads is taken off `rows_left`.
fn route_corners(reader: &Reader<'_>, sheet: &SheetRef, rows_left: &mut usize) -> Option<Vec<P>> {
    let rows = reader.resolver().rows_held(sheet, &SectionKey::new("Geometry", Some(0)))?;
    if rows > MAX_CROSSING_ROWS {
        return None;
    }
    *rows_left = rows_left.checked_sub(rows)?;
    base_route_within(reader, sheet, &reader.pose(sheet), rows).ok().flatten()
}

/// The points that hold what Auto Size measures of the shape at `at`, at `k` drawing units to a paper inch: its frame's corners, and for a connector the box
/// round its route, its line ends and its text left out. `work` is what is left of the look's work.
fn extent(reader: &Reader<'_>, doc: &Document, at: &ShapeRef, k: f64, work: &mut Work) -> Vec<P> {
    let sheet = SheetRef::Shape(at.clone());
    if !(reader.is_one_d(&sheet) && is_connector(reader, &sheet)) {
        return reader.corners(at).to_vec();
    }
    match path_box(reader, doc, at, k, &mut work.budget) {
        PathBox::Box(r) => vec![(r.x0 * k, r.y0 * k), (r.x1 * k, r.y1 * k)],
        // A route too costly to draw in full is measured by its corners, and one too long to read by its frame.
        PathBox::Cut => {
            work.cut = true;
            route_corners(reader, &sheet, &mut work.rows_left).unwrap_or_else(|| reader.corners(at).to_vec())
        }
        PathBox::Nothing => reader.corners(at).to_vec(),
    }
}

/// The box that holds the shapes in `found` on the page: (lowest x, lowest y) and (highest x, highest y). `None` for none.
fn bounds<'a>(reader: &Reader<'_>, doc: &Document, found: impl Iterator<Item = &'a ShapeRef>, k: f64) -> Option<(P, P)> {
    let mut out: Option<(P, P)> = None;
    let mut work = Work::new();
    for at in found {
        let points = extent(reader, doc, at, k, &mut work);
        if points.iter().any(|(x, y)| !(x.is_finite() && y.is_finite())) {
            continue;
        }
        for (x, y) in points {
            out = Some(match out {
                None => ((x, y), (x, y)),
                Some((lo, hi)) => ((lo.0.min(x), lo.1.min(y)), (hi.0.max(x), hi.1.max(y))),
            });
        }
    }
    out
}

/// One sheet of the page's paper as Auto Size holds it, in paper inches: the way `PrintPageOrientation` says, **upright** where the page says none, and the way the page is
/// where it says another number.
fn sheet_held(reader: &Reader<'_>, page: u32, g: &Geometry) -> (f64, f64) {
    if let Some(format) = format_sheet(reader, page, g) {
        return format;
    }
    let (width, height) = (g.paper.width, g.paper.height);
    if says_no_way(reader, page, g) { (width.min(height), width.max(height)) } else { (width, height) }
}

/// Whether the page says nothing of the way its paper is held.
fn says_no_way(reader: &Reader<'_>, page: u32, g: &Geometry) -> bool {
    !g.paper.orientation_set && !reader.is_set(&SheetRef::Page(page), &CellAddr::direct("PrintPageOrientation"))
}

/// The sheets of the page across and down, in drawing units: the paper (`PaperKind`) held as [`sheet_held`] says, each less both
/// margins (margins that leave no room are left out), at the print scale, or at 100% for a print that fits sheets, whose scale follows the size, times the
/// page's drawing units per paper inch. `None` for numbers no sheet has.
fn sheet_ways(reader: &Reader<'_>, page: u32, g: &Geometry) -> Option<(SheetWay, SheetWay)> {
    let setup = &PrintSetup::of(reader.doc(), page)?;
    let cut = Cut::new(sheet_held(reader, page, g), setup).usable();
    let scale = if setup.fit { 1.0 } else { setup.scale_x };
    Some((SheetWay::of(cut.across, scale, g.k)?, SheetWay::of(cut.down, scale, g.k)?))
}

/// How much further along the page each of its sheets starts, across and up, in drawing units. `None` for a page with no size, and for numbers no sheet has.
pub(in crate::draw) fn sheet_steps(doc: &Document, page: u32) -> Option<P> {
    let reader = Reader::new(doc);
    let (across, down) = sheet_ways(&reader, page, &geometry(doc, &reader, page).ok()?)?;
    Some((across.step, down.step))
}

/// Whether the page is a count of whole sheets of its paper each way. `true` for a page that has no sheet to count.
pub(crate) fn whole_sheets(doc: &Document, page: u32) -> bool {
    let reader = Reader::new(doc);
    let ways = geometry(doc, &reader, page).ok().and_then(|g| sheet_ways(&reader, page, &g).map(|ways| (g, ways)));
    ways.is_none_or(|(g, (across, down))| across.is_whole(g.width) && down.is_whole(g.height))
}

/// What the page needs to take in the shapes `ids`: the tiles to add on each side and one tile's size. `None` when Auto Size is off
/// or the page needs nothing.
fn plan(doc: &Document, page: u32, ids: &[u32], whatever_auto_size_says: bool) -> Option<(Sheets, (f64, f64))> {
    if ids.is_empty() {
        return None;
    }
    let reader = Reader::new(doc);
    if !whatever_auto_size_says && !auto_size_on(&reader, &SheetRef::Page(page)) {
        return None;
    }
    let g = geometry(doc, &reader, page).ok()?;
    let (across, down) = sheet_ways(&reader, page, &g)?;
    let (sheet_w, sheet_h) = (across.step, down.step);
    // One shape (a drop's) is asked of the index of the page, which reads the chunk it is in; many are found in one walk of the page.
    let found: Vec<ShapeRef> = match ids {
        [one] => crate::draw::page_index::find_shape(doc, page, *one).into_iter().collect(),
        _ => scan(doc, page, &ids.iter().copied().collect::<HashSet<u32>>()).ok()?.found.into_values().collect(),
    };
    let (low, high) = bounds(&reader, doc, found.iter(), g.k)?;
    let may_shift = doc.page(page)?.shapes.len() <= MAX_SHIFT_SHAPES;
    let (left, right) = axis(low.0, high.0, g.width, (sheet_w, g.k), may_shift);
    let (bottom, top) = axis(low.1, high.1, g.height, (sheet_h, g.k), may_shift);
    let sheets = Sheets { left, right, bottom, top };
    (sheets != Sheets { left: 0, right: 0, bottom: 0, top: 0 }).then_some((sheets, (sheet_w, sheet_h)))
}

/// Carries every top-level shape of the page by `by`, and works out again what reads where they are, with the cells `also` that the caller wrote. No route is made again, and
/// each connector draws what it drew. A shape whose place a formula takes from another shape goes with that one, and keeps its formula ([`followers`]). → whether a cell was written.
pub(in crate::draw) fn carry_contents(doc: &mut Document, page: u32, by: P, also: Vec<(SheetRef, CellAddr)>) -> Result<bool, Problem> {
    let no_length = NoLength::read(doc, page, by)?;
    let mut cells = also;
    shift_contents(doc, page, by, &mut cells)?;
    if cells.is_empty() {
        return Ok(false);
    }
    settle_kept(doc, page, &Changes { cells, ..Changes::default() })?;
    no_length.keep(doc, page)?;
    Ok(true)
}

/// Carries every top-level shape of the page by (`dx`, `dy`), and adds the cells written, for the recalculation, to those in `changed`.
fn shift_contents(doc: &mut Document, page: u32, (dx, dy): P, changed: &mut Vec<(SheetRef, CellAddr)>) -> Result<(), Problem> {
    let tops = doc.page(page).ok_or_else(|| Problem::failed("the page went away"))?.shapes.len();
    if tops > MAX_SHIFT_SHAPES {
        return Err(Problem::failed("the page holds too many shapes to be carried"));
    }
    // A shape held to guides is carried by its guides, which are carried: its pins are left to them.
    let (held, by_guides) = crate::snap::hold::shift_holds(doc, page, (dx, dy))?;
    changed.extend(by_guides);
    changed.extend(crate::snap::hold::shift_held_ends(doc, page, (dx, dy))?);
    let mut items: Vec<Lift> = Vec::with_capacity(tops);
    if let Some(p) = doc.page(page) {
        // One whose pin is glued to a point of another shape is carried by that shape: the formulas of its pin stay and are worked out again.
        let on_points = pins_on_points(&Resolver::new(doc), p);
        for (place, shape) in p.shapes.iter().enumerate() {
            let place = u32::try_from(place).map_err(|_| Problem::failed("too many shapes"))?;
            if held.contains(&shape.id) {
                continue;
            }
            if on_points.contains(&shape.id) {
                let sheet = SheetRef::Shape(ShapeRef { owner: Owner::Page(page), path: vec![place] });
                changed.extend(["PinX", "PinY"].map(|name| (sheet.clone(), CellAddr::direct(name))));
                continue;
            }
            items.push(Lift { id: shape.id, at: ShapeRef { owner: Owner::Page(page), path: vec![place] }, by: Affine::translation(dx, dy) });
        }
    }
    let mut moving: Vec<(u32, ShapeRef, Affine)> = items.into_iter().map(|item| (item.id, item.at, item.by)).collect();
    crate::draw::data_graphic::drop_followers(doc, &mut moving);
    let items: Vec<Lift> = moving.into_iter().map(|(id, at, by)| Lift { id, at, by }).collect();
    let ids: HashSet<u32> = items.iter().map(|item| item.id).collect();
    let glued = glued_ends(doc, page, &ids);
    let kept = kept_by_formula(doc, page, Carried { items: &items, glued: &glued }, (dx, dy), changed)?;
    let written = lift_keeping(doc, &items, &glued, &kept)?;
    for (item, names) in items.iter().zip(&written) {
        let sheet = SheetRef::Shape(item.at.clone());
        changed.extend(names.iter().map(|name| (sheet.clone(), CellAddr::direct(name))));
    }
    Ok(())
}

/// Makes the growth `sheets` of sheets `sheet` big. → whether the page grew (not when its size is protected by `GUARD`).
fn grow(doc: &mut Document, page: u32, sheets: Sheets, sheet: (f64, f64)) -> Result<bool, Problem> {
    let g = geometry(doc, &Reader::new(doc), page)?;
    let across = f64::from(sheets.left) + f64::from(sheets.right);
    let down = f64::from(sheets.bottom) + f64::from(sheets.top);
    let sizes = vec![("PageWidth", g.width + across * sheet.0), ("PageHeight", g.height + down * sheet.1)];
    resize(doc, page, &g, sizes, (f64::from(sheets.left) * sheet.0, f64::from(sheets.bottom) * sheet.1))
}

/// Gives the page, whose size is that of `g`, the lengths `sizes` of its size cells and carries its drawing by `carry`. → whether it did: not when a cell is protected by `GUARD`.
fn resize(doc: &mut Document, page: u32, g: &Geometry, sizes: Vec<(&str, f64)>, carry: P) -> Result<bool, Problem> {
    let size = SheetRef::Page(page);
    let write = |name: &str, value: f64| {
        let edit = CellEdit::Value(Value::from_text(&number_text(value)));
        (size.clone(), CellWrite { addr: CellAddr::direct(name), edit, origin: WriteOrigin::Drawing })
    };
    let new = |name: &str, now: f64| sizes.iter().find(|(of, _)| *of == name).map_or(0.0, |(_, value)| (value - now) / g.k);
    let added = Added { carry: (carry.0 / g.k, carry.1 / g.k), size: (new("PageWidth", g.width), new("PageHeight", g.height)) };
    let mut writes = sizes;
    // **The edit writes the paper and the way it is held where the page said none**, US Letter too: another program would else take another sheet at the next change. The paper
    // is the one that the page's size said before the change.
    // (A page that grows by its file's format has no paper to name.)
    if g.paper.kind.is_none()
        && format_sheet(&Reader::new(doc), page, g).is_none()
        && let Some(setup) = PrintSetup::of(doc, page)
    {
        writes.push(("PaperKind", f64::from(assumed_paper((g.width / g.k, g.height / g.k), &setup).kind)));
    }
    if !g.paper.orientation_set {
        let way = if says_no_way(&Reader::new(doc), page, g) { Orientation::Portrait } else { g.paper.orientation };
        writes.push(("PrintPageOrientation", way.print_code()));
    }
    let outcomes = doc.write_batch(writes.iter().map(|(name, value)| write(name, *value)).collect())?;
    if outcomes.contains(&WriteOutcome::KeptGuarded) {
        return Ok(false);
    }
    let mut changed: Vec<(SheetRef, CellAddr)> = writes.iter().map(|(name, _)| (size.clone(), CellAddr::direct(name))).collect();
    changed.extend(zero::move_zero(doc, page, carry)?);
    if carry == (0.0, 0.0) {
        settle_kept(doc, page, &Changes { cells: changed, ..Changes::default() })?;
    } else {
        carry_contents(doc, page, carry, changed)?;
    }
    note_grown(page, added);
    Ok(true)
}

/// Grows the page for the shapes `ids` if it has Auto Size on and they pass its edge. → whether it grew.
///
/// A growth that cannot be made does not fail the command that asked: the page is as it was, and the shape sits off the page as it does when
/// Auto Size is off. That is the one place an error here is let go, and it is right: refusing a drop because a shape elsewhere on the page is
/// protected from moving would be worse than a shape off the page.
pub fn fit_page(doc: &mut Document, page: u32, ids: &[u32]) -> Result<bool, Problem> {
    ask_route_growth(page);
    Ok(grow_for(doc, page, ids, false))
}

/// Grows the pages a command asked for to take in the connectors the edit routed, once, after the last route. → whether one grew.
pub(crate) fn fit_routed(doc: &mut Document) -> bool {
    let mut grew = false;
    for (page, ids) in edit_growth::take_routed_for_asked() {
        grew |= grow_for(doc, page, &ids, false);
    }
    grew
}

/// Enlarges the page to take in the shapes `ids` whatever Auto Size says (ours: `ResizePage` 1 makes a layout "enlarge the page to enclose the drawing when it's
/// done", and the page grows as Auto Size grows it, by whole tiles of its printer paper). → whether it grew.
pub fn enlarge_page(doc: &mut Document, page: u32, ids: &[u32]) -> bool {
    grow_for(doc, page, ids, true)
}

fn grow_for(doc: &mut Document, page: u32, ids: &[u32], whatever_auto_size_says: bool) -> bool {
    let Some((sheets, sheet)) = plan(doc, page, ids, whatever_auto_size_says) else { return false };
    let backup = doc.clone();
    let grew = grow(doc, page, sheets, sheet).unwrap_or(false);
    if !grew {
        *doc = backup;
    }
    grew
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/page/page_fit/tests.rs"]
mod tests;
