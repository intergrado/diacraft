//! Drawing aids: a drawn end that comes near a direction from its start is pulled onto it, and a dotted line runs on past it.
//!
//! The Line tool pulls onto the eight directions from the start, the Rectangle and the Ellipse onto the four diagonals, which makes an exact square
//! or circle. The reach is [`REACH_POINTS`] on the screen, square to the direction, at any zoom. Shift holds as it always does and Alt turns the pull off.
//! An end the snap glues, or puts on a point, an outline, a guide point, a crossing or an extension line, stays there: the grid and the ruler give way. A guide
//! holds one coordinate only, so an end on a guide goes where the direction meets it (`meet`), and is held there. With Snap or Drawing aids off (`window.drawingAids`, the
//! person's setting and no part of a drawing) nothing is pulled. `docs/commands/draw.md`, "The drawing tools in the window".

use diacraft_engine::draw::pen::Tool as PenTool;
use diacraft_engine::snap::{Axis, Target as SnapTarget};
use egui::Painter;

use super::Onto;
use crate::app::DiacraftApp;
use crate::edit::drags::gesture::{Landing, Target};
use crate::edit::drags::snapping::{Mark, sent};
use crate::edit::geom::{self, P};
use crate::edit::{Cx, HANDLE_REACH};
use crate::window::theme::Tokens;

/// How near the pointer comes to a direction, square to it, for the end to be pulled onto it, in screen points.
const REACH_POINTS: f32 = 12.0;

/// How far the dotted line runs on past a pulled end, in screen points.
const TRACE_POINTS: f32 = 48.0;

/// How far the meeting place of a direction and a guide may lie from the pointer for the end to go there, in screen points.
const MEETING_POINTS: f32 = 24.0;

/// The eight directions from a start, counterclockwise from level: the degrees, and the step along x and y. The diagonals are those with both steps.
const DIRECTIONS: [(u16, f64, f64); 8] =
    [(0, 1.0, 0.0), (45, 1.0, 1.0), (90, 0.0, 1.0), (135, -1.0, 1.0), (180, -1.0, 0.0), (225, -1.0, -1.0), (270, 0.0, -1.0), (315, 1.0, -1.0)];

/// The pull of an end onto a direction from the start.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::edit) struct Pull {
    /// Where the end lands, in paper inches, rounded as it is sent.
    pub end: P,
    /// The direction, in degrees counterclockwise from level.
    pub degrees: u16,
    /// The same direction as a vector of length 1.
    pub way: P,
}

/// A guide's line that holds an end, as the snap's mark says it: the points `p` with `normal` times `p` equal to `at`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct GuideLine {
    /// Of length 1.
    normal: P,
    at: f64,
}

impl DiacraftApp {
    /// The pull of the Drawing aids for `tool`, whose start is at `first` and whose pointer is at `pointer`, on the path of `onto` or none. Shift and
    /// Alt turn it off; `out` says what the ends are glued to and `marks` what the snap held the end to. `None` leaves the end where the snap put it.
    pub(in crate::edit) fn drawing_pull(
        &self,
        cx: &Cx,
        (tool, first, pointer, onto): (PenTool, P, P, Option<Onto>),
        (shift, alt): (bool, bool),
        out: &Landing,
        marks: &[Mark],
    ) -> Option<Pull> {
        let on_a_guide = matches!(out.end, Some(Target::Guides { .. }));
        let free = on_a_guide || matches!(out.end, None | Some(Target::Free(_)));
        let on = self.drawing_aids() && self.snap_settings_now().is_some_and(|settings| settings.snap);
        if shift || alt || !free || !on || held(marks) {
            return None;
        }
        // An end let go on the other vertex of the path it goes on from closes it: that vertex is a place, as a point is.
        if onto.is_some_and(|onto| geom::distance(pointer, onto.begin_and_close().1) <= cx.reach(HANDLE_REACH)) {
            return None;
        }
        let found = pull(tool, first, pointer, cx.reach(REACH_POINTS))?;
        let mut guides = marks.iter().filter_map(guide_line);
        match (guides.next(), guides.next()) {
            (None, _) if !on_a_guide => Some(found),
            (Some(guide), None) => meet(found, first, pointer, guide, cx.reach(MEETING_POINTS)),
            // Two guides hold the end together, and one with no mark holds it where it is.
            _ => None,
        }
    }
}

/// The dotted line that shows the direction of `pull` past its end.
pub(in crate::edit) fn paint_pull(painter: &Painter, t: &Tokens, cx: &Cx, pull: Pull) {
    let length = cx.reach(TRACE_POINTS);
    let beyond = (pull.end.0 + pull.way.0 * length, pull.end.1 + pull.way.1 * length);
    painter.extend(crate::edit::overlay::paint::dotted(cx, &[cx.screen_at(pull.end), cx.screen_at(beyond)], t));
}

