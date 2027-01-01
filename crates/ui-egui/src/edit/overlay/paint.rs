//! What the drawing area paints over the picture while editing: the preview of a drag, the connection points, the highlight of what a connector would be glued to.
//! The selection, its handles and the net of a drag from bare page are `select_look.rs`'s. Every colour is a theme token.

pub(in crate::edit) mod attach;
mod carried;
mod forbidden;
mod joining;
mod phases;

use std::sync::Arc;

use diacraft_engine::snap::{Axis, Target as SnapTarget};
use egui::{Painter, Pos2, Shape, Stroke, Vec2, pos2, vec2};

pub(in crate::edit) use self::joining::paint_points;
use self::joining::{paint_join, paint_reshape, paint_rubber_line};
use super::select_look;
use crate::app::DiacraftApp;
use crate::edit::drags::gesture::{Gesture, Mode, Which};
use crate::edit::drags::group_stretch::stretched_in_set;
use crate::edit::drags::set_stretch::{Go, Stretch};
use crate::edit::drags::snapping::Mark;
use crate::edit::geom::P;
use crate::edit::scene::{Item, Kind, Scene};
use crate::edit::{Cx, Tool};
use crate::panes::measure::regional;
use crate::window::theme::{self, Tokens};
use crate::window::widgets::closed_outline::closed_outline;
use crate::window::widgets::filled_polygon::filled_polygon;

/// How far, in points, the line of a snap runs past the shapes it joins on either side, the radius of the ring at a place snapped to, and the size of the ticks and the
/// arrowheads that end a gap's arrow.
const MARK_OVERHANG: f32 = 12.0;
const MARK_RADIUS: f32 = 5.5;
/// The space between the dots of an extension line, and the radius of one, in points.
const DOT_GAP: f32 = 4.0;
const DOT: f32 = 1.0;
const TICK: f32 = 5.0;
const ARROW: f32 = 5.0;
/// How long the ray of an angle mark is, in points.
const ANGLE_RAY: f32 = 56.0;
/// The size of the text of a label, and the room kept round it inside its plate, in points.
const LABEL_TEXT: f32 = 11.0;
const LABEL_PAD: f32 = 3.0;

/// The side of a handle's square of a text block (the Text Block tool), in points. The handles of a selected shape are the selection look's (`select_look.rs`, `theme::select`).
pub(in crate::edit) const HANDLE: f32 = 7.0;
/// The radius of the rotation handle of a text block, in points.
pub(in crate::edit) const ROTATION_RADIUS: f32 = 6.5;
/// The radius of the highlight under the pointer, in points.
const POINT_HIGHLIGHT: f32 = 6.0;
/// The most connection points marked in a frame, the point under the pointer apart (a file can turn View > Connection Points on, and 300 shapes of 256 points are 76,800
/// crosses a frame). Two line segments each: 0.29 ms a frame for the 4,096 (a kittest frame of 300 instances of 200 points, 0.46 ms with them and 0.18 ms without,
/// optimised test build). More than a page a person reads shows (a 30 by 30 grid of four-point shapes is 3,600).
pub const MAX_POINTS_MARKED: usize = 4_096;
/// Dashes of an outline that is a promise and not yet a fact, in points.
pub(in crate::edit) const DASH: f32 = 5.0;
pub(in crate::edit) const GAP: f32 = 3.0;

/// The most shapes a preview of a drag draws: a group of thousands of members is drawn by its box and the first of them, as a page of thousands of shapes is not read at all.
pub(in crate::edit) const MAX_PREVIEWED: usize = 2_000;

/// A label that waits to be placed: its text, the line it belongs to (where its arrow, ray or side is on the screen), and whether the text runs along that line (a gap of a
/// turned row) or stays level.
struct Tag {
    text: String,
    line: (Pos2, Pos2),
    along: bool,
}

