//! Edit Points (`docs/commands/draw.md` "Edit Points"): the vertices of a drawn
//! shape are listed ([`list`]) and edited (`move_vertex`, `move_point`, `add_vertex`, `delete_vertex`, `bend_segment`, `set_eccentricity`). Every edit is a write
//! of `Geometry` cells, one undo step. The path is read in the shape's own frame (`read`, as Combine carries the rows, so a turned or flipped shape
//! is edited where its vertices lie; a member of a group, at any depth, through the groups it is in), an edit is made on those rows (`geometry`), and `write` writes them back: with `LockCalcWH` clear and
//! the path's box changed the box is refitted and every row written again as the shares of it (as writes them), else only the rows
//! that changed. An instance takes the written rows as its own, a vertex taken out of a master's row is a local row with `Del`, and
//! a `GUARD` or a formula of another cell refuses the edit in words.
//!
//! What an edit changes is worked out apart from writing it (the `plan_` functions), so [`outline`] shows a drag with the numbers its release sends.
//! The lists and the outline are in paper inches on the page; inside, the page's drawing units.

mod control_points;
mod geometry;
mod read;
mod write;

pub use self::write::Done;

use diacraft_doc::Document;
use kurbo::Point;

use self::read::{MAX_ROWS, Sec, Vr};
pub(crate) use self::read::{Model, WRITTEN, binding_in, held_refusal, holds_guard, holds_number, read_drawn_on, read_paths};
use self::write::{Change, commit, require_ends_free};
pub(crate) use self::write::{held_frame, move_pin, rewrite_rows};
use crate::draw::pen::bounds;
use crate::draw::pen::oned::is_drawn_line_at;
use crate::draw::shapeops::CRow;
use crate::draw::{Problem, Reader, checked};

/// The cells a row an edit rewrites may hold a `GUARD` in.
const CELLS: [&str; 6] = ["X", "Y", "A", "B", "C", "D"];

// ---- the listing -------------------------------------------------------------------------------------------------------------------

/// The ellipse an elliptical arc lies on, as the eccentricity handles are drawn: its centre and the ends of its two half-axes (the major, along the axis `C` turns it to, and
/// the minor, across it), the axis angle in degrees and the ratio of the arc's row.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ellipse {
    pub centre: P,
    pub major: P,
    pub minor: P,
    pub angle: f64,
    pub ratio: f64,
}

/// A row as a query lists it, its points on the page.
#[derive(Clone, Debug, PartialEq)]
pub struct ListedRow {
    /// The row's `IX`.
    pub row: u32,
    /// The row type `T`.
    pub kind: String,
    /// The vertex: where the row ends (an `Ellipse` row: its centre).
    pub at: P,
    /// The control point at the middle of the segment, for a `LineTo`, `ArcTo` or `EllipticalArcTo` row.
    pub control: Option<P>,
    /// The control points a drag moves besides the vertex: the inner points of a `NURBSTo` row, the four ends of an `Ellipse` row's axes. Numbered from 1.
    pub points: Vec<P>,
    pub editable: bool,
    /// Why the vertex is not edited, when it is not.
    pub reason: Option<String>,
    /// The ellipse of an elliptical arc.
    pub ellipse: Option<Ellipse>,
}

/// A `Geometry` section as a query lists it.
#[derive(Clone, Debug, PartialEq)]
pub struct ListedSection {
    /// The section's `IX`.
    pub section: u32,
    /// The path ends where it began.
    pub closed: bool,
    /// The section is hidden (`NoShow`): it shows no marks and takes no edit.
    pub no_show: bool,
    pub rows: Vec<ListedRow>,
}

/// What `shape.vertices` answers.
#[derive(Clone, Debug, PartialEq)]
pub struct Listing {
    pub id: u32,
    pub page: u32,
    /// Whether the shape's points may be edited at all.
    pub editable: bool,
    pub reason: Option<String>,
    /// The shape's vertices are locked (`LockVtxEdit`), the reason it is not edited: nothing else refuses it.
    pub vertex_lock: bool,
    /// The shape has more than `MAX_ROWS` rows, and its list was cut.
    pub cut: bool,
    pub sections: Vec<ListedSection>,
}

/// The segment nearest a place: its section, its place among the rows, and the nearest point.
struct Found {
    dist: f64,
    section: usize,
    row: usize,
    near: geometry::Nearest,
}

