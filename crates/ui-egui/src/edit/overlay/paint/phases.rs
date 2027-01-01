//! The previews of the gestures that draw shapes: a move's ghost, a held shape's, a resize, a turn, a resize or turn of several shapes and the pin dragged.

use std::collections::HashSet;

use diacraft_engine::doc::MAX_SHAPE_DEPTH;
use diacraft_engine::snap::Axis;
use egui::{Painter, Stroke};

use super::super::select_look;
use super::{
    DASH, GAP, clipped_dashes, dashed, fill_path, paint_marks, paint_path, paint_rubber_line, preview_items, preview_paths, screen_path,
    stretched_items, stretched_with,
};
use crate::app::DiacraftApp;
use crate::edit::Cx;
use crate::edit::drags::gesture::{Gesture, Mode};
use crate::edit::drags::group_stretch::resized_paths;
use crate::edit::drags::set_stretch::Stretch;
use crate::edit::drags::slanted_guides::across;
use crate::edit::geom::{self, Basis, Handle, P};
use crate::edit::overlay::select_look::TurnedFrame;
use crate::edit::scene::{Item, Scene};
use crate::window::theme::Tokens;

impl DiacraftApp {
    /// Reads, when a drag of `mode` first draws its outlines, whether the fill of each shape they are of shows on white paper (`Scene::read_fills`).
    pub(super) fn read_drag_fills(&self, scene: &Scene, mode: &Mode) {
        let ids: &[u32] = match mode {
            Mode::Move { ids, .. } | Mode::ResizeSet { ids, .. } | Mode::RotateSet { ids, .. } => ids,
            Mode::Guide { held, .. } | Mode::GuidePoint { held, .. } | Mode::SlantedGuide { held, .. } => held,
            Mode::Resize { id, .. } | Mode::Rotate { id, .. } => std::slice::from_ref(id),
            _ => return,
        };
        if let Some(doc) = self.session.document() {
            scene.read_fills(doc, ids);
        }
    }

    pub(super) fn paint_move_ghost(&self, painter: &Painter, t: &Tokens, cx: &Cx, scene: &Scene, gesture: &Gesture, ids: &[u32]) {
        let delta = gesture.move_delta();
        // A pale copy of the shapes goes with the pointer, and gray lines for the connectors that they pull (`drags/look.rs`).
        self.paint_gray_lines(painter, t, cx, delta);
        self.paint_copy(painter, t, cx, delta);
        // Until the copy is there the outlines go, and those of what the release takes along.
        let outlined = |id: &&u32| !self.ui.edit.look.pictures(**id);
        let whole = |i: &&Item| i.moves_by_itself() && gesture.line_ends(i.id).is_none();
        for item in ids.iter().chain(gesture.along()).filter(outlined).filter_map(|id| scene.get(*id)).filter(whole) {
            // The ghost of a shape goes only where its move locks let it: where the release puts it.
            let (dx, dy) = gesture.gone(item.id, delta);
            for path in preview_paths(item) {
                let moved: Vec<P> = path.iter().map(|p| (p.0 + dx, p.1 + dy)).collect();
                let points = screen_path(cx, &moved);
                fill_path(painter, t, &points);
                paint_path(painter, points, Stroke::new(1.5, t.edit_line));
            }
        }
        paint_marks(painter, t, cx, &gesture.landing.marks);
        // The side of the activity an event would attach to (`paint/attach.rs`).
        super::attach::paint_attach(painter, t, cx, gesture.landing.attach.as_ref());
        // Where Members and Separators would join a classifier list (`list_place.rs`).
        crate::edit::drawing::list_place::paint_places(painter, t, cx, &gesture.landing.places);
        // The group that will take the shapes if the button comes up now.
        self.paint_group_mark(painter, t, cx, gesture.landing.group);
    }
}

pub(super) fn paint_guide_ghost(painter: &Painter, t: &Tokens, cx: &Cx, scene: &Scene, gesture: &Gesture, held: &[u32]) {
    // The guide is drawn where it goes by `paint_guides`; the shapes glued to it go with it.
    let by = match &gesture.mode {
        Mode::Guide { axis, at, .. } => gesture.landing.guide_at.map(|to| if *axis == Axis::X { (to - at, 0.0) } else { (0.0, to - at) }),
        Mode::GuidePoint { at, .. } => gesture.landing.guide_point.map(|to| (to.0 - at.0, to.1 - at.1)),
        Mode::SlantedGuide { pin, angle, .. } => gesture.landing.guide_point.map(|to| across(*angle, (to.0 - pin.0, to.1 - pin.1))),
        _ => None,
    };
    paint_marks(painter, t, cx, &gesture.landing.marks);
    let Some((dx, dy)) = by else { return };
    for item in held.iter().filter_map(|id| scene.get(*id)) {
        for path in preview_paths(item) {
            let moved: Vec<P> = path.iter().map(|p| (p.0 + dx, p.1 + dy)).collect();
            let points = screen_path(cx, &moved);
            fill_path(painter, t, &points);
            paint_path(painter, points, Stroke::new(1.5, t.edit_line));
        }
    }
}