impl DiacraftApp {
    /// Paints the editing layer of page `cx.page` over the picture, clipped to the drawing area; the net of a drag from empty page is painted last.
    /// `marks` is false while the page shows what a command would make: the selection's box and handles stand at the old places then.
    pub(crate) fn paint_edit(&self, painter: &Painter, t: &Tokens, cx: &Cx, marks: bool) {
        if marks {
            self.paint_edit_marks(painter, t, cx);
            // AutoConnect's arrows, flyout and the preview of the master under the pointer, over the marks (`autoconnect.rs`).
            self.paint_auto(painter, t, cx);
        }
        // Over the picture (`window_marks.rs`).
        self.paint_window_marks(painter, t, cx);
        let net = self.ui.edit.gesture.as_ref().filter(|g| matches!(g.mode, Mode::Marquee { .. }) && g.now != g.origin);
        if let Some(gesture) = net.filter(|_| self.ui.edit.scene.as_ref().is_some_and(|s| s.page == cx.page)) {
            select_look::paint_net(painter, t, cx, gesture);
        }
        // The Lasso Select tool's trail: a thin dotted line behind the crosshair, no veil and no box.
        if let Some(Mode::Lasso { trail, .. }) = self.ui.edit.gesture.as_ref().filter(|g| g.active).map(|g| &g.mode) {
            select_look::paint_trail(painter, t, cx, trail);
        }
        // The tip that names the place held (`snap_tip.rs`).
        self.paint_snap_tip(painter, t, cx);
    }

    fn paint_edit_marks(&self, painter: &Painter, t: &Tokens, cx: &Cx) {
        let edit = &self.ui.edit;
        let (Some(scene), Some(doc)) = (&edit.scene, self.session.document()) else {
            self.paint_pending(painter, t, cx);
            return;
        };
        if scene.page != cx.page {
            return;
        }
        let moving = edit.gesture.as_ref().filter(|g| g.active);
        // The buttons of the action tags lie over the shapes and under the handles.
        self.paint_action_tags(painter, t);
        // The selection stays painted where it was while a move is previewed elsewhere; the preview is what shows the new place.
        // The Text Block tool shows the block's handles and not the shape's. Text edited in place shows neither the selection nor any handle: its block has the dotted outline
        // (`text_view.rs`).
        let typing = edit.text.is_some();
        // While the Pencil shows marks on the shape the selection is its box alone: no handle of any kind under them (`points.rs`).
        // With a drawing tool on, several shapes selected show their outlines alone.
        let outlines = matches!(edit.tool, Tool::Draw(_)) && edit.selection.len() > 1;
        let with_handles = moving.is_none() && edit.tool != Tool::TextBlock && !typing && !outlines && !self.points_shown();
        if !typing {
            // A mark dragged shows the box of the outline the release would make in place of the box of the shape as it is.
            match moving.and_then(|gesture| self.dragged_box(cx, scene, gesture)) {
                Some(corners) => select_look::paint_box(painter, t, cx, corners),
                None => select_look::paint_selection(painter, t, cx, &self.marks_to_paint(cx, scene), with_handles),
            }
        }
        // The container of a member selected shows (`features/container.rs`).
        self.paint_container_glow(painter, t, cx);
        // The handles at the middle of the legs of the connector selected (`legs.rs`).
        if with_handles {
            self.paint_side_handles(painter, t, cx);
            self.paint_bow_handle(painter, t, cx);
            self.paint_leg_handles(painter, t, cx);
            self.paint_tip_handle(painter, t, cx);
            self.paint_control_handles(painter, t, cx);
            // The pin, drawn over the handles (`pin.rs`).
            self.paint_pin(painter, t, cx);
        }
        if edit.tool == Tool::TextBlock {
            self.paint_block(painter, t, cx);
        }
        // The connection points are marked while the Connector tool is on or a connector's end is dragged, with the one a release would glue to lit; and
        // with every tool while View > Connection Points is on, with none lit.
        let joining =
            edit.tool == Tool::Connector || moving.is_some_and(|g| matches!(g.mode, Mode::Join { .. } | Mode::Reshape { .. } | Mode::Arrow { .. }));
        // A shape that the dragged end may not join has no mark of glue: the sign stands on it (`paint/forbidden.rs`).
        let barred = moving.and_then(|g| g.forbidden.refused()).map(|(shape, _)| shape);
        if joining {
            let focus = moving.map(|g| g.target).or_else(|| edit.hover.map(|p| self.target_at(cx, p)));
            paint_points(painter, t, cx, scene, doc, focus, barred);
        } else if self.ui.show_connection_points {
            paint_points(painter, t, cx, scene, doc, None, barred);
        }
        if let Some(gesture) = moving {
            self.paint_gesture(painter, t, cx, scene, gesture);
            forbidden::paint_sign(painter, t, cx, scene, gesture);
        }
        // The vertices and the middle of each segment of the shape the Pencil is on (`points.rs`), and over them the ends of the path a drawing tool goes on from (`draw.rs`).
        self.paint_vertex_marks(painter, t, cx);
        self.paint_selected_vertices(painter, t, cx);
        // The extension lines of the shapes a drawing tool comes near, before its press (`extend.rs`).
        self.paint_extension_marks(painter, t, cx);
        self.paint_pending(painter, t, cx);
        self.paint_shape_focus(painter, t, cx);
    }

