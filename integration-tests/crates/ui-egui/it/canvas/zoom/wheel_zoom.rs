//! The mouse wheel setting: off, the wheel scrolls and Ctrl zooms; on, the wheel zooms about the pointer and Ctrl scrolls.

use egui::{Event, Modifiers, MouseWheelSource, MouseWheelUnit, Pos2, TouchPhase, Vec2, vec2};
use serde_json::json;

use crate::support::{Rest, Window, drawing_window, move_to, run_command};

const CTRL: Modifiers = Modifiers { alt: false, ctrl: true, shift: false, mac_cmd: false, command: true };
const SHIFT: Modifiers = Modifiers { alt: false, ctrl: false, shift: true, mac_cmd: false, command: false };

const CTRL_SHIFT: Modifiers = Modifiers { alt: false, ctrl: true, shift: true, mac_cmd: false, command: true };

fn area(w: &Window) -> egui::Rect {
    w.state().element("canvas").expect("the drawing area is drawn").rect
}

fn pct(w: &Window) -> f64 {
    (w.state().zoom() * 10_000.0).round() / 100.0
}

fn set_zoom(w: &mut Window, percent: f64) {
    run_command(w, "view.zoom", json!({"percent": percent}));
}

fn set_zoom_with_wheel(w: &mut Window, on: bool) {
    let result = w.state_mut().execute("window.zoomWithWheel", &json!({"on": on}));
    assert!(result.is_ok(), "window.zoomWithWheel sets the setting: {result:?}");
    w.rest();
    assert_eq!(w.state().window_state()["zoomWithWheel"], json!(on), "the window state reports the setting");
}

fn point_at_origin(w: &Window) -> Pos2 {
    w.state().screen_point_at((0.0, 0.0)).expect("the page point maps to the screen")
}

fn wheel(w: &mut Window, at: Pos2, delta: Vec2, unit: MouseWheelUnit, modifiers: Modifiers, source: MouseWheelSource) {
    for _ in 0..3 {
        move_to(w, at);
    }
    w.input_mut().events.push(Event::MouseWheel { unit, delta, phase: TouchPhase::Move, modifiers, source });
    for _ in 0..12 {
        w.step();
    }
    w.rest();
}

/// Off at first: the wheel alone scrolls the page and Ctrl with the wheel zooms about the pointer.
#[test]
fn off_the_wheel_scrolls_and_ctrl_with_the_wheel_zooms() {
    let mut w = drawing_window([1280.0, 720.0]);
    assert_eq!(w.state().window_state()["zoomWithWheel"], json!(false), "the setting is off at first");
    set_zoom(&mut w, 100.0);
    let at = area(&w).center() + vec2(90.0, -60.0);
    let before = point_at_origin(&w);
    wheel(&mut w, at, vec2(0.0, -60.0), MouseWheelUnit::Point, Modifiers::NONE, MouseWheelSource::Unknown);
    assert_eq!(pct(&w), 100.0, "the wheel alone scrolls");
    assert!(point_at_origin(&w).y < before.y - 20.0, "the page went up: {before:?} -> {:?}", point_at_origin(&w));
    let page_at = w.state().page_point_at(at).expect("the pointer is over the page");
    wheel(&mut w, at, vec2(0.0, 1.0), MouseWheelUnit::Line, CTRL, MouseWheelSource::Unknown);
    assert!(pct(&w) > 100.0, "Ctrl with the wheel zooms in: {}%", pct(&w));
    let after = w.state().page_point_at(at).expect("the pointer is over the page");
    assert!((page_at.0 - after.0).abs() < 0.01 && (page_at.1 - after.1).abs() < 0.01, "about the pointer: {page_at:?} then {after:?}");
}