pub(super) fn paint_resize_preview(painter: &Painter, t: &Tokens, cx: &Cx, scene: &Scene, gesture: &Gesture) {
    let Mode::Resize { id, handle, basis } = &gesture.mode else { return };
    // The drag works in the shape's own frame, so a turned shape's preview is turned too.
    let (lo, hi) = gesture.new_frame(*handle, *basis);
    for path in resized_paths(scene, *id, *basis, (lo, hi)) {
        let points = screen_path(cx, &path);
        fill_path(painter, t, &points);
        paint_path(painter, points, Stroke::new(1.5, t.edit_line));
    }
    dashed(painter, &screen_path(cx, &basis.corners_of(lo, hi)), Stroke::new(1.0, t.edit_line), true);
    paint_marks(painter, t, cx, &gesture.landing.marks);
}

pub(super) fn paint_turn_preview(painter: &Painter, t: &Tokens, cx: &Cx, scene: &Scene, gesture: &Gesture) {
    let Mode::Rotate { id, pin, grab, start, groups } = &gesture.mode else { return };
    let to = gesture.turn_to(cx, *pin, *grab, *start);
    // The angles are the shape's own; the outline goes round on the page, the other way in a group that mirrors. A guarded angle stays, and nothing else is said.
    let guarded = scene.get(*id).is_some_and(|item| item.guards.angle);
    let by = if guarded { 0.0 } else { groups.own_turn(to - *start) };
    for item in preview_items(scene, &[*id]) {
        for path in preview_paths(item) {
            let turned: Vec<P> = path.iter().map(|p| geom::turned_about(*p, *pin, by)).collect();
            let points = screen_path(cx, &turned);
            fill_path(painter, t, &points);
            paint_path(painter, points, Stroke::new(1.5, t.edit_line));
        }
    }
    // The pin the shape turns about, and the line from it to the pointer.
    let (at, pointer) = (cx.screen_at(*pin), cx.screen_at(gesture.now));
    painter.extend(clipped_dashes(painter.clip_rect(), &[at, pointer], Stroke::new(1.0, t.edit_line), DASH, GAP));
    crate::edit::handles::pin::paint_mark(painter, t.edit_line, Some(t.handle_fill), at);
    // The angle another shape has, or the step, that the turn comes to.
    if !guarded {
        paint_marks(painter, t, cx, &gesture.landing.marks);
    }
}

pub(super) fn paint_resize_set_preview(painter: &Painter, t: &Tokens, cx: &Cx, scene: &Scene, gesture: &Gesture) {
    let Mode::ResizeSet { ids, handle, basis, margin, frame } = &gesture.mode else { return };
    if let Some(frame) = frame {
        paint_turned_set_preview(painter, t, cx, scene, gesture, (ids, *handle, *basis, *margin, *frame));
        return;
    }
    // Each shape goes as `shape.resize` with `ids` leaves it (`set_stretch.rs`): its middle where the stretch that takes the joint box to the box the
    // handle makes puts it, its own width and height scaled by the lengths that stretch gives its axes (a kept axis by 1, a shape locked in proportion by one factor),
    // its angle kept; a shape its locks leave alone stays.
    let (nlo, nhi) = gesture.new_joint(*handle, *basis, *margin);
    let stretch = Stretch { lo: basis.origin, nlo, s: ((nhi.0 - nlo.0) / basis.w.max(1e-9), (nhi.1 - nlo.1) / basis.h.max(1e-9)) };
    let mut joint: Vec<P> = Vec::new();
    for top in ids.iter().filter_map(|id| scene.get(*id)) {
        let go = stretch.go(top);
        joint.extend(select_look::joint_points(top).into_iter().map(|p| go.point(&stretch, p)));
    }
    for (item, go) in stretched_items(scene, ids, &stretch) {
        for path in preview_paths(item) {
            let moved: Vec<P> = path.iter().map(|p| go.point(&stretch, *p)).collect();
            let points = screen_path(cx, &moved);
            fill_path(painter, t, &points);
            paint_path(painter, points, Stroke::new(1.5, t.edit_line));
        }
    }
    // The box the shapes make once they have gone: the box the handle makes when every shape is stretched, else the box that holds them.
    let (blo, bhi) = geom::bounds_of(&joint).unwrap_or((nlo, nhi));
    let box_corners = [blo, (bhi.0, blo.1), bhi, (blo.0, bhi.1)];
    dashed(painter, &screen_path(cx, &box_corners), Stroke::new(1.0, t.edit_line), true);
    paint_marks(painter, t, cx, &gesture.landing.marks);
}