    /// The outlines of an edit that has been made and whose picture has not come yet.
    fn paint_pending(&self, painter: &Painter, t: &Tokens, cx: &Cx) {
        let Some(after) = self.ui.edit.after.as_ref().filter(|a| a.page == cx.page) else { return };
        // The copy of the shapes that were moved stays where they were let go.
        if let Some(by) = self.ui.edit.look.is_let_go() {
            return self.paint_copy(painter, t, cx, by);
        }
        for path in &after.paths {
            let points = screen_path(cx, path);
            fill_path(painter, t, &points);
            paint_path(painter, points, Stroke::new(1.5, t.edit_line));
        }
    }

    fn paint_gesture(&self, painter: &Painter, t: &Tokens, cx: &Cx, scene: &Scene, gesture: &Gesture) {
        self.read_drag_fills(scene, &gesture.mode);
        match &gesture.mode {
            // The net and the lasso's trail are painted over everything, from the first movement, by `paint_edit`.
            Mode::Marquee { .. } | Mode::Lasso { .. } => {}
            Mode::Move { ids, .. } => self.paint_move_ghost(painter, t, cx, scene, gesture, ids),
            Mode::Guide { held, .. } | Mode::GuidePoint { held, .. } | Mode::SlantedGuide { held, .. } => {
                phases::paint_guide_ghost(painter, t, cx, scene, gesture, held);
            }
            Mode::Resize { .. } => phases::paint_resize_preview(painter, t, cx, scene, gesture),
            Mode::Rotate { .. } => phases::paint_turn_preview(painter, t, cx, scene, gesture),
            Mode::ResizeSet { .. } => phases::paint_resize_set_preview(painter, t, cx, scene, gesture),
            Mode::RotateSet { .. } => phases::paint_turn_set_preview(painter, t, cx, scene, gesture),
            Mode::Pin { .. } | Mode::PinSet { .. } => phases::paint_pin_gesture(painter, t, cx, gesture),
            Mode::BlockMove { .. } | Mode::BlockResize { .. } | Mode::BlockRotate { .. } => self.paint_block_gesture(painter, t, cx, gesture),
            Mode::Draw { .. } => self.paint_draw(painter, t, cx, gesture),
            Mode::Points(_) => self.paint_points_gesture(painter, t, cx, gesture),
            Mode::TextBox { on: None } => crate::edit::typing::text::paint_text_box_drag(painter, t, cx, gesture),
            Mode::TextBox { on: Some(_) } => {}
            Mode::Join { .. } => paint_join(painter, t, cx, (scene, self.session.document()), gesture),
            Mode::Arrow { anchor, .. } => phases::paint_arrow_gesture(painter, t, cx, *anchor, gesture),
            Mode::Leg { .. } => self.paint_leg_gesture(painter, t, cx, gesture),
            Mode::Tip { .. } => self.paint_tip_gesture(painter, t, cx, gesture),
            Mode::Control { .. } => self.paint_control_gesture(painter, t, cx, gesture),
            Mode::Thickness { .. } => self.paint_side_gesture(painter, t, cx, gesture),
            Mode::Bow { .. } => self.paint_bow_gesture(painter, t, cx, gesture),
            Mode::Reshape { id, end } => {
                let Some((begin, last)) = scene.get(*id).and_then(|i| i.ends) else { return };
                let fixed = if *end == Which::Begin { last } else { begin };
                paint_reshape(painter, t, cx, self.session.document(), (*id, *end, fixed), gesture);
                if let Some(pull) = gesture.landing.pull {
                    crate::edit::drawing::draw::aids::paint_pull(painter, t, cx, pull);
                }
            }
        }
    }
}