// ---- what the window asks ------------------------------------------------------------------------------------------------------------

/// An edit as the window drafts it while a drag is on, in paper inches on the page (the angle in degrees).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Draft {
    /// The vertex of the row goes to a place.
    Move { section: u32, row: u32, to: P },
    /// The control point of the row numbered `point` goes to a place.
    Point { section: u32, row: u32, point: u32, to: P },
    /// The segment that ends at the row passes through a place.
    Bend { section: u32, row: u32, to: P },
    /// The elliptical arc of the row takes an axis angle and a ratio.
    Eccentricity { section: u32, row: u32, angle: f64, ratio: f64 },
}

/// A point of the page, in paper inches (in the lists and the outline) or in drawing units (inside).
pub type P = (f64, f64);

/// Where a row is shown: its end, or for an `Ellipse` row its centre.
fn anchor(vr: &Vr) -> Option<Point> {
    match &vr.row {
        CRow::Ellipse { centre, .. } => Some(*centre),
        _ => vr.end(),
    }
}

/// Whether the vertex of `vr` may be edited, and if not why not.
fn state_of(model: &Model, si: usize, vr: &Vr) -> (bool, Option<String>) {
    if let Some(why) = model.refusal(si) {
        return (false, Some(why));
    }
    match model.require_free(si, vr, control_points::cells_of(&vr.row)) {
        Ok(()) => (true, None),
        Err(problem) => (false, Some(problem.message)),
    }
}

/// A point of the shape's frame on the page, in inches.
fn inches(model: &Model, p: Point) -> P {
    let q = model.up(p);
    (q.0 / model.k, q.1 / model.k)
}

/// The ellipse of an elliptical arc row as the list gives it.
fn ellipse_of(model: &Model, prev: Point, vr: &Vr) -> Option<Ellipse> {
    let (centre, major, minor) = geometry::axes_of(prev, &vr.row)?;
    let CRow::EllipticalArc { angle, ratio, .. } = &vr.row else { return None };
    Some(Ellipse {
        centre: inches(model, centre),
        major: inches(model, major),
        minor: inches(model, minor),
        angle: model.turn_of(*angle).to_degrees(),
        ratio: *ratio,
    })
}

fn listed_section(model: &Model, si: usize, sec: &Sec) -> ListedSection {
    let mut rows = Vec::with_capacity(sec.rows.len());
    let mut prev: Option<Point> = None;
    for vr in &sec.rows {
        if let Some(at) = anchor(vr) {
            let (editable, reason) = state_of(model, si, vr);
            rows.push(ListedRow {
                row: vr.ix,
                kind: vr.kind.clone(),
                at: inches(model, at),
                control: geometry::control_of(prev, &vr.row, model.size()).map(|c| inches(model, c)),
                points: control_points::points_of(&vr.row).into_iter().map(|p| inches(model, p)).collect(),
                editable,
                reason,
                ellipse: prev.and_then(|p| ellipse_of(model, p, vr)),
            });
        }
        prev = vr.end();
    }
    ListedSection { section: sec.ix, closed: sec.closed(), no_show: sec.no_show, rows }
}

/// The sections of the shape, their vertices and control points on the page in paper inches, and whether each may be edited (`shape.vertices`). A shape that is not there is a
/// bad call; one that cannot be edited is listed with the reason.
pub fn list(doc: &Document, page: u32, id: u32) -> Result<Listing, Problem> {
    let model = read::read(doc, page, id)?;
    let sections: Vec<ListedSection> = model.sections.iter().enumerate().map(|(si, sec)| listed_section(&model, si, sec)).collect();
    let reason = model.require_shape().err().map(|problem| problem.message);
    Ok(Listing { id, page, editable: reason.is_none(), reason, vertex_lock: model.vertex_lock, cut: model.cut, sections })
}

// ---- the plans: what an edit makes of a section --------------------------------------------------------------------------------------

/// A place of the page, checked.
fn place(at: P) -> Result<P, Problem> {
    Ok((checked("x", at.0)?, checked("y", at.1)?))
}

