//! The look of a selection: the net a drag from empty page draws, the marks of one shape selected, and the
//! marks of several.
//!
//! The rules are `docs/commands/shapes.md`, "What a selection looks like": the net, one shape's box, eight
//! handles and rotation handle, several shapes' frames and their joint box, a group as one shape, and a
//! connector's ends. **A shape's cells turn marks off**: `NoAlignBox` leaves out the thin line round the
//! shape, `NoObjHandles` its sizing, rotation and end handles. Every colour is a theme token (`theme::Tokens`) and every size is in
//! `theme::select`, in screen points, so the marks keep their size at every zoom. The box of several shapes is the joint box the engine
//! stretches from, grown by `select::BOX_MARGIN`, so what is drawn is what the handles resize (`Mode::ResizeSet`, `Mode::RotateSet`).
//! With a member of a turned or flipped group among them the box is turned as the first of them lies ([`turned_set`]).

mod turned_set;

pub(in crate::edit) use turned_set::{TurnedFrame, TurnedSet, group_frames};

use diacraft_engine::draw::protect::SizeLocks;
use egui::{Color32, CornerRadius, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, vec2};

use crate::app::DiacraftApp;
use crate::edit::drags::gesture::{Gesture, Mode, page_cursor, resize_cursor, rotation_handle};
use crate::edit::geom::{self, Basis, Handle, P};
use crate::edit::overlay::select_many::Marks;
use crate::edit::scene::{Item, Kind, MAX_MARKED, Scene, SetFrame};
use crate::edit::{Cx, HANDLE_REACH};
use crate::window::theme::{Tokens, select};

/// How far the arc of the rotation glyph runs, in degrees, and where it starts: round most of a circle, from just right of the top, clockwise on the screen, to just left of
/// it, where the arrowhead is.
const ARC_START: f32 = -60.0;
const ARC_SWEEP: f32 = 285.0;
/// How many straight pieces the arc is cut into, and the arrowhead's length and half-width, in points.
const ARC_PIECES: usize = 24;
const HEAD_LENGTH: f32 = 4.5;
const HEAD_HALF_WIDTH: f32 = 4.0;

/// The distance between the dots of the lasso's trail, and a dot's radius, in screen points ("a thin grey dotted trail"; the dots are still).
const TRAIL_SPACING: f32 = 3.0;
const TRAIL_DOT: f32 = 0.75;

/// The least a side of a joint box may be, in inches, for its handles to work: under a millionth there is nothing to stretch from.
pub(in crate::edit) const MIN_JOINT: f64 = 1.0e-6;

/// Where the marks of a combined box are on the page: the box grown `margin` inches off the joint box, its handles that are shown (`geom::visible_handles` at the handle size) and
/// where the rotation handle's glyph is, above the middle of its top (`None`, and no rotation handle, when every shape of the set is locked against turning).
/// The joint box is square to the page, or turned where a member of a turned or flipped group is in the set (`frame`).
pub(in crate::edit) struct Combined {
    /// The box drawn, from its lower left round.
    pub corners: [P; 4],
    /// The joint box inside it, which the handles stand off.
    pub basis: Basis,
    pub margin: f64,
    pub handles: Vec<(Handle, P)>,
    pub glyph: Option<P>,
    pub frame: Option<TurnedFrame>,
    /// The middle of the joint box, which the set turns about until the pin is moved.
    pub middle: P,
    /// Whether a stretch would change a shape: none when their size locks leave them all alone.
    stretches: bool,
}

/// What a press on the combined box of several shapes comes to.
pub(in crate::edit) enum OnBox {
    /// The press is on none of its handles.
    Off,
    /// It is on a handle that has nothing to do (the joint box has no size): the press keeps the selection and starts nothing.
    Dead,
    /// It starts this drag.
    Start(Mode),
}

impl Combined {
    pub(in crate::edit) fn of(frame: &SetFrame, turned: Option<&TurnedSet>, cx: &Cx) -> Option<Combined> {
        let margin = cx.reach(select::BOX_MARGIN);
        match turned {
            Some(set) => Some(Combined::turned(set, margin, cx)),
            None => Combined::square(frame, margin, cx),
        }
    }

