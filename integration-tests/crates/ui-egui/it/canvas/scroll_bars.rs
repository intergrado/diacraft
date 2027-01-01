//! The scroll bars of the drawing window: where they stand, what they range over, what an arrow, a press beside the thumb and a drag of it do, and that each window
//! has its own pair.

use std::time::Duration;

use diacraft_testkit::fixtures::landscape_session;
use egui::{Rect, pos2, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::json;

use crate::canvas::touch::{Hand, settle};
use crate::support::{Rest, Window, button, click, drag, drawing_window, move_to, run_command};

pub(super) const SIZE: [f32; 2] = [1280.0, 800.0];

/// What the drawing area shows of the page, in inches, y up.
#[derive(Debug, Clone, Copy)]
pub(super) struct Seen {
    pub(super) left: f64,
    pub(super) right: f64,
    pub(super) bottom: f64,
    pub(super) top: f64,
}

/// A window on a Letter page (8.5 by 11 in) at 100%, where one inch is 96 points.
pub(super) fn letter() -> Window {
    let mut w = drawing_window(SIZE);
    run_command(&mut w, "page.size", json!({"page": 1, "width": 8.5, "height": 11.0}));
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    w
}

pub(super) fn rect(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

pub(super) fn seen(w: &Window) -> Seen {
    let (view, area) = w.state().shown_view().expect("a page on view");
    let ((left, bottom), (right, top)) = view.visible(area);
    Seen { left, right, bottom, top }
}

#[track_caller]
pub(super) fn near(found: f64, wanted: f64, what: &str) {
    assert!((found - wanted).abs() < 0.03, "{what}: {found} and not {wanted}");
}

/// Drags the thumb of the bar `x` or `y` by `by` points.
fn drag_thumb(w: &mut Window, bar: &str, by: egui::Vec2) {
    let thumb = rect(w, &format!("canvas.scroll.{bar}.thumb"));
    drag(w, thumb.center(), by);
    w.rest();
}

#[test]
fn the_bars_stand_beside_the_drawing_and_after_the_page_tabs() {
    let w = letter();
    let canvas = rect(&w, "canvas");
    let (less, more, track) = (rect(&w, "canvas.scroll.y.less"), rect(&w, "canvas.scroll.y.more"), rect(&w, "canvas.scroll.y"));
    assert!((less.left() - canvas.right()).abs() < 0.5 && less.width() >= 10.0, "right of the drawing: {less:?} {canvas:?}");
    assert!((less.top() - canvas.top()).abs() < 0.5 && (more.bottom() - canvas.bottom()).abs() < 0.5, "as high as the drawing: {less:?} {more:?}");
    assert!(track.top() >= less.bottom() - 0.5 && track.bottom() <= more.top() + 0.5, "{track:?}");
    let (left, add) = (rect(&w, "canvas.scroll.x.less"), rect(&w, "page-tabs.add"));
    assert!(left.top() >= canvas.bottom() && left.left() > add.right(), "in the row of the page tabs, after its buttons: {left:?} {add:?}");
    assert!(rect(&w, "canvas.scroll.x.more").right() <= SIZE[0], "and in the window");
}

/// A Letter page with nothing beside it, at 100%. The room is one page width left and right and three quarters of a height above and below.
#[test]
fn a_letter_page_has_a_page_width_beside_it_and_three_quarters_of_a_height() {
    let mut w = letter();
    drag_thumb(&mut w, "x", vec2(-4000.0, 0.0));
    near(seen(&w).left, -8.5, "the left end");
    drag_thumb(&mut w, "x", vec2(4000.0, 0.0));
    near(seen(&w).right, 17.0, "the right end");
    drag_thumb(&mut w, "y", vec2(0.0, -4000.0));
    near(seen(&w).top, 19.25, "the upper end");
    drag_thumb(&mut w, "y", vec2(0.0, 4000.0));
    near(seen(&w).bottom, -8.25, "the lower end");
}

#[test]
fn an_arrow_moves_the_view_by_64_points() {
    let mut w = letter();
    let inches = 64.0 / 96.0;
    let was = seen(&w);
    press(&mut w, "canvas.scroll.x.more");
    near(seen(&w).left, was.left + inches, "right");
    press(&mut w, "canvas.scroll.x.less");
    near(seen(&w).left, was.left, "left again");
    press(&mut w, "canvas.scroll.y.less");
    near(seen(&w).top, was.top + inches, "up");
    press(&mut w, "canvas.scroll.y.more");
    near(seen(&w).top, was.top, "down again");
}

/// A click of the pointer in the middle of the element `name`.
pub(super) fn press(w: &mut Window, name: &str) {
    let at = rect(w, name).center();
    click(w, at);
    w.rest();
}

#[test]
fn a_press_beside_the_thumb_moves_by_one_view() {
    let mut w = letter();
    run_command(&mut w, "view.zoom", json!({"percent": 400}));
    let was = seen(&w);
    let (width, height) = (was.right - was.left, was.top - was.bottom);
    let (track, thumb) = (rect(&w, "canvas.scroll.x"), rect(&w, "canvas.scroll.x.thumb"));
    click(&mut w, pos2(track.left() + 2.0, track.center().y));
    w.rest();
    near(seen(&w).left, was.left - width, "a view to the left");
    assert!(rect(&w, "canvas.scroll.x.thumb").left() < thumb.left(), "the thumb went with it");
    let track = rect(&w, "canvas.scroll.y");
    click(&mut w, pos2(track.center().x, track.bottom() - 2.0));
    w.rest();
    near(seen(&w).top, was.top - height, "a view downwards");
}

/// A press that is held goes on, after a short wait and then at a steady pace, by the clock.
#[test]
fn a_held_arrow_goes_on() {
    let mut w = letter();
    run_command(&mut w, "view.zoom", json!({"percent": 400}));
    let at = rect(&w, "canvas.scroll.x.more").center();
    let was = seen(&w);
    for _ in 0..3 {
        move_to(&mut w, at);
    }
    button(&mut w, at, true);
    let step = 64.0 / (96.0 * 4.0);
    near(seen(&w).left, was.left + step, "one step at the press");
    for _ in 0..3 {
        w.advance(Duration::from_millis(100));
        w.step();
    }
    near(seen(&w).left, was.left + step, "not yet repeated");
    for _ in 0..6 {
        w.advance(Duration::from_millis(100));
        w.step();
    }
    assert!(seen(&w).left > was.left + 4.0 * step, "it goes on: {:?}", seen(&w));
    button(&mut w, at, false);
    let stopped = seen(&w);
    for _ in 0..5 {
        w.advance(Duration::from_millis(100));
        w.step();
    }
    near(seen(&w).left, stopped.left, "it stops when the button is let go");
}

/// At Fit to Window both bars work, the page is fitted in what is left beside them, and a bar ends the fit.
#[test]
fn both_bars_work_at_fit_to_window() {
    let mut w = letter();
    run_command(&mut w, "view.fitPage", json!({}));
    let (canvas, page) = (rect(&w, "canvas"), w.state().shown_page_rect().unwrap());
    assert!((f64::from(page[0] + page[2] / 2.0) - f64::from(canvas.center().x)).abs() < 1.0, "fitted beside the bar: {page:?} in {canvas:?}");
    let was = seen(&w);
    drag_thumb(&mut w, "x", vec2(40.0, 0.0));
    drag_thumb(&mut w, "y", vec2(0.0, 40.0));
    let moved = seen(&w);
    assert!(moved.left > was.left && moved.top < was.top, "{was:?} {moved:?}");
    let zoom = w.state().zoom();
    w.set_size(vec2(900.0, 700.0));
    w.rest();
    assert!((w.state().zoom() - zoom).abs() < 1e-9, "a fit that a bar ended is not fitted again");
}

/// The page's edge reaches at least the middle of the view at each end when the whole page is in view.
#[test]
fn at_fit_to_window_each_end_takes_the_page_to_the_middle() {
    let mut w = letter();
    run_command(&mut w, "view.fitPage", json!({}));
    let half = |s: Seen| ((s.left + s.right) / 2.0, (s.bottom + s.top) / 2.0);
    drag_thumb(&mut w, "x", vec2(-4000.0, 0.0));
    assert!(half(seen(&w)).0 <= 0.02, "the page starts at the middle or beyond: {:?}", seen(&w));
    drag_thumb(&mut w, "x", vec2(4000.0, 0.0));
    assert!(half(seen(&w)).0 >= 8.48, "{:?}", seen(&w));
    drag_thumb(&mut w, "y", vec2(0.0, -4000.0));
    assert!(half(seen(&w)).1 >= 10.98, "{:?}", seen(&w));
    drag_thumb(&mut w, "y", vec2(0.0, 4000.0));
    assert!(half(seen(&w)).1 <= 0.02, "{:?}", seen(&w));
}

#[test]
fn a_shape_beside_the_page_does_not_widen_the_range() {
    let mut w = letter();
    run_command(&mut w, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[20.0, 1.0], [22.0, 2.0]]}));
    let page = w.state().shown_page_rect().unwrap();
    assert!((page[2] - 8.5 * 96.0).abs() < 1.0, "the page did not grow: {page:?}");
    drag_thumb(&mut w, "x", vec2(4000.0, 0.0));
    near(seen(&w).right, 17.0, "a page width past the page, short of the shape");
    drag_thumb(&mut w, "x", vec2(-4000.0, 0.0));
    near(seen(&w).left, -8.5, "the other end stays");
}

