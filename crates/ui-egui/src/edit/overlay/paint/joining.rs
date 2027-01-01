//! The marks of a connector being joined: the connection points, the highlight of what its end would be glued to, and the line to where it would end.

use diacraft_engine::doc::Document;
use diacraft_engine::draw;
use egui::epaint::PathShape;
use egui::{Painter, Stroke, vec2};

use super::{DASH, GAP, MAX_POINTS_MARKED, clipped_dashes, paint_lit_point, paint_marks, paint_path, preview_paths, screen_path};
use crate::edit::Cx;
use crate::edit::drags::gesture::{Gesture, Mode, Target, Which};
use crate::edit::drags::live_ends::end_of;
use crate::edit::geom::{self, P};
use crate::edit::scene::{Item, Kind, Scene};
use crate::window::theme::Tokens;

/// The radius of the mark at a connector's end, in points.
const END_RADIUS: f32 = 5.0;
/// The reach of a connection point's cross, in points.
const POINT_ARM: f32 = 3.0;
/// The most shapes whose connection points are marked at once when the Connector tool is on.
const MAX_MARKED: usize = 300;

/// Crosses at the connection points of the shapes in view, and the one under the pointer lit; the shape a connector would be glued to
/// is outlined in green. The shape `barred`, which the dragged end may not join, has neither.
pub(in crate::edit) fn paint_points(
    painter: &Painter,
    t: &Tokens,
    cx: &Cx,
    scene: &Scene,
    doc: &Document,
    focus: Option<Target>,
    barred: Option<u32>,
) {
    let view = cx.view.visible(cx.area);
    let shown =
        scene.items.iter().filter(|i| i.kind != Kind::Connector && Some(i.id) != barred).filter(|i| geom::overlaps(i.bounds, view)).take(MAX_MARKED);
    let focus = focus.filter(|target| target.joins().is_none_or(|id| Some(id) != barred));
    let lit = match focus {
        Some(Target::Point { id, index, at }) => Some((id, index, at)),
        // A place on an edge, a connector or a line is marked as a connection point is: the point a release would glue to.
        Some(Target::Along { id, at }) => Some((id, u32::MAX, at)),
        _ => None,
    };
    // The crosses, at most MAX_POINTS_MARKED of them a frame (the shapes first in the page's order); the point a release would glue to is drawn
    // after them, whatever the count.
    let mut left = MAX_POINTS_MARKED;
    'shapes: for item in shown {
        for point in scene.points(doc, item.id) {
            if lit.is_some_and(|(id, index, _)| (id, index) == (item.id, point.index)) {
                continue;
            }
            if left == 0 {
                break 'shapes;
            }
            left -= 1;
            crate::work::count(|w| w.points_marked += 1);
            let at = cx.screen_at(point.at);
            let stroke = Stroke::new(1.25, t.glue_point);
            painter.line_segment([at + vec2(-POINT_ARM, -POINT_ARM), at + vec2(POINT_ARM, POINT_ARM)], stroke);
            painter.line_segment([at + vec2(-POINT_ARM, POINT_ARM), at + vec2(POINT_ARM, -POINT_ARM)], stroke);
        }
    }
    if let Some((.., at)) = lit {
        crate::work::count(|w| w.points_marked += 1);
        paint_lit_point(painter, t, cx.screen_at(at));
    }
    if let Some(Target::Shape(id)) = focus
        && let Some(item) = scene.get(id)
    {
        for path in preview_paths(item) {
            let points = screen_path(cx, &path);
            painter.add(PathShape::convex_polygon(points.clone(), t.glue_halo, Stroke::NONE));
            paint_path(painter, points, Stroke::new(2.0, t.glue_on));
        }
    }
}

/// The line of a new connector: with both ends free or held by guides, and of no master of its own, the one that the release draws, and else the straight one ([`paint_rubber_line`]).
pub(super) fn paint_join(painter: &Painter, t: &Tokens, cx: &Cx, (scene, doc): (&Scene, Option<&Document>), gesture: &Gesture) {
    let Mode::Join { from, master } = &gesture.mode else { return };
    // A free begin goes where the snap puts it.
    let from = gesture.landing.start.unwrap_or(*from);
    let start = match from {
        Target::Free(p) | Target::Point { at: p, .. } | Target::Along { at: p, .. } | Target::Guides { at: p, .. } => p,
        Target::Shape(id) => scene.get(id).map_or(gesture.origin, Item::centre),
    };
    let is_free = master.is_none() && is_free_place(&from);
    let line = doc.filter(|_| is_free).and_then(|doc| released(doc, cx.page, None, [start, end_of(gesture).1], gesture));
    paint_rubber_line(painter, t, cx, (start, line), gesture);
}

/// The line of connector `id` while its end `end` is dragged, the other end at `fixed`: the one that the release draws where both are free, and else the straight one.
pub(super) fn paint_reshape(painter: &Painter, t: &Tokens, cx: &Cx, doc: Option<&Document>, (id, end, fixed): (u32, Which, P), gesture: &Gesture) {
    let to = end_of(gesture).1;
    let (which, ends) = if end == Which::Begin { (draw::Which::Begin, [to, fixed]) } else { (draw::Which::End, [fixed, to]) };
    let line = doc.and_then(|doc| released(doc, cx.page, Some((id, which)), ends, gesture));
    paint_rubber_line(painter, t, cx, (fixed, line), gesture);
}

/// The line that the release draws between `ends`, where the dragged end goes to a free place.
fn released(doc: &Document, page: u32, of: Option<(u32, draw::Which)>, ends: [P; 2], gesture: &Gesture) -> Option<Vec<P>> {
    is_free_place(&end_of(gesture).0).then(|| draw::free_line(doc, page, of, ends)).flatten()
}

/// Whether an end at `target` is a free one for the line that is drawn: on nothing, or held by a guide, which has no box to go round.
fn is_free_place(target: &Target) -> bool {
    matches!(target, Target::Free(_) | Target::Guides { .. })
}

/// The dashed line from where a connector is fixed to where it would end (a free end where the snap puts it): along `line` where that is known, and else straight. It is green when that end would
/// be glued, and what the snap pulled the end to is marked. An end on a shape that it may not join shows as one that is not glued.
pub(super) fn paint_rubber_line(painter: &Painter, t: &Tokens, cx: &Cx, (fixed, line): (P, Option<Vec<P>>), gesture: &Gesture) {
    let (target, end) = end_of(gesture);
    let free = matches!(target, Target::Free(_));
    let glued = !free && gesture.forbidden.refused().is_none();
    let colour = if glued { t.glue_on } else { t.edit_line };
    let points = line.map_or_else(|| vec![cx.screen_at(fixed), cx.screen_at(end)], |line| screen_path(cx, &line));
    painter.extend(clipped_dashes(painter.clip_rect(), &points, Stroke::new(1.75, colour), DASH, GAP));
    if free || matches!(target, Target::Guides { .. }) {
        paint_marks(painter, t, cx, &gesture.landing.marks);
    }
    painter.circle(cx.screen_at(end), END_RADIUS, if glued { t.glue_on } else { t.glue_off }, Stroke::new(1.5, t.edit_line));
}