    /// The box square to the page round the shapes of `frame`.
    fn square(frame: &SetFrame, margin: f64, cx: &Cx) -> Option<Combined> {
        let joint = frame.joint;
        let (lo, hi) = grown(joint, margin)?;
        let basis = Basis { origin: joint.0, ex: (1.0, 0.0), ey: (0.0, 1.0), w: joint.1.0 - joint.0.0, h: joint.1.1 - joint.0.1 };
        // With `NoObjHandles` set on every shape of the set, the box round them has no handles either.
        let handles = handles_on(frame.handled, (lo, hi), cx).into_iter().map(|h| (h, h.at(lo, hi))).collect();
        let glyph = frame.rotates.then(|| glyph_of(lo, hi, cx));
        let middle = ((joint.0.0 + joint.1.0) / 2.0, (joint.0.1 + joint.1.1) / 2.0);
        let corners = [lo, (hi.0, lo.1), hi, (lo.0, hi.1)];
        Some(Combined { corners, basis, margin, handles, glyph, frame: None, middle, stretches: frame.stretches })
    }

    /// The box turned as the set is, its handles and glyph carried with it.
    fn turned(set: &TurnedSet, margin: f64, cx: &Cx) -> Combined {
        let basis = set.basis;
        let (lo, hi) = ((-margin, -margin), (basis.w + margin, basis.h + margin));
        let handles = handles_on(set.handled, (lo, hi), cx).into_iter().map(|h| (h, basis.to_page(h.at(lo, hi)))).collect();
        let glyph = set.rotates.then(|| basis.to_page(glyph_of(lo, hi, cx)));
        let middle = basis.to_page((basis.w / 2.0, basis.h / 2.0));
        let corners = basis.corners_of(lo, hi);
        Combined { corners, basis, margin, handles, glyph, frame: Some(set.frame), middle, stretches: set.stretches }
    }

    /// The handle of the box nearest `p` within `reach` inches, with its distance: **none when a stretch would leave every shape alone** (their size locks: the
    /// release would be refused in words), so that a press there is what lies under it.
    fn handle_at(&self, p: P, reach: f64) -> Option<(Handle, f64)> {
        if !self.stretches {
            return None;
        }
        self.handles.iter().map(|(handle, at)| (*handle, geom::distance(*at, p))).filter(|(_, d)| *d <= reach).min_by(|a, b| a.1.total_cmp(&b.1))
    }
}

impl DiacraftApp {
    /// The shapes of the selection on the page of `scene`, the primary first.
    pub(crate) fn selected_items<'a>(&self, scene: &'a Scene) -> Vec<&'a Item> {
        self.ui.edit.selection.iter().filter_map(|id| scene.get(*id)).collect()
    }

    /// What a press at the page point `p` does on the combined box of the shapes selected: a handle stretches them as one, the rotation handle turns them as one about the
    /// middle of their joint box. Handles are looked for before the rotation handle, as a single shape's are. A set whose joint box has no width or no height has nothing to start.
    pub(in crate::edit) fn press_combined(&self, cx: &Cx, p: P) -> OnBox {
        let Some(scene) = self.ui.edit.scene.as_ref() else { return OnBox::Off };
        if self.ui.edit.selection().len() < 2 {
            return OnBox::Off;
        }
        let Some((combined, turned)) = self.combined(cx, scene) else { return OnBox::Off };
        let reach = cx.reach(HANDLE_REACH);
        let handle = combined.handle_at(p, reach).map(|(handle, _)| handle);
        let glyph = combined.glyph.filter(|glyph| geom::distance(*glyph, p) <= reach);
        if handle.is_none() && glyph.is_none() {
            return OnBox::Off;
        }
        let Combined { basis, margin, frame, middle, .. } = combined;
        if !(basis.w > MIN_JOINT && basis.h > MIN_JOINT) {
            return OnBox::Dead;
        }
        match (handle, glyph) {
            (Some(handle), _) => {
                let ids = turned.map_or_else(|| self.ui.edit.selection().to_vec(), |set| set.ids.clone());
                OnBox::Start(Mode::ResizeSet { ids, handle, basis, margin, frame })
            }
            (None, Some(grab)) => {
                let ids = turned.map_or_else(|| self.ui.edit.selection().to_vec(), |set| set.turners.clone());
                // The pin of the set is the middle of its joint box until it is dragged (`pin.rs`).
                let pin = self.pin_of_set().unwrap_or(middle);
                OnBox::Start(Mode::RotateSet { ids, pin, grab })
            }
            (None, None) => OnBox::Off,
        }
    }

    /// The pointer over the handles of the combined box of several shapes: the two-headed arrow along a handle's direction, the grabbing hand over the rotation handle.
    pub(in crate::edit) fn combined_cursor(&self, cx: &Cx, p: P) -> Option<egui::CursorIcon> {
        let scene = self.ui.edit.scene.as_ref()?;
        if self.ui.edit.selection().len() < 2 {
            return None;
        }
        let (combined, _) = self.combined(cx, scene)?;
        let reach = cx.reach(HANDLE_REACH);
        if let Some((handle, _)) = combined.handle_at(p, reach) {
            return Some(combined.frame.map_or_else(|| page_cursor(handle), |_| resize_cursor(&combined.basis, handle)));
        }
        combined.glyph.is_some_and(|glyph| geom::distance(glyph, p) <= reach).then_some(egui::CursorIcon::Grab)
    }
}