/// The shape read, the section and the row found, and every refusal met.
fn prepared(doc: &Document, page: u32, id: u32, section: u32, row: u32) -> Result<(Model, usize, usize), Problem> {
    let model = read::read(doc, page, id)?;
    model.require_shape()?;
    let (si, at) = model.locate(section, row)?;
    model.require(si)?;
    Ok((model, si, at))
}

/// The row that is the same vertex as row `at` of a closed path: its first and its closing row are one point.
fn twin(sec: &Sec, at: usize) -> Option<usize> {
    let last = sec.rows.len().checked_sub(1)?;
    (sec.closed() && last > 0).then_some(())?;
    if at == 0 {
        Some(last)
    } else if at == last {
        Some(0)
    } else {
        None
    }
}

/// The rows after some of their ends moved to `ends`: each row whose own end, or the end before it, moved follows, and an arc keeps its shape.
fn followed(rows: &[Vr], ends: &[Option<Point>]) -> Vec<Vr> {
    rows.iter()
        .enumerate()
        .map(|(j, vr)| {
            let before = j.checked_sub(1);
            let old_from = before.and_then(|b| rows.get(b)).and_then(Vr::end);
            let new_from = before.and_then(|b| ends.get(b)).copied().flatten();
            let (old_to, new_to) = (vr.end(), ends.get(j).copied().flatten());
            let row = match (old_from, new_from, old_to, new_to) {
                (Some(of), Some(nf), Some(ot), Some(nt)) if of != nf || ot != nt => geometry::refit(&vr.row, (of, ot), (nf, nt)),
                (_, _, Some(ot), Some(nt)) if ot != nt => geometry::with_end(&vr.row, nt).unwrap_or_else(|| vr.row.clone()),
                _ => vr.row.clone(),
            };
            Vr { row, ..vr.clone() }
        })
        .collect()
}

/// The section `si` with row `at` replaced by `row`.
fn replaced(sec: &Sec, at: usize, row: &CRow) -> Vec<Vr> {
    sec.rows.iter().enumerate().map(|(j, v)| if j == at { Vr { row: row.clone(), ..v.clone() } } else { v.clone() }).collect()
}

/// What moving the vertex of row `at` of the section `si` to `to` (drawing units on the page) makes.
fn plan_move(model: &Model, si: usize, at: usize, to: P) -> Result<Change, Problem> {
    let sec = model.sections.get(si).ok_or_else(|| Problem::failed("the section went away"))?;
    let vr = model.row(si, at)?;
    if matches!(vr.row, CRow::Ellipse { .. }) {
        return Err(Problem::bad(format!(
            "row {} of shape {} is an Ellipse row: it has no vertex to move, name a control `point` from 1 to 4",
            vr.ix, model.id
        )));
    }
    model.require_free(si, vr, &["X", "Y"])?;
    let local = model.down(to);
    let mut ends: Vec<Option<Point>> = sec.rows.iter().map(Vr::end).collect();
    for moved in [Some(at), twin(sec, at)].into_iter().flatten() {
        if let Some(slot) = ends.get_mut(moved) {
            *slot = Some(local);
        }
    }
    Ok(Change { section: si, rows: followed(&sec.rows, &ends), removed: Vec::new(), renumbered: Vec::new() })
}

/// What bending the segment that ends at row `at` of the section `si` through `to` makes.
fn plan_bend(model: &Model, si: usize, at: usize, to: P) -> Result<Change, Problem> {
    let sec = model.sections.get(si).ok_or_else(|| Problem::failed("the section went away"))?;
    let vr = model.row(si, at)?;
    if at == 0 || !geometry::is_segment(&vr.row) {
        return Err(Problem::bad(format!(
            "row {} of shape {} draws no line or arc segment, and only a line or an arc segment bends",
            vr.ix, model.id
        )));
    }
    let prev = at.checked_sub(1).and_then(|p| sec.rows.get(p)).and_then(Vr::end).ok_or_else(|| Problem::failed("the segment has no start"))?;
    model.require_free(si, vr, &CELLS)?;
    let bent = geometry::bend(prev, &vr.row, model.down(to)).map_err(Problem::bad)?;
    // A new bend's `D` follows the box; an arc keeps its own.
    let new_arc = matches!((&vr.row, &bent), (CRow::Line(_), CRow::EllipticalArc { .. }));
    let mut rows = replaced(sec, at, &bent);
    if let Some(row) = rows.get_mut(at) {
        row.aspect |= new_arc;
    }
    Ok(Change { section: si, rows, removed: Vec::new(), renumbered: Vec::new() })
}