/// The direction a line mark runs in on the screen: from its segment, or where the segment has no length from its axis (upright at x) or its normal.
fn line_direction(axis: Axis, normal: Option<f64>, p: Pos2, q: Pos2) -> Vec2 {
    let d = q - p;
    if d.length() > 0.5 && d.x.is_finite() && d.y.is_finite() {
        return d.normalized();
    }
    match (normal, axis) {
        // The line's own direction is a quarter turn from its normal; the screen's y runs down.
        (Some(n), _) => vec2(-(n.sin() as f32), -(n.cos() as f32)),
        (None, Axis::X) => vec2(0.0, -1.0),
        (None, Axis::Y) => vec2(1.0, 0.0),
    }
}

/// Paints what a drag snapped to (`snapping.rs`), from the engine's marks, each by its segment: a guide pulled to is lit across the drawing area (a slanted one along its own
/// direction); every other line (an alignment, a margin, a grid or ruler line, a side of a turned shape's own) is a dashed line from the dragged shape to the nearest shape
/// on it, a little past each; an equal gap is a double arrow with end ticks and a label of its length, along the row (a turned row's label turned with it); a place is a
/// ring; an extension line is dotted, from where it starts on the shape; a size is the length marked on the side that has it and on the side of the shape it matches, with its label; an angle is a ray from the pin, with its label.
/// Labels are placed so that none overlaps another (`snap::label::place`).
pub(in crate::edit) fn paint_marks(painter: &Painter, t: &Tokens, cx: &Cx, marks: &[Mark]) {
    let line = Stroke::new(1.0, t.snap_mark);
    let mut tags: Vec<Tag> = Vec::new();
    for mark in marks {
        crate::work::count(|w| w.marks_painted += 1);
        match mark {
            Mark::Line { axis, normal, from, to, targets, .. } => {
                let (p, q) = (cx.screen_at(*from), cx.screen_at(*to));
                if !(p.x.is_finite() && p.y.is_finite() && q.x.is_finite() && q.y.is_finite()) {
                    continue;
                }
                let dir = line_direction(*axis, *normal, p, q);
                if targets.contains(&SnapTarget::Guide) {
                    // A guide is lit across the drawing area, whatever way it runs.
                    let far = cx.area.size().length();
                    painter.line_segment([p - dir * far, q + dir * far], Stroke::new(2.0, t.snap_mark));
                } else {
                    painter.extend(clipped_dashes(painter.clip_rect(), &[p - dir * MARK_OVERHANG, q + dir * MARK_OVERHANG], line, DASH, GAP));
                }
            }
            Mark::Gap { normal, from, to, label, .. } => {
                let (a, b) = (cx.screen_at(*from), cx.screen_at(*to));
                if !(a.x.is_finite() && a.y.is_finite() && b.x.is_finite() && b.y.is_finite()) {
                    continue;
                }
                paint_dimension(painter, line, a, b);
                tags.push(Tag { text: label.clone(), line: (a, b), along: normal.is_some() });
            }
            Mark::Place { at, .. } => {
                let c = cx.screen_at(*at);
                if c.x.is_finite() && c.y.is_finite() {
                    painter.circle_stroke(c, MARK_RADIUS, Stroke::new(1.5, t.snap_mark));
                    painter.circle_filled(c, 1.5, t.snap_mark);
                }
            }
            Mark::Extension { kind, points, hit, .. } => {
                let line_of: Vec<Pos2> = points.iter().map(|p| cx.screen_at(*p)).filter(|p| p.x.is_finite() && p.y.is_finite()).collect();
                match (kind.is_place(), line_of.first()) {
                    (true, Some(c)) if *hit => {
                        painter.circle_stroke(*c, MARK_RADIUS, Stroke::new(1.5, t.snap_mark));
                        painter.circle_filled(*c, 1.5, t.snap_mark);
                    }
                    (true, Some(c)) => {
                        painter.circle_filled(*c, 2.5, t.snap_mark);
                    }
                    _ => painter.extend(dotted(cx, &line_of, t)),
                }
            }
            Mark::Size { label, side, matched, .. } => {
                let (a, b) = (cx.screen_at(side.0), cx.screen_at(side.1));
                if a.x.is_finite() && a.y.is_finite() && b.x.is_finite() && b.y.is_finite() {
                    paint_dimension(painter, line, a, b);
                    tags.push(Tag { text: label.clone(), line: (a, b), along: false });
                }
                if let Some((_, other)) = matched {
                    let (c, d) = (cx.screen_at(other.0), cx.screen_at(other.1));
                    if c.x.is_finite() && c.y.is_finite() && d.x.is_finite() && d.y.is_finite() {
                        paint_dimension(painter, line, c, d);
                    }
                }
            }
            Mark::Angle { pivot, degrees, label, .. } => {
                let p = cx.screen_at(*pivot);
                let radians = degrees.to_radians();
                if !(p.x.is_finite() && p.y.is_finite() && radians.is_finite()) {
                    continue;
                }
                // The page's y runs up, the screen's down.
                let end = p + vec2(radians.cos() as f32, -(radians.sin() as f32)) * ANGLE_RAY;
                painter.extend(clipped_dashes(painter.clip_rect(), &[p, end], line, DASH, GAP));
                tags.push(Tag { text: label.clone(), line: (p, end), along: false });
            }
        }
    }
    paint_labels(painter, t, tags);
}