/// The handles shown on the box `lo` to `hi` of its own axes, when `handled`.
fn handles_on(handled: bool, (lo, hi): (P, P), cx: &Cx) -> Vec<Handle> {
    if !handled {
        return Vec::new();
    }
    geom::visible_handles(lo, hi, cx.view.scale(), f64::from(select::HANDLE))
}

/// The places that make a shape's part of the joint box of a selection, as the engine takes them (`shape.resize` with `ids`, `shape.rotate`): the four corners of its box
/// on the page, and for a connector its two ends and nothing else.
pub(in crate::edit) fn joint_points(item: &Item) -> Vec<P> {
    match (item.kind, item.ends) {
        (Kind::Connector, Some((begin, end))) => vec![begin, end],
        _ => item.corners.to_vec(),
    }
}

/// The box `(lo, hi)` grown by `margin` inches on every side; `None` where the result is not a number.
fn grown((lo, hi): (P, P), margin: f64) -> Option<(P, P)> {
    let (lo, hi) = ((lo.0 - margin, lo.1 - margin), (hi.0 + margin, hi.1 + margin));
    [lo.0, lo.1, hi.0, hi.1].iter().all(|v| v.is_finite()).then_some((lo, hi))
}

/// Where the rotation handle's glyph of a combined box `lo`, `hi` is on the page: above the middle of its top.
pub(in crate::edit) fn glyph_of(lo: P, hi: P, cx: &Cx) -> P {
    ((lo.0 + hi.0) / 2.0, hi.1 + cx.reach(select::ROTATE_CENTRE))
}

/// The screen points of a shape's four corners, if they are all numbers.
fn screen_corners(cx: &Cx, item: &Item) -> Option<[Pos2; 4]> {
    let points = item.corners.map(|p| cx.screen_at(p));
    points.iter().all(|p| p.x.is_finite() && p.y.is_finite()).then_some(points)
}

/// The place the four points cover if they are the corners of a rectangle with its sides along the screen's.
fn upright(points: &[Pos2]) -> Option<Rect> {
    let r = Rect::from_points(points);
    let near = |a: f32, b: f32| (a - b).abs() < 0.01;
    points.iter().all(|p| (near(p.x, r.min.x) || near(p.x, r.max.x)) && (near(p.y, r.min.y) || near(p.y, r.max.y))).then_some(r)
}

/// A line of `stroke` round a shape's corners: a rectangle (which the painter lays on whole pixels, so that it is crisp) when they are upright, else the turned outline.
fn paint_outline(painter: &Painter, points: [Pos2; 4], stroke: Stroke) {
    match upright(&points) {
        Some(rect) => {
            painter.rect_stroke(rect, CornerRadius::ZERO, stroke, StrokeKind::Middle);
        }
        None => {
            painter.add(Shape::closed_line(points.to_vec(), stroke));
        }
    }
}

/// The net of a drag from empty page, from the press to the pointer: the veil, over the picture of the shapes and whatever the editing layer painted, and its outline.
/// The pointer's own crosshair is the window's cursor (`canvas_cursor`).
pub(in crate::edit) fn paint_net(painter: &Painter, t: &Tokens, cx: &Cx, gesture: &Gesture) {
    let (lo, hi) = geom::ordered(gesture.origin, gesture.now);
    let rect = Rect::from_two_pos(cx.screen_at(lo), cx.screen_at(hi));
    if !(rect.min.x.is_finite() && rect.min.y.is_finite() && rect.max.x.is_finite() && rect.max.y.is_finite()) {
        return;
    }
    painter.rect(rect, CornerRadius::ZERO, t.net_fill, Stroke::new(select::NET_LINE, t.net_line), StrokeKind::Inside);
}