/// What setting the axis angle (radians) and the ratio of the elliptical arc at row `at` of the section `si` makes.
fn plan_eccentricity(model: &Model, si: usize, at: usize, angle: f64, ratio: f64) -> Result<Change, Problem> {
    if !(ratio.is_finite() && ratio > 0.0 && ratio <= 1000.0) {
        return Err(Problem::bad("`ratio` must be greater than 0 and at most 1000"));
    }
    if !angle.is_finite() {
        return Err(Problem::bad("`angle` must be a number of degrees"));
    }
    let sec = model.sections.get(si).ok_or_else(|| Problem::failed("the section went away"))?;
    let vr = model.row(si, at)?;
    let CRow::EllipticalArc { to, mid, .. } = &vr.row else {
        return Err(Problem::bad(format!(
            "row {} of shape {} is not an elliptical arc: only an elliptical arc row has an eccentricity",
            vr.ix, model.id
        )));
    };
    model.require_free(si, vr, &CELLS)?;
    Ok(Change {
        section: si,
        rows: replaced(sec, at, &CRow::EllipticalArc { to: *to, mid: *mid, angle: model.frame_angle(angle), ratio }),
        removed: Vec::new(),
        renumbered: Vec::new(),
    })
}

/// The segment of the sections `candidates` that lies nearest `local`: the last one on a tie, so that a place two sections share goes to the topmost.
fn nearest_segment(model: &Model, candidates: &[usize], local: Point) -> Option<Found> {
    let mut best: Option<Found> = None;
    for &si in candidates {
        let Some(sec) = model.sections.get(si) else { continue };
        if model.refusal(si).is_some() {
            continue;
        }
        for (j, vr) in sec.rows.iter().enumerate().skip(1) {
            let Some(prev) = j.checked_sub(1).and_then(|p| sec.rows.get(p)).and_then(Vr::end) else { continue };
            let Some(near) = geometry::nearest_on(prev, &vr.row, local, model.size()) else { continue };
            if best.as_ref().is_none_or(|b| near.dist <= b.dist + 1.0e-9) {
                best = Some(Found { dist: near.dist, section: si, row: j, near });
            }
        }
    }
    best
}

/// What putting a vertex on the outline of a section (the nearest, when none is named) at the point nearest `at`, within `reach` of it, makes.
fn plan_add(model: &Model, section: Option<u32>, at: P, reach: f64) -> Result<Change, Problem> {
    let candidates: Vec<usize> = match section {
        Some(ix) => {
            let si = model.section_at(ix)?;
            model.require(si)?;
            vec![si]
        }
        None => (0..model.sections.len()).collect(),
    };
    let found = nearest_segment(model, &candidates, model.down(at))
        .ok_or_else(|| Problem::failed(format!("shape {} has no straight or arc segment to add a vertex to", model.id)))?;
    if found.dist > reach {
        return Err(Problem::failed(format!(
            "no segment of shape {} is within the reach of {} in of that place: point at the outline",
            model.id,
            crate::stencil::number_text(reach / model.k)
        )));
    }
    if found.near.u <= 1.0e-6 || found.near.u >= 1.0 - 1.0e-6 {
        return Err(Problem::failed("that place is a vertex already: there is no segment to split there"));
    }
    let sec = model.sections.get(found.section).ok_or_else(|| Problem::failed("the section went away"))?;
    let old = model.row(found.section, found.row)?;
    let prev = found.row.checked_sub(1).and_then(|p| sec.rows.get(p)).and_then(Vr::end).ok_or_else(|| Problem::failed("the segment has no start"))?;
    model.require_free(found.section, old, &CELLS)?;
    let (first, second, _) =
        geometry::split(prev, &old.row, found.near.u, model.size()).ok_or_else(|| Problem::failed("the segment cannot be split there"))?;
    let total: usize = model.sections.iter().map(|s| s.rows.len()).sum();
    if total >= MAX_ROWS {
        return Err(Problem::failed(format!("the shape would have more than {MAX_ROWS} rows, and a shape of more than {MAX_ROWS} is not edited")));
    }
    let no_numbers = || Problem::failed("no row numbers are left after that row");
    let new_ix = old.ix.checked_add(1).ok_or_else(no_numbers)?;
    let mut rows: Vec<Vr> = sec.rows.iter().take(found.row).cloned().collect();
    // A closing row's references go to the part that ends on the first vertex: the second.
    let own: Vec<&'static str> = old.own.iter().copied().filter(|name| !old.tied.contains(name)).collect();
    rows.push(Vr { row: first, own, tied: Vec::new(), ..old.clone() });
    let tied = old.tied.clone();
    let (aspect, calls) = (old.aspect, old.calls);
    rows.push(Vr { ix: new_ix, kind: old.kind.clone(), rel: old.rel, row: second, held: Vec::new(), own: tied.clone(), tied, aspect, calls });
    // The rows after are numbered on only as far as they would meet the new one. The vertex the split row ended on is the second part's now, so a formula that names it follows it there.
    let mut renumbered = vec![(old.ix, new_ix)];
    let mut last = new_ix;
    for vr in sec.rows.iter().skip(found.row + 1) {
        let ix = vr.ix.max(last.checked_add(1).ok_or_else(no_numbers)?);
        last = ix;
        renumbered.push((vr.ix, ix));
        rows.push(Vr { ix, ..vr.clone() });
    }
    Ok(Change { section: found.section, rows, removed: Vec::new(), renumbered })
}

