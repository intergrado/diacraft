//! Pan & Zoom: the blue box has sides as well as corners. A side dragged makes the box larger or smaller about the
//! middle of the opposite side, a drag inside moves the view, and where no box shows a drag draws one. The pointer is given to egui as a person's
//! would be, at two window scales, and what is checked is the box in the picture and the zoom.

use egui::{CursorIcon, Pos2, Rect, Vec2, pos2, vec2};
use serde_json::json;

use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;

use crate::support::{Rest, Window, button, click, drag, fast_window_at, move_to, run_command};

const SCALES: [f32; 2] = [1.0, 2.0];

const SIDES: [Side; 4] = [Side::Left, Side::Right, Side::Top, Side::Bottom];

/// The four sides of the box, each with the point in the middle of it, the way out of the box, and the side opposite it.
#[derive(Clone, Copy, Debug)]
enum Side {
    Left,
    Right,
    Top,
    Bottom,
}

impl Side {
    fn middle(self, r: Rect) -> Pos2 {
        match self {
            Side::Left => r.left_center(),
            Side::Right => r.right_center(),
            Side::Top => r.center_top(),
            Side::Bottom => r.center_bottom(),
        }
    }

    fn out(self) -> Vec2 {
        match self {
            Side::Left => vec2(-1.0, 0.0),
            Side::Right => vec2(1.0, 0.0),
            Side::Top => vec2(0.0, -1.0),
            Side::Bottom => vec2(0.0, 1.0),
        }
    }

    /// The middle of the side that does not move when this one is dragged.
    fn fixed(self, r: Rect) -> Pos2 {
        match self {
            Side::Left => r.right_center(),
            Side::Right => r.left_center(),
            Side::Top => r.center_bottom(),
            Side::Bottom => r.center_top(),
        }
    }

    /// How far this side stands from the middle of the side opposite it: the box's width, or its height.
    fn across(self, r: Rect) -> f32 {
        match self {
            Side::Left | Side::Right => r.width(),
            Side::Top | Side::Bottom => r.height(),
        }
    }
}

fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

fn box_of(w: &Window) -> Rect {
    rect_of(w, "pane.pan_zoom.view")
}

fn thumb_of(w: &Window) -> Rect {
    rect_of(w, "pane.pan_zoom.thumb")
}

/// A window on a new drawing at `percent` zoom with Pan & Zoom open, on a display of `ppp` pixels to a point.
fn zoomed(ppp: f32, percent: f64) -> Window {
    let session = diacraft_testkit::fixtures::landscape_session();
    let mut w = fast_window_at(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), [1280.0, 900.0], ppp);
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": percent}));
    run_command(&mut w, "window.pane", json!({"pane": "pan_zoom", "shown": true}));
    w
}

fn near_point(a: Pos2, b: Pos2, within: f32) -> bool {
    (a - b).length() <= within
}

fn cursor_at(w: &mut Window, p: Pos2) -> CursorIcon {
    for _ in 0..3 {
        move_to(w, p);
    }
    w.output().platform_output.cursor_icon
}

#[test]
fn each_side_of_the_box_makes_it_larger_about_the_middle_of_the_opposite_side() {
    for ppp in SCALES {
        for side in SIDES {
            let mut w = zoomed(ppp, 200.0);
            let (before, zoom) = (box_of(&w), w.state().zoom());
            assert!(thumb_of(&w).contains_rect(before), "{side:?} at {ppp}: the whole box shows");
            drag(&mut w, side.middle(before), side.out() * 16.0);
            w.rest();
            let after = box_of(&w);
            assert!(w.state().zoom() < zoom - 0.01, "{side:?} at {ppp}: out: {} from {zoom}", w.state().zoom());
            assert!(
                near_point(side.fixed(after), side.fixed(before), 1.5),
                "{side:?} at {ppp}: {:?} moved from {:?}",
                side.fixed(after),
                side.fixed(before)
            );
            assert!((side.across(after) - side.across(before) - 16.0).abs() < 2.0, "{side:?} at {ppp}: {before:?} to {after:?}");
            assert!((after.aspect_ratio() - before.aspect_ratio()).abs() < 0.02, "{side:?} at {ppp}: the box keeps the shape of the drawing area");
            assert_eq!(w.state().ui_panics(), 0);
        }
    }
}

#[test]
fn each_side_of_the_box_dragged_inward_makes_it_smaller_and_zooms_in() {
    for ppp in SCALES {
        for side in SIDES {
            let mut w = zoomed(ppp, 200.0);
            let (before, zoom) = (box_of(&w), w.state().zoom());
            drag(&mut w, side.middle(before), side.out() * -16.0);
            w.rest();
            let after = box_of(&w);
            assert!(w.state().zoom() > zoom + 0.01, "{side:?} at {ppp}: in: {} from {zoom}", w.state().zoom());
            assert!(
                near_point(side.fixed(after), side.fixed(before), 1.5),
                "{side:?} at {ppp}: {:?} moved from {:?}",
                side.fixed(after),
                side.fixed(before)
            );
            assert!((side.across(before) - side.across(after) - 16.0).abs() < 2.0, "{side:?} at {ppp}: {before:?} to {after:?}");
        }
    }
}