/// The dots of an extension line along `points` on the screen, those that show in the drawing area: a line that runs far past it has no more dots than one across it.
pub(in crate::edit) fn dotted(cx: &Cx, points: &[Pos2], t: &Tokens) -> Vec<Shape> {
    let shown = cx.area.expand(DOT_GAP);
    let pieces = points.windows(2).filter_map(|w| if let [a, b] = w { cut_to(shown, *a, *b) } else { None });
    pieces.flat_map(|(a, b)| Shape::dotted_line(&[a, b], t.snap_mark, DOT_GAP, DOT)).collect()
}

/// The part of the line from `a` to `b` inside `area`, if it has one, its ends held in `area`: far off, the sum that finds them is coarser than the view. A line along an axis
/// needs no sum: its own ends, held, are what shows, however far they lie.
fn cut_to(area: egui::Rect, a: Pos2, b: Pos2) -> Option<(Pos2, Pos2)> {
    let (lo, hi) = span_inside(area, a, b)?;
    let (x, y, dx, dy) = (f64::from(a.x), f64::from(a.y), f64::from(b.x) - f64::from(a.x), f64::from(b.y) - f64::from(a.y));
    let at = |t: f64| pos2((x + dx * t) as f32, (y + dy * t) as f32);
    let (p, q) = if dx == 0.0 || dy == 0.0 { (a, b) } else { (at(lo), at(hi)) };
    Some((p.max(area.min).min(area.max), q.max(area.min).min(area.max)))
}