/// The rows of a section after the vertex at `at` is taken out, and the `IX` of the rows that went: the next segment draws from the vertex before; the first vertex of an
/// open path makes the next one the move; a closed path stays closed, and its first vertex goes as [`without_first`] says.
fn without(sec: &Sec, at: usize) -> Result<(Vec<Vr>, Vec<u32>), Problem> {
    let n = sec.rows.len();
    let closed = sec.closed();
    let distinct = if closed { n.saturating_sub(1) } else { n };
    if distinct <= 2 {
        return Err(Problem::failed("a path needs two points: a vertex of a path of two is not deleted"));
    }
    let gone = sec.rows.get(at).ok_or_else(|| Problem::failed("the row went away"))?;
    if geometry::is_curve(&gone.row) || (matches!(gone.row, CRow::Move(_)) && at != 0) {
        return Err(Problem::failed(format!("row {} is a curve or a move that starts another run: it is taken out in the ShapeSheet", gone.ix)));
    }
    if closed && (at == 0 || at + 1 == n) {
        return without_first(sec);
    }
    if at == 0 {
        // The second vertex becomes the start.
        let head = sec.rows.first().ok_or_else(|| Problem::failed("the section has no rows"))?;
        let second = sec.rows.get(1).ok_or_else(|| Problem::failed("the section has no second row"))?;
        let p1 = second
            .end()
            .filter(|_| geometry::is_segment(&second.row))
            .ok_or_else(|| Problem::failed("the row after the first vertex is not a segment"))?;
        let mut rows = vec![Vr { row: CRow::Move(p1), ..head.clone() }];
        rows.extend(sec.rows.iter().skip(2).cloned());
        return Ok((rows, vec![second.ix]));
    }
    let mut rows: Vec<Vr> = sec.rows.iter().take(at).cloned().collect();
    // The last row goes alone; any other leaves the next row drawing from the vertex before.
    if let Some(next) = sec.rows.get(at + 1) {
        let before = at.checked_sub(1).and_then(|b| sec.rows.get(b)).and_then(Vr::end);
        let row = match (before, gone.end(), next.end()) {
            (Some(before), Some(here), Some(to)) => geometry::refit(&next.row, (here, to), (before, to)),
            _ => next.row.clone(),
        };
        rows.push(Vr { row, ..next.clone() });
        rows.extend(sec.rows.iter().skip(at + 2).cloned());
    }
    Ok((rows, vec![gone.ix]))
}

