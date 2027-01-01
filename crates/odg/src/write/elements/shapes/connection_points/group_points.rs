//! The connection points of a new group as the `draw:glue-point` elements of its `draw:g`.
//!
//! LibreOffice gives a group the four standard points every shape has, on the middles of the sides of **the box of its members**, and no other. A connector that names a row of the group by another number
//! names nothing there, and one that names a row 0 to 3 is drawn to the middle of a side, wherever the row is. So a group one of whose points is glued to and is not where the number of the row puts it is
//! given an element for each of its points, row *r* the one with the id *r* + 4, as a picture is ([`super::picture_glue`]), and its entry in DiaCraft's document file says so
//! ([`GroupGlue::Own`]). A group whose glued points all lie where LibreOffice puts them, or are elements
//! of its file ([`super::file_points`]), is written as it is.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, Page};

use super::file_points::{self, FilePoints};
use crate::read::{Boxed, Place};
use crate::write::WriteWork;
use crate::write::changes::compare::PageDiff;
use crate::write::elements::geometry::{GlueFrame, GluePoint};
use crate::write::elements::groups::{self, GroupGlue, Span};
use crate::write::elements::shapes::{Editor, GroupPoint, GroupPoints, WriteError, glue_id};
use crate::write::markup::emit::Pfx;
use crate::write::splice::shapes::glue::element_text;

/// How far from where LibreOffice puts a standard point a row may be and still be that point, as a share of the side: a hundredth of an inch on a side of ten inches.
const NEAR: f64 = 1e-3;

/// The connection points of groups in a save, each by the `ID` of the page and of the group.
#[derive(Clone, Debug, Default)]
pub(crate) struct PointsOfGroups {
    /// Those of the groups a connector is glued to, as the caller gave them.
    pub given: GroupPoints,
    /// Those of the new groups that are given elements for their points ([`choose`]).
    pub chosen: HashMap<(u32, u32), Points>,
    /// Those of the new groups that have the elements their file gave them written again, in a save into a file ([`FilePoints`]).
    pub of_file: HashMap<(u32, u32), FilePoints>,
}

/// The points of a new group in the box of its members: the row of each, and its place and way out as shares of the box (`x` from the left, `y` from the bottom).
pub(crate) type Points = Vec<(u32, GluePoint)>;

/// Finds the new groups of the pages that are given elements for their points: those that a connection of the save puts on a point that lies elsewhere than the number of its row says. Each is noted in
/// what the save names the points of groups by, which the group's entry in the document file and the connectors are written from: so this comes before either is.
pub(in crate::write) fn choose(doc: &Document, pages: &[PageDiff], work: &mut WriteWork) -> Result<(), WriteError> {
    for diff in pages.iter().filter(|diff| !diff.new.is_empty()) {
        let Some(page) = doc.pages.get(diff.page_at) else { continue };
        if !work.model_path {
            file_points::find_of_groups(page, diff, work)?;
        }
        if !work.group_points.given.is_empty() {
            choose_of_page(page, diff, work)?;
        }
    }
    Ok(())
}

/// The box that the members of each new group of the page `of` take up on it ([`groups::boxes_on_page`]).
pub(super) fn boxes(of: &Page, diff: &PageDiff, work: &mut WriteWork) -> Result<Vec<Span>, WriteError> {
    work.charge_steps(of.connects.len())?;
    let with_glued_ends: HashSet<u32> = of.connects.iter().map(|c| c.from_sheet).collect();
    groups::boxes_on_page(&diff.new, (&work.figures, &work.hidden_text), (of.id, &with_glued_ends), &mut work.group_boxes)
}