#[test]
fn a_side_taken_a_few_points_off_is_not_jumped_to_the_pointer() {
    let mut w = zoomed(1.0, 200.0);
    let before = box_of(&w);
    drag(&mut w, before.right_center() + vec2(5.0, 6.0), vec2(14.0, 0.0));
    w.rest();
    let after = box_of(&w);
    assert!((after.right() - before.right() - 14.0).abs() < 2.0, "{before:?} to {after:?}");
    assert!((after.left() - before.left()).abs() < 1.5, "{before:?} to {after:?}");
}

#[test]
fn the_pointer_shows_the_two_way_arrow_at_a_side_and_at_a_corner() {
    for ppp in SCALES {
        let mut w = zoomed(ppp, 200.0);
        let b = box_of(&w);
        for side in SIDES {
            let wanted = match side {
                Side::Left | Side::Right => CursorIcon::ResizeHorizontal,
                Side::Top | Side::Bottom => CursorIcon::ResizeVertical,
            };
            assert_eq!(cursor_at(&mut w, side.middle(b) + side.out() * 4.0), wanted, "{side:?} outside, at {ppp}");
            assert_eq!(cursor_at(&mut w, side.middle(b) - side.out() * 4.0), wanted, "{side:?} inside, at {ppp}");
        }
        assert_eq!(cursor_at(&mut w, b.right_bottom()), CursorIcon::ResizeNwSe, "a corner at {ppp}");
        assert_eq!(cursor_at(&mut w, b.center()), CursorIcon::Grab, "inside at {ppp}");
        assert_eq!(cursor_at(&mut w, b.right_top() + vec2(20.0, -20.0)), CursorIcon::Crosshair, "beside the box at {ppp}");
    }
}

/// At the top of the range the box is a few points: its middle still moves it, and a side of it (taken from outside) still sizes it.
#[test]
fn a_box_of_a_few_points_still_moves_by_its_middle_and_sizes_by_its_sides() {
    for ppp in SCALES {
        let mut w = zoomed(ppp, 5000.0);
        let (before, zoom) = (box_of(&w), w.state().zoom());
        assert!(before.width() < 40.0, "a small box at {ppp}: {before:?}");
        drag(&mut w, before.center(), vec2(14.0, 10.0));
        w.rest();
        let moved = box_of(&w);
        assert!((w.state().zoom() - zoom).abs() < 1e-6, "{ppp}: the middle moves the view: {} from {zoom}", w.state().zoom());
        assert!(near_point(moved.center(), before.center() + vec2(14.0, 10.0), 2.0), "{ppp}: {before:?} to {moved:?}");

        drag(&mut w, moved.right_center() + vec2(5.0, 0.0), vec2(20.0, 0.0));
        w.rest();
        let after = box_of(&w);
        assert!(w.state().zoom() < zoom, "{ppp}: the side sizes the box: {} from {zoom}", w.state().zoom());
        assert!(near_point(after.left_center(), moved.left_center(), 1.5), "{ppp}: the left side stays: {moved:?} {after:?}");
    }
}

/// A drag that starts beside a box that shows, out of reach of its sides and corners, draws a new box from the press. The old box does not move with it,
/// and the view shows what the new one covers when the button comes up.
#[test]
fn a_drag_beside_a_box_that_shows_draws_a_new_one() {
    for ppp in SCALES {
        let mut w = zoomed(ppp, 200.0);
        let (before, zoom, thumb) = (box_of(&w), w.state().zoom(), thumb_of(&w));
        let from = pos2(before.right() + 20.0, before.top() - 20.0);
        assert!(thumb.contains(from) && !before.expand(8.0).contains(from), "{ppp}: {from:?} is in the picture, beside {before:?}");
        let width = 30.0_f32.max(10.0 * before.aspect_ratio());
        let wanted = Rect::from_min_size(from, vec2(width, width / before.aspect_ratio()));
        let near = |r: Rect| near_point(r.left_top(), wanted.left_top(), 2.0) && near_point(r.right_bottom(), wanted.right_bottom(), 2.0);
        for _ in 0..3 {
            move_to(&mut w, from);
        }
        button(&mut w, from, true);
        for step in 1..=5_u8 {
            move_to(&mut w, from + vec2(30.0, 10.0) * (f32::from(step) / 5.0));
        }
        let drawn = rect_of(&w, "pane.pan_zoom.drawn");
        assert!(near(drawn), "{ppp}: while it is drawn: {drawn:?} is not {wanted:?}");
        assert!((w.state().zoom() - zoom).abs() < 1e-9 && near_point(box_of(&w).center(), before.center(), 0.5), "{ppp}: the view waits");
        button(&mut w, from + vec2(30.0, 10.0), false);
        w.rest();
        assert!(near(box_of(&w)), "{ppp}: {:?} is not {wanted:?}", box_of(&w));
        assert!(w.state().zoom() > zoom + 0.01, "{ppp}: a smaller box zooms in: {} from {zoom}", w.state().zoom());
    }
}