/// On: the wheel alone zooms about the pointer, Ctrl with the wheel scrolls up and down, a trackpad's two-finger scroll still scrolls where the
/// system tells them apart, and a source the system does not tell apart counts as the wheel.
#[test]
fn on_the_wheel_zooms_and_ctrl_with_the_wheel_scrolls() {
    let mut w = drawing_window([1280.0, 720.0]);
    set_zoom(&mut w, 100.0);
    set_zoom_with_wheel(&mut w, true);
    let at = area(&w).center() + vec2(90.0, -60.0);

    let page_at = w.state().page_point_at(at).expect("the pointer is over the page");
    wheel(&mut w, at, vec2(0.0, 1.0), MouseWheelUnit::Line, Modifiers::NONE, MouseWheelSource::Wheel);
    assert!(pct(&w) > 100.0, "the wheel alone zooms in: {}%", pct(&w));
    let after = w.state().page_point_at(at).expect("the pointer is over the page");
    assert!((page_at.0 - after.0).abs() < 0.01 && (page_at.1 - after.1).abs() < 0.01, "about the pointer: {page_at:?} then {after:?}");

    set_zoom(&mut w, 100.0);
    let before = point_at_origin(&w);
    wheel(&mut w, at, vec2(0.0, -60.0), MouseWheelUnit::Point, CTRL, MouseWheelSource::Wheel);
    assert_eq!(pct(&w), 100.0, "Ctrl with the wheel scrolls, not zooms");
    assert!(point_at_origin(&w).y < before.y - 20.0, "the page went up: {before:?} -> {:?}", point_at_origin(&w));

    set_zoom(&mut w, 100.0);
    let before = point_at_origin(&w);
    wheel(&mut w, at, vec2(0.0, -60.0), MouseWheelUnit::Point, Modifiers::NONE, MouseWheelSource::Trackpad);
    assert_eq!(pct(&w), 100.0, "a trackpad's two-finger scroll is not the wheel");
    assert!(point_at_origin(&w).y < before.y - 20.0, "and it still scrolls the page: {before:?} -> {:?}", point_at_origin(&w));

    set_zoom(&mut w, 100.0);
    wheel(&mut w, at, vec2(0.0, 1.0), MouseWheelUnit::Line, Modifiers::NONE, MouseWheelSource::Unknown);
    assert!(pct(&w) > 100.0, "a source the system does not tell apart counts as the wheel: {}%", pct(&w));
}

/// A window at 100% with the setting on, and the point the pointer turns the wheel at.
fn window_with_the_setting() -> (Window, Pos2) {
    let mut w = drawing_window([1280.0, 720.0]);
    set_zoom(&mut w, 100.0);
    set_zoom_with_wheel(&mut w, true);
    let at = area(&w).center() + vec2(90.0, -60.0);
    (w, at)
}

/// The box exchanges the wheel alone and the wheel with Ctrl, and Shift adds its direction to the one that scrolls: a notch up with each.
#[test]
fn with_the_box_ticked_a_notch_up_does_the_four_things() {
    // The keys held, and how far the paper moves to the right and down in points; `None` for a notch that zooms. A notch scrolls 40 points here.
    for (keys, held, scrolls) in [
        ("no key", Modifiers::NONE, None),
        ("Shift", SHIFT, None),
        ("Ctrl", CTRL, Some(vec2(0.0, 40.0))),
        ("Ctrl+Shift", CTRL_SHIFT, Some(vec2(40.0, 0.0))),
    ] {
        let (mut w, at) = window_with_the_setting();
        let before = point_at_origin(&w);
        wheel(&mut w, at, vec2(0.0, 1.0), MouseWheelUnit::Line, held, MouseWheelSource::Wheel);
        let Some(way) = scrolls else {
            assert!((pct(&w) - 133.33).abs() < 0.01, "{keys}: the next step in, not {}%", pct(&w));
            wheel(&mut w, at, vec2(0.0, -1.0), MouseWheelUnit::Line, held, MouseWheelSource::Wheel);
            assert_eq!(pct(&w), 100.0, "{keys}: and back");
            continue;
        };
        assert_eq!(pct(&w), 100.0, "{keys} scrolls");
        let moved = point_at_origin(&w) - before;
        assert!((moved - way).length() < 0.5, "{keys}: the paper moved by {moved:?}, not {way:?}");
    }
}