/// [`paint_resize_set_preview`] where the box is turned: the stretch is made in the box's axes, and the box drawn dashed is turned with it.
fn paint_turned_set_preview(
    painter: &Painter,
    t: &Tokens,
    cx: &Cx,
    scene: &Scene,
    gesture: &Gesture,
    (ids, handle, basis, margin, frame): (&[u32], Handle, Basis, f64, TurnedFrame),
) {
    let (lo, hi) = gesture.new_turned(handle, basis, margin, frame);
    let degrees = frame.degrees;
    let (back, forth) = (|p: P| geom::turned_about(p, (0.0, 0.0), -degrees), |p: P| geom::turned_about(p, (0.0, 0.0), degrees));
    let s = ((hi.0 - lo.0) / basis.w.max(1e-9), (hi.1 - lo.1) / basis.h.max(1e-9));
    let stretch = Stretch { lo: back(basis.origin), nlo: back(basis.to_page(lo)), s };
    let mut joint: Vec<P> = Vec::new();
    for top in ids.iter().filter_map(|id| scene.get(*id)) {
        let go = stretch.go_turned(top, degrees);
        joint.extend(select_look::joint_points(top).into_iter().map(|p| back(go.point(&stretch, p))));
    }
    for (item, go) in stretched_with(scene, ids, &stretch, |top| stretch.go_turned(top, degrees)) {
        for path in preview_paths(item) {
            let moved: Vec<P> = path.iter().map(|p| go.point(&stretch, *p)).collect();
            let points = screen_path(cx, &moved);
            fill_path(painter, t, &points);
            paint_path(painter, points, Stroke::new(1.5, t.edit_line));
        }
    }
    let (blo, bhi) = geom::bounds_of(&joint).unwrap_or((stretch.nlo, stretch.nlo));
    let box_corners = [blo, (bhi.0, blo.1), bhi, (blo.0, bhi.1)].map(forth);
    dashed(painter, &screen_path(cx, &box_corners), Stroke::new(1.0, t.edit_line), true);
    paint_marks(painter, t, cx, &gesture.landing.marks);
}

pub(super) fn paint_turn_set_preview(painter: &Painter, t: &Tokens, cx: &Cx, scene: &Scene, gesture: &Gesture) {
    let Mode::RotateSet { ids, pin, .. } = &gesture.mode else { return };
    // The shapes turn as one about the middle of their joint box, by the step the preview shows.
    let by = gesture.landing.turn.filter(|_| gesture.landing.worked_out()).map_or(0.0, |turning| turning.to);
    // A shape whose angle a guard keeps goes round without turning: its pin goes where the turn puts it.
    let kept: HashSet<u32> = ids.iter().copied().filter(|id| scene.get(*id).is_some_and(|item| item.guards.angle)).collect();
    for item in preview_items(scene, ids) {
        let shift = holder_among(scene, &kept, item).map(|top| {
            let to = geom::turned_about(top.pin, *pin, by);
            (to.0 - top.pin.0, to.1 - top.pin.1)
        });
        for path in preview_paths(item) {
            let turned: Vec<P> = match shift {
                Some((dx, dy)) => path.iter().map(|p| (p.0 + dx, p.1 + dy)).collect(),
                None => path.iter().map(|p| geom::turned_about(*p, *pin, by)).collect(),
            };
            let points = screen_path(cx, &turned);
            fill_path(painter, t, &points);
            paint_path(painter, points, Stroke::new(1.5, t.edit_line));
        }
    }
    let (at, pointer) = (cx.screen_at(*pin), cx.screen_at(gesture.now));
    painter.extend(clipped_dashes(painter.clip_rect(), &[at, pointer], Stroke::new(1.0, t.edit_line), DASH, GAP));
    crate::edit::handles::pin::paint_mark(painter, t.edit_line, Some(t.handle_fill), at);
}

pub(super) fn paint_pin_gesture(painter: &Painter, t: &Tokens, cx: &Cx, gesture: &Gesture) {
    // The pin dragged: where it would land, filled as a handle pointed at is, and what the snap pulled it to. The shape stands still.
    if let Some(landed) = &gesture.landing.pin {
        crate::edit::handles::pin::paint_mark(painter, t.select_box, Some(t.handle_fill), cx.screen_at(landed.at));
    }
    paint_marks(painter, t, cx, &gesture.landing.marks);
}

pub(super) fn paint_arrow_gesture(painter: &Painter, t: &Tokens, cx: &Cx, anchor: P, gesture: &Gesture) {
    // A drag from an arrow: the line from the middle of its side to where the pointer is, green over a shape it would join.
    paint_rubber_line(painter, t, cx, (anchor, None), gesture);
}

/// The shape of `ids` that `item` is, or is in.
fn holder_among<'a>(scene: &'a Scene, ids: &HashSet<u32>, item: &Item) -> Option<&'a Item> {
    let mut at = Some(item.id);
    for _ in 0..=MAX_SHAPE_DEPTH {
        if ids.is_empty() {
            break;
        }
        let here = scene.get(at?)?;
        if ids.contains(&here.id) {
            return Some(here);
        }
        at = here.parent;
    }
    None
}