/// How far along the line from `a` to `b` its part inside `area` starts and ends (0 to 1), if it has one.
fn span_inside(area: egui::Rect, a: Pos2, b: Pos2) -> Option<(f64, f64)> {
    let (a, b) = ((f64::from(a.x), f64::from(a.y)), (f64::from(b.x), f64::from(b.y)));
    let (mut lo, mut hi) = (0.0_f64, 1.0_f64);
    for (from, way, least, most) in [(a.0, b.0 - a.0, area.left(), area.right()), (a.1, b.1 - a.1, area.top(), area.bottom())] {
        let (least, most) = (f64::from(least), f64::from(most));
        if way == 0.0 {
            if from < least || from > most {
                return None;
            }
            continue;
        }
        let (s, e) = ((least - from) / way, (most - from) / way);
        (lo, hi) = (lo.max(s.min(e)), hi.min(s.max(e)));
    }
    (lo <= hi).then_some((lo, hi))
}

/// The dashes of the line through `points` that show in `area`, `dash` points long with `gap` points between them. They keep step along the whole line and over its corners, as
/// `Shape::dashed_line` draws them, but are made only for the part of each segment that `area` and the stroke's width reach, so that a line far longer than the window costs no more
/// than one across it. The dashes of a segment are counted by the periods its part in view holds, and each is placed from where that part begins, so a segment from immensely far
/// off ends and keeps its dashes apart. A line with a point that is not a number has none.
pub(crate) fn clipped_dashes(area: egui::Rect, points: &[Pos2], stroke: impl Into<Stroke>, dash: f32, gap: f32) -> Vec<Shape> {
    let stroke = stroke.into();
    let (dash, period) = (f64::from(dash), f64::from(dash) + f64::from(gap));
    let mut shapes = Vec::new();
    if !(period > 0.0 && period.is_finite()) || !points.iter().all(|p| p.x.is_finite() && p.y.is_finite()) {
        return shapes;
    }
    let shown = area.expand(stroke.width.max(1.0));
    // No part of a segment that shows is longer than the diagonal of `shown`, so this many periods cross it, with one that begins before it.
    let most = f64::from(shown.width()).hypot(f64::from(shown.height())) / period + 2.0;
    // How far into its period the line is where the segment begins: in `f64`, which keeps it over lines of any length.
    let mut phase = 0.0_f64;
    for (a, b) in points.iter().copied().zip(points.iter().copied().skip(1)) {
        let (dx, dy) = (f64::from(b.x) - f64::from(a.x), f64::from(b.y) - f64::from(a.y));
        let length = dx.hypot(dy);
        if let Some((p, q)) = cut_to(shown, a, b).filter(|_| length > 0.0) {
            // Everything is counted from `p`, where the part in view begins: measured from `a`, a place far off is coarser than a dash, and a walk from there would not move.
            let away = |end: Pos2| (f64::from(end.x) - f64::from(p.x)).hypot(f64::from(end.y) - f64::from(p.y));
            let (behind, ahead) = (away(a), away(b));
            let at = |s: f64| {
                if s <= -behind {
                    a
                } else if s >= ahead {
                    b
                } else {
                    pos2((f64::from(p.x) + dx * (s / length)) as f32, (f64::from(p.y) + dy * (s / length)) as f32)
                }
            };
            // How far before `p` its period begins, and the periods from there to the end of the part in view: counted, not added up, and no more than `most`.
            let into = (behind + phase).rem_euclid(period);
            let periods = ((into + away(q)) / period).ceil().min(most) as u32;
            for start in (0..periods).map(|k| f64::from(k) * period - into) {
                if start + dash > 0.0 && start < ahead {
                    shapes.push(Shape::line_segment([at(start), at(start + dash)], stroke));
                }
            }
        }
        phase = (phase + length) % period;
    }
    shapes
}

/// A length marked on the screen from `a` to `b`: a line with an arrowhead and a tick across it at each end.
fn paint_dimension(painter: &Painter, stroke: Stroke, a: Pos2, b: Pos2) {
    painter.line_segment([a, b], stroke);
    let d = b - a;
    let length = d.length();
    if !(length.is_finite() && length > 0.5) {
        return;
    }
    let (u, n) = (d / length, vec2(-d.y, d.x) / length);
    for (end, way) in [(a, 1.0_f32), (b, -1.0_f32)] {
        painter.line_segment([end - n * TICK, end + n * TICK], stroke);
        // Heads only where the arrow is longer than they are.
        if length > 3.0 * ARROW {
            let back = end + u * (way * ARROW);
            painter.line_segment([end, back + n * (ARROW * 0.5)], stroke);
            painter.line_segment([end, back - n * (ARROW * 0.5)], stroke);
        }
    }
}