/// A closed path without its first vertex, which its closing row ends on too: the vertex before it, the path's last corner, is the first now. The segments that are left keep
/// their order and their curves; the last of them ends on the new first vertex and is written in the closing row, whose references go to the first row.
fn without_first(sec: &Sec) -> Result<(Vec<Vr>, Vec<u32>), Problem> {
    let [head, second, middle @ .., before, closing] = sec.rows.as_slice() else {
        return Err(Problem::failed("a path needs two points: a vertex of a path of two is not deleted"));
    };
    if geometry::is_curve(&closing.row) {
        return Err(Problem::failed(format!("row {} is a curve: it is taken out in the ShapeSheet", closing.ix)));
    }
    let p0 = head.end().ok_or_else(|| Problem::failed("the first row has no end"))?;
    let p1 = second
        .end()
        .filter(|_| geometry::is_segment(&second.row))
        .ok_or_else(|| Problem::failed("the row after the first vertex is not a segment"))?;
    let first = before.end().filter(|_| !matches!(before.row, CRow::Move(_))).ok_or_else(|| Problem::failed("the closing row has no start"))?;
    let mut rows = vec![Vr { row: CRow::Move(first), ..head.clone() }];
    rows.push(Vr { row: geometry::refit(&second.row, (p0, p1), (first, p1)), ..second.clone() });
    rows.extend(middle.iter().cloned());
    let (aspect, calls) = (before.aspect, before.calls);
    rows.push(Vr { row: before.row.clone(), kind: before.kind.clone(), rel: before.rel, aspect, calls, ..closing.clone() });
    Ok((rows, vec![before.ix]))
}

/// What taking the vertex of row `at` of the section `si` out makes.
fn plan_delete(model: &Model, si: usize, at: usize) -> Result<Change, Problem> {
    let sec = model.sections.get(si).ok_or_else(|| Problem::failed("the section went away"))?;
    model.require_free(si, model.row(si, at)?, &["X", "Y"])?;
    let (rows, removed) = without(sec, at)?;
    Ok(Change { section: si, rows, removed, renumbered: Vec::new() })
}

// ---- the edits ------------------------------------------------------------------------------------------------------------------------

/// Moves the vertex of row `row` of section `section` of shape `id` to `to` (`shape.vertex_move`), in drawing units on the page.
pub(crate) fn move_vertex(doc: &mut Document, page: u32, id: u32, section: u32, row: u32, to: P) -> Result<Done, Problem> {
    let to = place(to)?;
    let (model, si, at) = prepared(doc, page, id, section, row)?;
    let change = plan_move(&model, si, at, to)?;
    commit(doc, &model, change)
}

/// Moves the control point numbered `point` (from 1) of row `row` of section `section` to `to` (`shape.vertex_move` with `point`), in drawing units on the page.
pub(crate) fn move_point(doc: &mut Document, page: u32, id: u32, section: u32, row: u32, point: u32, to: P) -> Result<Done, Problem> {
    let to = place(to)?;
    let (model, si, at) = prepared(doc, page, id, section, row)?;
    let change = control_points::plan(&model, si, at, point, to)?;
    commit(doc, &model, change)
}

/// Adds a vertex to the outline of a section at the point nearest `at`, within `reach` of it (`shape.vertex_add`): the segment there splits in two on the same curve. With no
/// `section` the nearest section takes it. Drawing units on the page.
pub(crate) fn add_vertex(doc: &mut Document, page: u32, id: u32, section: Option<u32>, at: P, reach: f64) -> Result<Done, Problem> {
    let at = place(at)?;
    let model = read::read(doc, page, id)?;
    model.require_shape()?;
    let change = plan_add(&model, section, at, reach)?;
    commit(doc, &model, change)
}

/// Takes the vertex of row `row` of section `section` out (`shape.vertex_delete`).
pub(crate) fn delete_vertex(doc: &mut Document, page: u32, id: u32, section: u32, row: u32) -> Result<Done, Problem> {
    let (model, si, at) = prepared(doc, page, id, section, row)?;
    let change = plan_delete(&model, si, at)?;
    commit(doc, &model, change)
}

/// Bends the segment that ends at row `row` so that it passes through `to` (`shape.segment_bend`): an arc drawn flat on its chord stays an arc. Drawing units on the page.
pub(crate) fn bend_segment(doc: &mut Document, page: u32, id: u32, section: u32, row: u32, to: P) -> Result<Done, Problem> {
    let to = place(to)?;
    let (model, si, at) = prepared(doc, page, id, section, row)?;
    let change = plan_bend(&model, si, at, to)?;
    commit(doc, &model, change)
}