/// A fast wheel, three notches in one frame: three preset steps about the pointer, and with Ctrl three notches of scrolling.
#[test]
fn a_fast_wheel_counts_every_notch() {
    let notches = |w: &mut Window, at: Pos2, delta: Vec2, unit: MouseWheelUnit, modifiers: Modifiers| {
        for _ in 0..3 {
            move_to(w, at);
        }
        for _ in 0..3 {
            w.input_mut().events.push(Event::MouseWheel { unit, delta, phase: TouchPhase::Move, modifiers, source: MouseWheelSource::Wheel });
        }
        for _ in 0..12 {
            w.step();
        }
        w.rest();
    };
    let (mut w, at) = window_with_the_setting();
    notches(&mut w, at, vec2(0.0, 1.0), MouseWheelUnit::Line, Modifiers::NONE);
    assert_eq!(pct(&w), 200.0, "133, 166 and 200 percent");
    let (mut w, at) = window_with_the_setting();
    let before = point_at_origin(&w);
    notches(&mut w, at, vec2(0.0, -20.0), MouseWheelUnit::Point, CTRL);
    assert_eq!(pct(&w), 100.0, "Ctrl with the wheel scrolls");
    assert!((before.y - point_at_origin(&w).y - 60.0).abs() < 1.0, "three notches of 20 points: {before:?} -> {:?}", point_at_origin(&w));
}

/// In two windows side by side the wheel zooms the one under the pointer, the one behind too, and leaves the other as it was.
#[test]
fn side_by_side_the_wheel_zooms_the_window_under_the_pointer() {
    let (mut w, _) = window_with_the_setting();
    run_command(&mut w, "window.newView", json!({}));
    run_command(&mut w, "window.arrangeAll", json!({}));
    let tiles = w.state().window_state()["tiles"]["list"].as_array().expect("tiles").clone();
    let active = w.state().window_state()["views"]["active"].as_u64().expect("an active view");
    let rect_of_tile = |tile: &serde_json::Value| {
        let numbers: Vec<f32> = tile["rect"].as_array().expect("a rectangle").iter().map(|v| v.as_f64().expect("a number") as f32).collect();
        egui::Rect::from_min_size(egui::pos2(numbers[0], numbers[1]), vec2(numbers[2], numbers[3]))
    };
    let zoom_of = |w: &Window, view: u64| -> f64 {
        let list = w.state().window_state()["views"]["list"].as_array().expect("views").clone();
        list.iter().find(|entry| entry["view"] == view).expect("the window")["zoomPercent"].as_f64().expect("a zoom")
    };
    let front_tile = tiles.iter().find(|tile| tile["view"] == active).expect("the front window's tile");
    let behind_tile = tiles.iter().find(|tile| tile["view"] != active).expect("the behind window's tile");
    let (front, behind) = (active, behind_tile["view"].as_u64().expect("a view"));
    let (front_rect, behind_rect) = (rect_of_tile(front_tile), rect_of_tile(behind_tile));
    let (was_front, was_behind) = (zoom_of(&w, front), zoom_of(&w, behind));
    wheel(&mut w, behind_rect.center(), vec2(0.0, 1.0), MouseWheelUnit::Line, Modifiers::NONE, MouseWheelSource::Wheel);
    let behind_now = zoom_of(&w, behind);
    assert!(behind_now > was_behind, "a turn over the window behind zooms it: {was_behind} -> {behind_now}");
    assert_eq!(zoom_of(&w, front), was_front, "and leaves the window in front as it was");
    wheel(&mut w, front_rect.center(), vec2(0.0, 1.0), MouseWheelUnit::Line, Modifiers::NONE, MouseWheelSource::Wheel);
    assert!(zoom_of(&w, front) > was_front, "a turn over the window in front zooms it too");
    assert_eq!(zoom_of(&w, behind), behind_now, "and leaves the window behind as it was");
}