/// Draws the labels of the marks on plates, each where `snap::label::place` puts it: centred on its line when it fits, else beside it, none on another.
fn paint_labels(painter: &Painter, t: &Tokens, tags: Vec<Tag>) {
    if tags.is_empty() {
        return;
    }
    let font = theme::font(LABEL_TEXT);
    let mut shown: Vec<(Arc<egui::Galley>, f32)> = Vec::new();
    let mut lines = Vec::new();
    for tag in &tags {
        let galley = painter.layout_no_wrap(regional(tag.text.as_str()), font.clone(), t.text);
        let size = galley.size() + vec2(2.0 * LABEL_PAD, 2.0 * LABEL_PAD);
        // The text of a gap along a turned row runs along it, kept right way up: an angle from just over a quarter turn down to a quarter turn up.
        let d = tag.line.1 - tag.line.0;
        let mut angle = if tag.along && d.length() > 0.5 { d.y.atan2(d.x) } else { 0.0 };
        if angle > std::f32::consts::FRAC_PI_2 {
            angle -= std::f32::consts::PI;
        } else if angle < -std::f32::consts::FRAC_PI_2 {
            angle += std::f32::consts::PI;
        }
        let (s, c) = (angle.sin().abs(), angle.cos().abs());
        let boxed = (f64::from(size.x * c + size.y * s), f64::from(size.x * s + size.y * c));
        lines.push(((f64::from(tag.line.0.x), f64::from(tag.line.0.y)), (f64::from(tag.line.1.x), f64::from(tag.line.1.y)), boxed));
        shown.push((galley, angle));
    }
    let placed = diacraft_engine::snap::label::place(&lines, &[]);
    for ((galley, angle), at) in shown.into_iter().zip(placed) {
        crate::work::count(|w| w.labels_painted += 1);
        let centre = pos2(((at[0] + at[2]) / 2.0) as f32, ((at[1] + at[3]) / 2.0) as f32);
        if !(centre.x.is_finite() && centre.y.is_finite()) {
            continue;
        }
        let (half_w, half_h) = (galley.size().x / 2.0 + LABEL_PAD, galley.size().y / 2.0 + LABEL_PAD);
        let (s, c) = angle.sin_cos();
        let turn = |x: f32, y: f32| centre + vec2(x * c - y * s, x * s + y * c);
        // The plate the text stands on, turned with it.
        painter.add(Shape::convex_polygon(
            vec![turn(-half_w, -half_h), turn(half_w, -half_h), turn(half_w, half_h), turn(-half_w, half_h)],
            t.canvas_fill,
            Stroke::new(1.0, t.snap_mark),
        ));
        // The text's top left corner, where a turn about it puts the text's middle on the plate's.
        let corner = turn(-galley.size().x / 2.0, -galley.size().y / 2.0);
        painter.add(Shape::Text(egui::epaint::TextShape::new(corner, galley, t.text).with_angle(angle)));
    }
}

/// The paths that stand for an item in a preview: what the page shows of its geometry (`Item::outlined_paths`: a section the shape hides is not there, nor a white box with
/// no line), or its box when it paints none. A shape whose geometry is all hidden (a marker of a group's member) has no part in the preview.
pub(in crate::edit) fn preview_paths(item: &Item) -> Vec<Vec<P>> {
    let painted: Vec<Vec<P>> = item.outlined_paths().into_iter().cloned().collect();
    if !painted.is_empty() {
        painted
    } else if item.hidden {
        Vec::new()
    } else {
        vec![item.corners.to_vec()]
    }
}

/// The paths of the preview kept until the picture of the new revision comes, for the shapes `ids`.
pub(in crate::edit) fn kept_paths(scene: &Scene, doc: Option<&diacraft_engine::doc::Document>, ids: &[u32]) -> Vec<Vec<P>> {
    if let Some(doc) = doc {
        scene.read_fills(doc, ids);
    }
    preview_items(scene, ids).into_iter().flat_map(preview_paths).collect()
}