/// A view that the wheel or a drag has taken farther stays there, and the bar reaches it. The bar brings it back no farther than it was.
#[test]
fn a_view_farther_than_the_range_stays_and_the_bar_reaches_it() {
    let mut w = letter();
    run_command(&mut w, "view.pan", json!({"dx": -3000, "dy": 0}));
    let far = seen(&w);
    assert!(far.right > 17.0, "{far:?}");
    near(seen(&w).left, far.left, "it stays");
    let (track, thumb) = (rect(&w, "canvas.scroll.x"), rect(&w, "canvas.scroll.x.thumb"));
    assert!((thumb.right() - track.right()).abs() < 2.0, "the thumb is at the end of a range that reaches the view: {thumb:?} {track:?}");
    press(&mut w, "canvas.scroll.x.more");
    near(seen(&w).left, far.left, "no farther than it is");
    press(&mut w, "canvas.scroll.x.less");
    near(seen(&w).left, far.left - 64.0 / 96.0, "but back toward the page");
}

#[test]
fn a_screen_reader_is_told_the_name_and_the_place() {
    let w = letter();
    for name in ["Horizontal scroll bar", "Vertical scroll bar"] {
        let value = w.get_by_role_and_label(egui::Role::ScrollBar, name).accesskit_node().numeric_value();
        assert!(value.is_some_and(|value| (0.0..=100.0).contains(&value)), "{name}: {value:?}");
    }
    for name in ["Scroll the drawing left", "Scroll the drawing right", "Scroll the drawing up", "Scroll the drawing down"] {
        w.get_by_role_and_label(egui::Role::Button, name);
    }
}