/// The right side dragged inward by half the box's width doubles the zoom, and the middle of the left side stays. A click beside the box, with no drag,
/// centres the view there and leaves the zoom.
#[test]
fn half_the_width_off_by_the_right_side_doubles_the_zoom_and_a_click_beside_only_centres() {
    let mut w = zoomed(1.0, 200.0);
    let (before, zoom) = (box_of(&w), w.state().zoom());
    drag(&mut w, before.right_center(), vec2(-before.width() / 2.0, 0.0));
    w.rest();
    let after = box_of(&w);
    assert!((w.state().zoom() / zoom - 2.0).abs() < 0.05, "{} from {zoom}", w.state().zoom());
    assert!(near_point(after.left_center(), before.left_center(), 1.5), "{before:?} to {after:?}");
    let zoom = w.state().zoom();
    let place = pos2(after.right() + 30.0, after.center().y);
    click(&mut w, place);
    w.rest();
    assert!((w.state().zoom() - zoom).abs() < 1e-9, "the zoom stays");
    assert!(near_point(box_of(&w).center(), place, 2.0), "{:?} is not {place:?}", box_of(&w).center());
}

/// Where the view has gone past the picture no box shows: a drag draws one, from where it was pressed, with the shape of the drawing area.
#[test]
fn where_the_box_has_gone_from_the_picture_a_drag_draws_one() {
    for ppp in SCALES {
        for by in [vec2(70.0, 20.0), vec2(-70.0, -20.0)] {
            let mut w = zoomed(ppp, 200.0);
            let aspect = box_of(&w).aspect_ratio();
            run_command(&mut w, "view.pan", json!({"dx": -60000.0, "dy": 0.0}));
            let thumb = thumb_of(&w);
            assert!(!box_of(&w).intersects(thumb), "{ppp}: no box shows");
            let from = if by.x > 0.0 { thumb.center() - vec2(40.0, 10.0) } else { thumb.center() + vec2(40.0, 10.0) };
            drag(&mut w, from, by);
            w.rest();
            let drawn = box_of(&w);
            let width = by.x.abs().max(by.y.abs() * aspect);
            let wanted = Rect::from_two_pos(from, from + vec2(width.copysign(by.x), (width / aspect).copysign(by.y)));
            assert!(
                near_point(drawn.left_top(), wanted.left_top(), 2.0) && near_point(drawn.right_bottom(), wanted.right_bottom(), 2.0),
                "{ppp} {by:?}: {drawn:?} is not {wanted:?}"
            );
        }
    }
}

/// Zoomed out so far that the box is wider and higher than the picture, no side of it shows: a drag draws a new box.
#[test]
fn where_the_box_is_larger_than_the_picture_a_drag_draws_one() {
    let mut w = zoomed(1.0, 1.0);
    let thumb = thumb_of(&w);
    assert!(box_of(&w).contains_rect(thumb), "no side of the box shows: {:?} {thumb:?}", box_of(&w));
    let zoom = w.state().zoom();
    let from = thumb.center() - vec2(30.0, 20.0);
    drag(&mut w, from, vec2(60.0, 40.0));
    w.rest();
    let drawn = box_of(&w);
    assert!(w.state().zoom() > zoom * 10.0, "in: {} from {zoom}", w.state().zoom());
    assert!(near_point(drawn.left_top(), from, 2.0), "from where it was pressed: {drawn:?}");
    assert!(thumb.contains_rect(drawn), "and it shows: {drawn:?}");
}

#[test]
fn a_side_dragged_past_the_ends_of_the_range_stops_there_and_keeps_the_opposite_side() {
    let mut w = zoomed(1.0, 200.0);
    let before = box_of(&w);
    drag(&mut w, before.right_center(), vec2(90_000.0, 0.0));
    w.rest();
    assert!((w.state().zoom() - 0.01).abs() < 1e-9, "1% at the least: {}", w.state().zoom());
    assert!((box_of(&w).left() - before.left()).abs() < 1.5, "the left side stays: {:?}", box_of(&w));

    let mut w = zoomed(1.0, 200.0);
    let before = box_of(&w);
    drag(&mut w, before.right_center(), vec2(-500.0, 0.0));
    w.rest();
    let top = w.state().zoom();
    assert!(top >= 10.0, "the top of the range: {top}");
    assert!((box_of(&w).left() - before.left()).abs() < 1.5, "a side dragged past the opposite one stops: {:?}", box_of(&w));
    run_command(&mut w, "view.zoom", json!({"percent": 100_000}));
    assert!((w.state().zoom() - top).abs() < 1e-9, "no higher than the page's top: {} and {top}", w.state().zoom());
}