/// Drops the marks of the end, those from `of_start` on, but for a guide's line, which a pulled end stays on.
pub(in crate::edit) fn keep_guide_marks(marks: &mut Vec<Mark>, of_start: usize) {
    let mut seen = 0_usize;
    marks.retain(|mark| {
        seen += 1;
        seen <= of_start || guide_line(mark).is_some()
    });
}

/// Whether the snap held the end to something that stays against a direction: a point, an outline, a guide point or an extension line. A guide's line holds
/// one coordinate and is no such thing (`guide_line`). The grid, the ruler and the alignment lines give way.
fn held(marks: &[Mark]) -> bool {
    marks.iter().any(|mark| match mark {
        Mark::Place { target, hit, .. } => {
            *hit && matches!(
                target,
                SnapTarget::ConnectionPoint
                    | SnapTarget::Handle
                    | SnapTarget::Vertex
                    | SnapTarget::Outline
                    | SnapTarget::Intersection
                    | SnapTarget::Guide
            )
        }
        Mark::Extension { hit, .. } => *hit,
        Mark::Line { .. } | Mark::Gap { .. } | Mark::Size { .. } | Mark::Angle { .. } => false,
    })
}

/// The guide's line that `mark` says the end was held to, if it says one.
fn guide_line(mark: &Mark) -> Option<GuideLine> {
    let Mark::Line { axis, normal, at, targets, hit: true, .. } = mark else { return None };
    if !targets.contains(&SnapTarget::Guide) {
        return None;
    }
    let normal = match (normal, axis) {
        (Some(angle), _) => (angle.cos(), angle.sin()),
        (None, Axis::X) => (1.0, 0.0),
        (None, Axis::Y) => (0.0, 1.0),
    };
    Some(GuideLine { normal, at: *at })
}

/// The end of `found` moved to where its direction from `start` meets `guide`: `None` where the direction runs along the guide, where the meeting place is
/// behind the start or at it, and where it is farther than `reach` inches from `pointer`, so that the guide holds the end alone.
fn meet(found: Pull, start: P, pointer: P, guide: GuideLine, reach: f64) -> Option<Pull> {
    let start = (sent(start.0), sent(start.1));
    // The step along the direction is 1 on each axis it moves on, so that the two sides of a square are one number.
    let long = found.way.0.abs().max(found.way.1.abs());
    let (x, y) = (found.way.0 / long, found.way.1 / long);
    let across = guide.normal.0 * x + guide.normal.1 * y;
    let along = sent((guide.at - guide.normal.0 * start.0 - guide.normal.1 * start.1) / across);
    let end = (start.0 + along * x, start.1 + along * y);
    // A direction along the guide divides by nothing: the meeting place is no number, or far away, and both fail the reach.
    (along > 0.0 && geom::distance(end, pointer) <= reach).then_some(Pull { end, ..found })
}

/// Where an end that the pointer puts at `pointer` is pulled to from `start` for `tool`: the foot of the pointer on the nearest of the tool's directions
/// that is within `reach` inches of it. `None` for a tool with no directions, outside the reach, at the start itself and for a number that is none.
fn pull(tool: PenTool, start: P, pointer: P, reach: f64) -> Option<Pull> {
    let (all, diagonals) = match tool {
        PenTool::Line => (true, false),
        PenTool::Rectangle | PenTool::Ellipse => (false, true),
        PenTool::Arc | PenTool::Freeform | PenTool::Pencil => (false, false),
    };
    let start = (sent(start.0), sent(start.1));
    let (dx, dy) = (pointer.0 - start.0, pointer.1 - start.1);
    let mut nearest: Option<(f64, f64, u16, f64, f64)> = None;
    for (degrees, x, y) in DIRECTIONS {
        if !(all || (diagonals && x != 0.0 && y != 0.0)) {
            continue;
        }
        // The square of the step's length: 1 along an axis, 2 on a diagonal.
        let square = x * x + y * y;
        let along = (dx * x + dy * y) / square;
        let off = (dx * y - dy * x).abs() / square.sqrt();
        if along > 0.0 && off <= reach && nearest.is_none_or(|best| off < best.0) {
            nearest = Some((off, along, degrees, x, y));
        }
    }
    let (_, along, degrees, x, y) = nearest?;
    // Rounded as it is sent, so that the two sides of a square are one number.
    let along = sent(along);
    let end = (start.0 + along * x, start.1 + along * y);
    let length = (x * x + y * y).sqrt();
    (along > 0.0 && end.0.is_finite() && end.1.is_finite()).then_some(Pull { end, degrees, way: (x / length, y / length) })
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/edit/drawing/draw/aids/tests.rs"]
mod tests;