/// The trail the Lasso Select tool's pointer leaves, from the press to where it is: a thin dotted line in the net's outline grey. It is not closed (the loop closes itself when
/// the button comes up), and nothing moves in it: every dot stays where it was put.
pub(in crate::edit) fn paint_trail(painter: &Painter, t: &Tokens, cx: &Cx, trail: &[P]) {
    let line: Vec<Pos2> = trail.iter().map(|p| cx.screen_at(*p)).filter(|p| p.x.is_finite() && p.y.is_finite()).collect();
    if line.len() >= 2 {
        painter.extend(Shape::dotted_line(&line, t.net_line, TRAIL_SPACING, TRAIL_DOT));
    }
}

/// The marks of the selection `marks` on the page `cx`: with `handles` off (a drag is on, the Text Block tool shows its own) the frames and the box only.
pub(in crate::edit) fn paint_selection(painter: &Painter, t: &Tokens, cx: &Cx, marks: &Marks<'_>, handles: bool) {
    match (marks.count, marks.items.as_slice()) {
        (0, _) => {}
        (1, [item]) => paint_single(painter, t, cx, item, handles),
        _ => paint_several(painter, t, cx, marks, handles),
    }
}

/// The thin line round a box given by its corners on the page, in the look of the box of one shape selected.
pub(in crate::edit) fn paint_box(painter: &Painter, t: &Tokens, cx: &Cx, corners: [P; 4]) {
    let points = corners.map(|p| cx.screen_at(p));
    if points.iter().all(|p| p.x.is_finite() && p.y.is_finite()) {
        paint_outline(painter, points, Stroke::new(select::BOX_LINE, t.select_box));
    }
}

/// One shape: no frame and no primary mark; the box on its own box, the eight handles and the rotation handle. A connector has its two ends.
fn paint_single(painter: &Painter, t: &Tokens, cx: &Cx, item: &Item, handles: bool) {
    if item.kind == Kind::Connector {
        if handles && !item.no_obj_handles {
            paint_ends(painter, t, cx, item);
        }
        return;
    }
    let Some(corners) = screen_corners(cx, item) else { return };
    if !item.no_align_box {
        paint_outline(painter, corners, Stroke::new(select::BOX_LINE, t.select_box));
    }
    // The sizing handles go by `resizable`: a shape locked against turning keeps them and loses the rotation handle alone.
    if !handles || !item.resizable() || item.no_obj_handles {
        return;
    }
    // The eight handles sit on the shape's own box where its turn and its flips carry it.
    let mut north = false;
    if let Some(basis) = item.basis() {
        let (lo, hi) = basis.local_box();
        for handle in geom::visible_handles(lo, hi, cx.view.scale(), f64::from(select::HANDLE)) {
            north |= handle == Handle::North;
            let held = handle_held(handle, item.size_locks);
            paint_handle(painter, t, cx.screen_at(basis.to_page(handle.at(lo, hi))), held);
        }
    }
    if let Some((top, glyph)) = rotation_handle(item, cx) {
        paint_rotation(painter, t, cx.screen_at(top), cx.screen_at(glyph), north);
    }
}

/// Several shapes: a frame on each (the primary's twice as thick, drawn last so that it lies over the others), the thin frame of each group a member of a turned group is in,
/// and with `handles` the one box round them all. A selection of more shapes than have frames of their own shows its box with no handles too, so that what is selected is seen.
fn paint_several(painter: &Painter, t: &Tokens, cx: &Cx, marks: &Marks<'_>, handles: bool) {
    for group in &marks.groups {
        paint_box(painter, t, cx, group.corners);
    }
    for (n, item) in marks.items.iter().enumerate().rev() {
        crate::work::count(|w| w.selection_marks += 1);
        paint_member(painter, t, cx, item, if n == 0 { select::FRAME_PRIMARY } else { select::FRAME });
    }
    if !handles && marks.count <= MAX_MARKED {
        return;
    }
    let Some(combined) = marks.frame.as_ref().and_then(|frame| Combined::of(frame, marks.turned.as_deref(), cx)) else { return };
    let corners = combined.corners.map(|p| cx.screen_at(p));
    if corners.iter().any(|p| !(p.x.is_finite() && p.y.is_finite())) {
        return;
    }
    paint_outline(painter, corners, Stroke::new(select::BOX_LINE, t.select_box));
    if !handles {
        return;
    }
    let mut north = false;
    for (handle, at) in &combined.handles {
        north |= *handle == Handle::North;
        paint_handle(painter, t, cx.screen_at(*at), false);
    }
    if let Some(glyph) = combined.glyph {
        let [_, _, c2, c3] = combined.corners;
        let top = ((c3.0 + c2.0) / 2.0, (c3.1 + c2.1) / 2.0);
        paint_rotation(painter, t, cx.screen_at(top), cx.screen_at(glyph), north);
    }
}