/// The items that stand for `ids` in a preview: a shape or a connector itself, and for a group the shapes in it (a group draws nothing of its own), to any depth the scene
/// read, at most [`MAX_PREVIEWED`] of them. A group none of whose members were read (it is set to group only) is drawn by its box.
pub(in crate::edit) fn preview_items<'a>(scene: &'a Scene, ids: &[u32]) -> Vec<&'a Item> {
    let mut out: Vec<&Item> = Vec::new();
    let mut waiting: Vec<&Item> = ids.iter().rev().filter_map(|id| scene.get(*id)).collect();
    let mut looked = 0_usize;
    while let Some(item) = waiting.pop() {
        looked += 1;
        if out.len() >= MAX_PREVIEWED || looked > 4 * MAX_PREVIEWED {
            break;
        }
        if item.kind == Kind::Group {
            let before = waiting.len();
            waiting.extend(scene.children_of(item.id).collect::<Vec<_>>().into_iter().rev());
            if waiting.len() == before {
                out.push(item);
            }
        } else {
            out.push(item);
        }
    }
    out
}

/// The items a stretch of the set `ids` draws, each with what the stretch does to it: the shapes of the set and the members of their groups, all sharing one allowance of
/// [`MAX_PREVIEWED`] in all. A shape is drawn by its own `go`; the members of a sized group go as its release leaves them ([`stretched_in_set`]).
fn stretched_items<'a>(scene: &'a Scene, ids: &[u32], stretch: &Stretch) -> Vec<(&'a Item, Go)> {
    stretched_with(scene, ids, stretch, |top| stretch.go(top))
}

/// [`stretched_items`] with `going` saying what the stretch does to each shape of the set.
fn stretched_with<'a>(scene: &'a Scene, ids: &[u32], stretch: &Stretch, going: impl Fn(&Item) -> Go) -> Vec<(&'a Item, Go)> {
    let mut out: Vec<(&Item, Go)> = Vec::new();
    for top in ids.iter().filter_map(|id| scene.get(*id)) {
        if out.len() >= MAX_PREVIEWED {
            break;
        }
        let go = going(top);
        let room = MAX_PREVIEWED - out.len();
        out.extend(stretched_in_set(scene, top, go, stretch).into_iter().take(room));
    }
    out
}

fn screen_path(cx: &Cx, path: &[P]) -> Vec<Pos2> {
    path.iter().map(|p| cx.screen_at(*p)).collect()
}

/// A path as a shape: filled lightly and outlined when it encloses something, a line otherwise.
fn paint_path(painter: &Painter, points: Vec<Pos2>, stroke: Stroke) {
    if points.len() >= 3 {
        painter.add(closed_outline(points, stroke));
    } else if points.len() == 2 {
        painter.add(Shape::line(points, stroke));
    }
}

/// Fills a closed path with the preview colour, by the same triangle rule the page fills a shape by.
fn fill_path(painter: &Painter, t: &Tokens, points: &[Pos2]) {
    if points.len() >= 3 {
        painter.add(filled_polygon(points, t.edit_fill));
    }
}

fn dashed(painter: &Painter, points: &[Pos2], stroke: Stroke, closed: bool) {
    let mut line = points.to_vec();
    if closed && let Some(first) = points.first() {
        line.push(*first);
    }
    painter.extend(clipped_dashes(painter.clip_rect(), &line, stroke, DASH, GAP));
}

/// The mark of a connection point that a release would glue an end to.
pub(in crate::edit) fn paint_lit_point(painter: &Painter, t: &Tokens, at: Pos2) {
    painter.circle_filled(at, POINT_HIGHLIGHT + 4.0, t.glue_halo);
    painter.circle(at, POINT_HIGHLIGHT, t.glue_on, Stroke::new(1.5, t.handle_fill));
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/overlay/paint/tests.rs"]
mod tests;
