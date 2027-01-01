//! The marks of a listing of a shape's points, as the Pencil draws them: which rows have a vertex, a middle mark and control points, and how each is painted.

use diacraft_engine::draw::pen::vertices::{Ellipse, ListedRow, Listing};
use egui::{Painter, Pos2, Rect, Stroke, vec2};

use crate::edit::Cx;
use crate::edit::geom::P;
use crate::edit::overlay::paint::{DASH, GAP, clipped_dashes};
use crate::window::theme::Tokens;

/// Half the side of the square at a vertex, in screen points.
pub(super) const VERTEX_HALF: f32 = 4.0;

/// The radius of the round mark at the middle of a segment, in screen points.
const CONTROL_RADIUS: f32 = 3.5;

/// The most marks of one shape that are drawn and pressed, its vertices, middle marks and control points together: the engine's cap of rows.
pub(super) const MOST_MARKS: usize = 4_096;

/// One row of a listing, as the window draws and presses it.
pub(super) struct Mark<'a> {
    pub section: u32,
    pub row: &'a ListedRow,
    /// The row ends a closed path on its first vertex: its vertex is the first row's, and it is drawn once.
    pub closing: bool,
    /// The row has no vertex to mark: an `Ellipse` row is a whole path, and its control points are its marks.
    pub whole: bool,
    /// The middle of the row's segment: none where the vertices are locked.
    pub control: Option<P>,
    /// The inner points of a curve, or the ends of an ellipse's axes: none where the vertices are locked.
    pub points: &'a [P],
    /// The vertex is painted as a mark that takes a drag: it does, or the vertices are locked and the mark keeps its look.
    pub lit: bool,
}

/// The marks of a listing, the hidden sections left out, and at most [`MOST_MARKS`] of them together: the rows past the cap show none, and a row whose control points do not fit
/// shows its vertex alone.
pub(super) fn marks(listing: &Listing) -> impl Iterator<Item = Mark<'_>> {
    rows(listing).scan(MOST_MARKS, |left, mut mark| {
        *left = left.checked_sub(own_marks(&mark))?;
        if mark.points.len() > *left {
            mark.points = &[];
        } else {
            *left -= mark.points.len();
        }
        Some(mark)
    })
}

/// Whether the shape has more marks than are shown: the engine cut its rows, or their marks are more than [`MOST_MARKS`].
pub(super) fn is_cut(listing: &Listing) -> bool {
    listing.cut || rows(listing).map(|mark| own_marks(&mark) + mark.points.len()).sum::<usize>() > MOST_MARKS
}

/// The vertex and the middle mark of a row.
fn own_marks(mark: &Mark<'_>) -> usize {
    usize::from(!mark.closing && !mark.whole) + usize::from(mark.control.is_some())
}

/// Every row of the sections shown, with its marks.
fn rows(listing: &Listing) -> impl Iterator<Item = Mark<'_>> {
    let locked = listing.vertex_lock;
    listing.sections.iter().filter(|section| !section.no_show).flat_map(move |section| {
        let last = section.rows.len().saturating_sub(1);
        section.rows.iter().enumerate().map(move |(i, row)| Mark {
            section: section.section,
            row,
            closing: section.closed && last > 0 && i == last,
            whole: is_ellipse(row),
            control: row.control.filter(|_| !locked),
            points: if locked { &[] } else { &row.points },
            lit: row.editable || locked,
        })
    })
}

/// The row is an ellipse's: its control points are the ends of its axes, which lie on the outline and are painted as vertices are.
pub(super) fn is_ellipse(row: &ListedRow) -> bool {
    row.kind == "Ellipse"
}

pub(super) fn has_row(listing: &Listing, section: u32, row: u32) -> bool {
    row_of(listing, section, row).is_some()
}

/// The row `row` of the section `section` of a listing.
pub(super) fn row_of(listing: &Listing, section: u32, row: u32) -> Option<&ListedRow> {
    listing.sections.iter().find(|s| s.section == section)?.rows.iter().find(|r| r.row == row)
}

/// The control point `point` (from 1) of a row.
pub(super) fn point_of(row: &ListedRow, point: u32) -> Option<P> {
    let index = usize::try_from(point).ok()?.checked_sub(1)?;
    row.points.get(index).copied()
}

/// The ellipse of an elliptical arc row.
pub(super) fn ellipse_of(listing: &Listing, section: u32, row: u32) -> Option<Ellipse> {
    row_of(listing, section, row)?.ellipse
}

/// A vertex: a square, filled where the vertex is selected, grey where it takes no edit.
pub(super) fn paint_vertex(painter: &Painter, t: &Tokens, at: Pos2, selected: bool, editable: bool) {
    if !(at.x.is_finite() && at.y.is_finite()) {
        return;
    }
    let ink = if editable { t.select_frame } else { t.select_box };
    let fill = if selected && editable { t.select_frame } else { t.handle_fill };
    let square = Rect::from_center_size(at, vec2(2.0 * VERTEX_HALF, 2.0 * VERTEX_HALF));
    painter.rect(square, egui::CornerRadius::ZERO, fill, Stroke::new(1.5, ink), egui::StrokeKind::Middle);
}

/// The control point of a segment or of a curve: a round mark, filled where it is selected.
pub(super) fn paint_control(painter: &Painter, t: &Tokens, at: Pos2, selected: bool, editable: bool) {
    if !(at.x.is_finite() && at.y.is_finite()) {
        return;
    }
    let ink = if editable { t.bend_handle } else { t.select_box };
    let fill = if selected && editable { t.bend_handle } else { t.handle_fill };
    painter.circle(at, CONTROL_RADIUS, fill, Stroke::new(1.5, ink));
}

/// A control point of a row: an end of an ellipse's axis as a vertex is painted, an inner point of a curve as a control point is.
pub(super) fn paint_point(painter: &Painter, t: &Tokens, at: Pos2, ellipse: bool, selected: bool, editable: bool) {
    if ellipse {
        paint_vertex(painter, t, at, selected, editable);
    } else {
        paint_control(painter, t, at, selected, editable);
    }
}

/// The two eccentricity handles of an arc: yellow diamonds on the ends of the half-axes, joined to the centre by a dashed line; grey, as the marks are, when the vertex lock
/// leaves them no drag.
pub(super) fn paint_handles(painter: &Painter, t: &Tokens, cx: &Cx, e: &Ellipse, editable: bool) {
    let centre = cx.screen_at(e.centre);
    for at in [e.major, e.minor] {
        let end = cx.screen_at(at);
        if ![centre, end].iter().all(|p| p.x.is_finite() && p.y.is_finite()) {
            continue;
        }
        painter.extend(clipped_dashes(painter.clip_rect(), &[centre, end], Stroke::new(1.0, t.edit_line), DASH, GAP));
        crate::edit::handles::controls::paint_control_diamond(painter, t, end, editable);
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/edit/drawing/points/marks/tests.rs"]
mod tests;