#[test]
fn presentation_mode_has_no_bars() {
    let mut w = letter();
    run_command(&mut w, "window.presentation", json!({"on": true}));
    assert!(w.state().element("canvas.scroll.x").is_none() && w.state().element("canvas.scroll.y").is_none());
}

#[test]
fn a_small_window_still_has_both_bars() {
    let mut w = drawing_window([640.0, 480.0]);
    assert!(w.state().element("canvas.scroll.x").is_some() && w.state().element("canvas.scroll.y").is_some());
    let was = seen(&w);
    press(&mut w, "canvas.scroll.x.more");
    assert!(seen(&w).left > was.left);
    assert_eq!(w.state().ui_panics(), 0);
}

/// At the ends of the zoom's range the bars still go to the ends of theirs.
#[test]
fn the_bars_work_at_5_and_2500_percent() {
    let mut w = letter();
    for percent in [5.0, 2500.0] {
        run_command(&mut w, "view.zoom", json!({"percent": percent}));
        drag_thumb(&mut w, "x", vec2(-4000.0, 0.0));
        let end = seen(&w);
        let width = end.right - end.left;
        assert!((end.left + 8.5_f64.max(width / 2.0)).abs() < 0.5, "{percent}%: {end:?}");
        let thumb = rect(&w, "canvas.scroll.x.thumb");
        assert!(thumb.width() >= 10.0, "a thumb a finger finds: {thumb:?}");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// Each window side by side has its own right bar, and a press on the one of a window behind is that window's at once.
#[test]
fn each_window_side_by_side_has_its_own_bar() {
    let mut w = letter();
    w.state_mut().open_beside(landscape_session()).unwrap();
    w.rest();
    run_command(&mut w, "window.arrangeAll", json!({}));
    let tile = |w: &Window, view: u64| rect(w, &format!("tile.{view}"));
    let (front_view, behind_view) = (2, 1);
    let (front, behind) = (tile(&w, front_view), tile(&w, behind_view));
    let bar = rect(&w, "canvas.scroll.y.less").center();
    assert!(front.contains(bar), "the bar of the window in front is in its tile: {bar:?} {front:?}");
    let state = |w: &Window| w.state().window_state();
    let at = bar + vec2(behind.left() - front.left(), behind.top() - front.top());
    click(&mut w, at);
    w.rest();
    assert_eq!(state(&w)["views"]["active"].as_u64(), Some(1), "its window came to the front");
    let now = rect(&w, "canvas.scroll.y.less");
    assert!(tile(&w, 1).contains(now.center()), "and has the bar: {now:?}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Once a finger has touched the window the thumbs are wider and the lower bar is higher. The drawing area is as it was, so that nothing moves under the finger.
#[test]
fn a_finger_makes_the_thumbs_wider_and_moves_nothing() {
    let mut w = letter();
    let canvas = rect(&w, "canvas");
    let (right, lower) = (rect(&w, "canvas.scroll.y.thumb").width(), rect(&w, "canvas.scroll.x.less").height());
    let at = canvas.center();
    let mut hand = Hand::new();
    hand.down(&mut w, 1, at);
    hand.up(&mut w, 1, at);
    settle(&mut w);
    assert_eq!(rect(&w, "canvas"), canvas, "the drawing area is as it was");
    assert!(rect(&w, "canvas.scroll.y.thumb").width() > right + 4.0, "{right} {:?}", rect(&w, "canvas.scroll.y.thumb"));
    assert!(rect(&w, "canvas.scroll.x.less").height() > lower + 4.0, "{lower} {:?}", rect(&w, "canvas.scroll.x.less"));
}