/// The frame of a member of several shapes: its own box, `width` points thick, with no fill; a connector's path drawn again in the same colour.
fn paint_member(painter: &Painter, t: &Tokens, cx: &Cx, item: &Item, width: f32) {
    const MOST: usize = 4_096;
    let stroke = Stroke::new(width, t.select_frame);
    if item.kind == Kind::Connector {
        if item.curves.is_empty() {
            for path in &item.outline {
                let points: Vec<Pos2> = path.iter().map(|p| cx.screen_at(*p)).collect();
                if points.len() >= 2 && points.iter().all(|p| p.x.is_finite() && p.y.is_finite()) {
                    painter.add(Shape::line(points, stroke));
                }
            }
            return;
        }
        let clip = painter.clip_rect().expand(width.max(1.0) + 1.0);
        let (lo, hi) = if clip.min.x.is_finite() && clip.min.y.is_finite() && clip.max.x.is_finite() && clip.max.y.is_finite() {
            (cx.page_at(Pos2::new(clip.min.x, clip.max.y)), cx.page_at(Pos2::new(clip.max.x, clip.min.y)))
        } else {
            ((f64::NEG_INFINITY, f64::NEG_INFINITY), (f64::INFINITY, f64::INFINITY))
        };
        let mut left = MOST;
        for curve in &item.curves {
            for run in curve.flattened_within(0.25 / cx.view.scale(), (lo, hi), left) {
                left = left.saturating_sub(run.len());
                let points: Vec<Pos2> = run.iter().map(|p| cx.screen_at(*p)).collect();
                if points.len() >= 2 && points.iter().all(|p| p.x.is_finite() && p.y.is_finite()) {
                    painter.add(Shape::line(points, stroke));
                }
            }
        }
        for (_, path) in item.straight() {
            let points: Vec<Pos2> = path.iter().map(|p| cx.screen_at(*p)).collect();
            if points.len() >= 2 && points.iter().all(|p| p.x.is_finite() && p.y.is_finite()) {
                painter.add(Shape::line(points, stroke));
            }
        }
        return;
    }
    if let Some(corners) = screen_corners(cx, item).filter(|_| !item.no_align_box) {
        paint_outline(painter, corners, stroke);
    }
}

/// Whether the size locks `locks` hold the handle `handle`: a lock on an axis marks the handles that move along it (`LockWidth` the four corners and the
/// middles of the upright sides, `LockHeight` the corners and the middles of the level sides). Locks that keep the size whole, both of these or either with
/// `LockAspect`, mark all eight. `LockAspect` alone holds none, since all eight handles still move in proportion.
fn handle_held(handle: Handle, locks: SizeLocks) -> bool {
    let (x, y) = handle.edges();
    // A handle that moves both axes is barred only where the size is kept whole.
    locks.bars_handle(true, true) || (x != 0 && locks.width) || (y != 0 && locks.height)
}

/// A selection handle: a circle filled white, with a ring of the box's grey, `select::HANDLE` across all told. A handle that `held` marks has a thin line
/// through it from its lower left to its upper right, in the grey of its ring.
pub(in crate::edit) fn paint_handle(painter: &Painter, t: &Tokens, at: Pos2, held: bool) {
    if at.x.is_finite() && at.y.is_finite() {
        painter.circle(at, (select::HANDLE - select::HANDLE_RING) / 2.0, t.handle_fill, Stroke::new(select::HANDLE_RING, t.select_box));
        if held {
            paint_bar(painter, at, select::HANDLE / 2.0, t.select_box);
        }
    }
}