/// Sets the axis angle (radians on the page) and the axis ratio of an elliptical arc (`shape.arc_eccentricity`): `ratio` is above 0 and at most 1000.
pub(crate) fn set_eccentricity(doc: &mut Document, page: u32, id: u32, section: u32, row: u32, angle: f64, ratio: f64) -> Result<Done, Problem> {
    let (model, si, at) = prepared(doc, page, id, section, row)?;
    let change = plan_eccentricity(&model, si, at, angle, ratio)?;
    commit(doc, &model, change)
}

/// A place of the page in drawing units, from inches.
fn units(p: P, k: f64) -> P {
    (p.0 * k, p.1 * k)
}

/// The section the draft edits and what it makes, or `None` when it would be refused.
fn plan_of(model: &Model, draft: &Draft) -> Option<Change> {
    let k = model.k;
    match *draft {
        Draft::Move { section, row, to } => {
            let (si, at) = model.locate(section, row).ok()?;
            model.require(si).ok()?;
            plan_move(model, si, at, units(to, k)).ok()
        }
        Draft::Point { section, row, point, to } => {
            let (si, at) = model.locate(section, row).ok()?;
            model.require(si).ok()?;
            control_points::plan(model, si, at, point, units(to, k)).ok()
        }
        Draft::Bend { section, row, to } => {
            let (si, at) = model.locate(section, row).ok()?;
            model.require(si).ok()?;
            plan_bend(model, si, at, units(to, k)).ok()
        }
        Draft::Eccentricity { section, row, angle, ratio } => {
            let (si, at) = model.locate(section, row).ok()?;
            model.require(si).ok()?;
            plan_eccentricity(model, si, at, angle.to_radians(), ratio).ok()
        }
    }
}

/// The outline of the shape as the draft would leave it, one run of points for each section, in paper inches on the page (the preview of a drag, which asks what the release
/// would make): nothing is changed. `None` when the edit would be refused, or the shape is too long to be drawn at every frame.
pub fn outline(doc: &Document, page: u32, id: u32, draft: &Draft) -> Option<Vec<Vec<P>>> {
    let model = read::read(doc, page, id).ok()?;
    model.require_shape().ok()?;
    if model.sections.iter().map(|s| s.rows.len()).sum::<usize>() > 1_000 {
        return None;
    }
    let change = plan_of(&model, draft)?;
    if is_drawn_line_at(&Reader::new(doc), &model.at) {
        require_ends_free(doc, &model, &change.rows).ok()?;
    }
    let mut out = Vec::with_capacity(model.sections.len());
    for (si, sec) in model.sections.iter().enumerate() {
        let rows: Vec<CRow> =
            if si == change.section { change.rows.iter().map(|v| v.row.clone()).collect() } else { sec.rows.iter().map(|v| v.row.clone()).collect() };
        out.push(bounds::flatten(&rows).into_iter().map(|p| inches(&model, Point::new(p.0, p.1))).collect());
    }
    Some(out)
}

/// The corners, in paper inches on the page, of the box the release of the draft would give the shape, going round it from the lower left of its own frame (**the box follows a vertex edit**):
/// the box round the outline [`outline`] gives. `None` when the release leaves the box as it is (`LockCalcWH`, or paths whose box is the one they had) or the edit would be refused.
pub fn box_after(doc: &Document, page: u32, id: u32, draft: &Draft) -> Option<[P; 4]> {
    let model = read::read(doc, page, id).ok()?;
    model.require_shape().ok()?;
    let change = plan_of(&model, draft)?;
    let (new, refitted) = write::refit_box(&model, &change, false)?;
    refitted.then(|| [(new.x0, new.y0), (new.x1, new.y0), (new.x1, new.y1), (new.x0, new.y1)].map(|(x, y)| inches(&model, Point::new(x, y))))
}

/// Whether a place (paper inches on the page) is within `reach` inches of a segment of the shape's outline, and not at a vertex of it: where Ctrl+click adds a vertex.
pub fn on_outline(doc: &Document, page: u32, id: u32, at: P, reach: f64) -> bool {
    let Ok(model) = read::read(doc, page, id) else { return false };
    if model.require_shape().is_err() {
        return false;
    }
    let all: Vec<usize> = (0..model.sections.len()).collect();
    nearest_segment(&model, &all, model.down(units(at, model.k)))
        .is_some_and(|f| f.dist <= reach * model.k && f.near.u > 1.0e-6 && f.near.u < 1.0 - 1.0e-6)
}