/// [`choose`] for one page, `diff` the change of the page `of`.
fn choose_of_page(of: &Page, diff: &PageDiff, work: &mut WriteWork) -> Result<(), WriteError> {
    let page = of.id;
    let of_new = diff.connects_of_elements().filter_map(|c| Some((c.to_sheet, c.to_part?)));
    let glued = of_new.chain(diff.glue.iter().filter_map(|end| end.to).map(|to| (to.target, to.part)));
    let mut rows: HashMap<u32, Vec<u32>> = HashMap::new();
    for (group, part) in glued {
        work.charge_steps(1)?;
        if let Some(row) = part.checked_sub(100).filter(|_| work.group_points.given.contains_key(&(page, group))) {
            rows.entry(group).or_default().push(row);
        }
    }
    if rows.is_empty() {
        return Ok(());
    }
    let boxes = boxes(of, diff, work)?;
    for (n, spanned) in diff.new.iter().zip(boxes) {
        let at = (page, n.shape.id);
        let (Some(glued), Some(points), Span::Box(members)) = (rows.get(&n.shape.id), work.group_points.given.get(&at), spanned) else { continue };
        // The points another program gave the group are written back as its file has them, and the connectors name those.
        if work.model_path && file_points::has_elements(&n.shape) {
            continue;
        }
        let points: Points = points.iter().map(|point| (point.row, share_of(point, members))).collect();
        work.charge_steps(points.len())?;
        let glue = work.group_glue.get(&at).copied();
        let of_file = work.group_points.of_file.get(&at);
        let is_named = |row: u32| of_file.is_some_and(|of_file| of_file.has(row));
        if glued.iter().all(|row| is_named(*row) || points.iter().any(|(held, point)| held == row && lies_at_its_number(*row, point, glue))) {
            continue;
        }
        work.group_points.of_file.remove(&at);
        Arc::make_mut(&mut work.group_glue).insert(at, GroupGlue::Own);
        work.group_points.chosen.insert(at, points);
    }
    Ok(())
}

/// The elements of `points`, in the order of the rows: a point past what an element can say has none.
pub(in crate::write::elements::shapes) fn text(ed: &mut Editor<'_, '_>, points: &[(u32, GluePoint)], pfx: &Pfx) -> Result<String, WriteError> {
    // The places are shares of the box already, upright on the page.
    let whole = GlueFrame { place: Place { angle: 0.0, flip: (false, false), boxed: Boxed::Frame }, size: (1.0, 1.0) };
    let mut out = String::new();
    for (row, point) in points {
        let Some(id) = row.checked_add(4).and_then(|id| usize::try_from(id).ok()) else { continue };
        ed.work.charge_attribute(ed.limits)?;
        out.push_str(&element_text(pfx, false, id, point, &whole).unwrap_or_default());
    }
    Ok(out)
}

/// The place and the way out of `point` in the box `x0`, `y0`, `x1`, `y1` of the page. A box with no width or no height has each of its places in the middle of that side.
pub(super) fn share_of(point: &GroupPoint, (x0, y0, x1, y1): (f64, f64, f64, f64)) -> GluePoint {
    let share = |at: f64, from: f64, to: f64| if to > from { (at - from) / (to - from) } else { 0.5 };
    // A way that a turn leaves within a rounding of an axis is along it.
    let along = |(dx, dy): (f64, f64)| {
        let small = 1e-9 * dx.hypot(dy);
        (if dx.abs() <= small { 0.0 } else { dx }, if dy.abs() <= small { 0.0 } else { dy })
    };
    GluePoint { x: share(point.place.0, x0, x1), y: share(point.place.1, y0, y1), way: point.way.map(along) }
}

/// Whether LibreOffice draws a connector that names the row `row` by the number `glue` gives it, or the fixed map, where `point` is: one of its four points (0 the middle of the top, 1 of the right
/// side, 2 of the bottom, 3 of the left side).
fn lies_at_its_number(row: u32, point: &GluePoint, glue: Option<GroupGlue>) -> bool {
    let place = match glue.and_then(|glue| glue.id(row)).unwrap_or_else(|| glue_id(row, false)) {
        0 => (0.5, 1.0),
        1 => (1.0, 0.5),
        2 => (0.5, 0.0),
        3 => (0.0, 0.5),
        _ => return false,
    };
    (point.x - place.0).abs() <= NEAR && (point.y - place.1).abs() <= NEAR
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/elements/shapes/connection_points/group_points/tests.rs"]
mod tests;