/// A thin line through `at` from the lower left to the upper right of a round mark `radius` points across, in `colour`: the mark of a handle that a
/// lock holds. Nothing at a place that is not a number.
fn paint_bar(painter: &Painter, at: Pos2, radius: f32, colour: Color32) {
    if !(at.x.is_finite() && at.y.is_finite() && radius.is_finite()) {
        return;
    }
    let reach = radius * std::f32::consts::FRAC_1_SQRT_2;
    painter.line_segment([at + vec2(-reach, reach), at + vec2(reach, -reach)], Stroke::new(select::BOX_LINE, colour));
}

/// The rotation handle: a circular arrow (most of a ring with an arrowhead) centred on `glyph`, on a stem that leaves the box line at `top` (the top middle handle's edge when
/// that handle is shown, `handle`) and ends at the ring.
fn paint_rotation(painter: &Painter, t: &Tokens, top: Pos2, glyph: Pos2, handle: bool) {
    let way = glyph - top;
    let length = way.length();
    if !(length.is_finite() && length > 0.5) {
        return;
    }
    let up = way / length;
    let (from, to) = (top + up * if handle { select::HANDLE / 2.0 } else { 0.0 }, glyph - up * (select::ROTATE_GLYPH / 2.0));
    painter.line_segment([from, to], Stroke::new(select::ROTATE_STEM, t.select_box));
    // The arc is drawn turned with the stem, so that the glyph of a turned shape is turned with it and its arrowhead stays by the stem.
    let turn = up.y.atan2(up.x) + std::f32::consts::FRAC_PI_2;
    let radius = (select::ROTATE_GLYPH - select::ROTATE_RING) / 2.0;
    let at = |degrees: f32| {
        let angle = degrees.to_radians() + turn;
        glyph + vec2(angle.cos(), angle.sin()) * radius
    };
    let arc: Vec<Pos2> = (0..=ARC_PIECES).map(|i| at(ARC_START + ARC_SWEEP * i as f32 / ARC_PIECES as f32)).collect();
    painter.add(Shape::line(arc, Stroke::new(select::ROTATE_RING, t.select_box)));
    // The head at the end of the arc, pointing along it.
    let end = ARC_START + ARC_SWEEP;
    let tip_at = at(end);
    let angle = end.to_radians() + turn;
    let (outward, along) = (vec2(angle.cos(), angle.sin()), vec2(-angle.sin(), angle.cos()));
    painter.add(Shape::convex_polygon(
        vec![tip_at + along * HEAD_LENGTH, tip_at - along * 0.5 + outward * HEAD_HALF_WIDTH, tip_at - along * 0.5 - outward * HEAD_HALF_WIDTH],
        t.select_box,
        Stroke::NONE,
    ));
}

/// A connector's two ends: a green disc with a white halo where it is glued, a square where it is free (white with a grey ring at the begin, grey at the end).
/// An end that `LockBegin`, `LockEnd` or `LockWidth` holds has a thin line through it from its lower left to its upper right, in the grey of its edge.
fn paint_ends(painter: &Painter, t: &Tokens, cx: &Cx, item: &Item) {
    let Some((begin, end)) = item.ends else { return };
    for (n, (at, glue)) in [(begin, item.glue[0]), (end, item.glue[1])].into_iter().enumerate() {
        let at = cx.screen_at(at);
        if !(at.x.is_finite() && at.y.is_finite()) {
            continue;
        }
        let held = item.end_locks.get(n).copied().unwrap_or(false);
        if glue.is_some() {
            painter.circle_filled(at, select::END_DISC / 2.0 + select::END_HALO, t.handle_fill);
            painter.circle_filled(at, select::END_DISC / 2.0, t.glue_on);
            if held {
                paint_bar(painter, at, select::END_DISC / 2.0, t.select_box);
            }
        } else {
            let fill = if n == 0 { t.handle_fill } else { t.select_box };
            painter.rect(
                Rect::from_center_size(at, vec2(select::END_SQUARE, select::END_SQUARE)),
                CornerRadius::ZERO,
                fill,
                Stroke::new(select::BOX_LINE, t.select_box),
                StrokeKind::Inside,
            );
            if held {
                paint_bar(painter, at, select::END_SQUARE / 2.0, t.select_box);
            }
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/overlay/select_look/tests.rs"]
mod tests;
