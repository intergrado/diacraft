//! Page Width as a mode beside Fit to Window, and how both follow the drawing area.

use egui::{Event, Key, Modifiers, MouseWheelSource, MouseWheelUnit, Rect, TouchPhase, pos2, vec2};
use serde_json::{Value, json};

use crate::canvas::scroll_bars::press;
use crate::edit::text::editing::key;
use crate::support::{Rest, Window, drawing_window, move_to, run_command};

/// A window whose drawing area is 1,200 points wide, and one whose area is 800.
const WIDE: [f32; 2] = [1499.0, 900.0];
const NARROW: [f32; 2] = [1099.0, 900.0];

/// The default page, US Letter landscape, across.
const PAGE_W: f64 = 11.0;
const PAGE_H: f64 = 8.5;

/// The room that Page Width keeps above the top of the page, in points: half of the 54 that a fit leaves above and below.
const ROOM_ABOVE: f32 = 27.0;

fn area(w: &Window) -> Rect {
    w.state().element("canvas").expect("the drawing area is drawn").rect
}

fn state(w: &Window) -> Value {
    w.state().window_state()
}

fn zoom(w: &Window) -> f64 {
    state(w)["zoomPercent"].as_f64().expect("zoomPercent is a number")
}

fn page_rect(w: &Window) -> Rect {
    let [x, y, width, height] = w.state().shown_page_rect().expect("a page is shown");
    Rect::from_min_size(pos2(x, y), vec2(width, height))
}

/// The zoom percent a fit of the page in `room` takes: whole points to the inch, or steps of 0.4 below 10.
fn fit_percent(room: Rect, width: bool) -> f64 {
    let across = f64::from(room.width()) / (PAGE_W + 0.5);
    let down = if width { f64::INFINITY } else { (f64::from(room.height()) - 54.0) / PAGE_H };
    let most = across.min(down);
    let points = if most >= 10.0 { most.floor() } else { (most / 0.4).floor() * 0.4 };
    points / 96.0 * 100.0
}

/// The page height, in inches, that the drawing area shows [`ROOM_ABOVE`] points below its top edge.
fn height_at_the_top(w: &Window) -> f64 {
    let (view, room) = w.state().shown_view().expect("a page is shown");
    view.to_page(room, room.center_top() + vec2(0.0, ROOM_ABOVE)).1
}

fn scroll_down(w: &mut Window, by: f32) {
    let at = area(w).center();
    for _ in 0..3 {
        move_to(w, at);
    }
    w.input_mut().events.push(Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta: vec2(0.0, by),
        phase: TouchPhase::Move,
        modifiers: Modifiers::NONE,
        source: MouseWheelSource::Unknown,
    });
    for _ in 0..12 {
        w.step();
    }
    w.rest();
}

/// Fit Page and Page Width each follow the drawing area from 1,200 points across to 800, the page in the middle of what is left.
#[test]
fn a_fit_follows_the_area_in_both_modes() {
    for (command, width) in [("view.fitPage", false), ("view.fitWidth", true)] {
        let mut w = drawing_window(WIDE);
        let wide = area(&w);
        assert!((wide.width() - 1200.0).abs() < 1.0, "the starting area is 1200 points wide: {wide:?}");
        run_command(&mut w, command, json!({}));
        let before = zoom(&w);
        w.set_size(vec2(NARROW[0], NARROW[1]));
        w.rest();
        let narrow = area(&w);
        assert!((narrow.width() - 800.0).abs() < 1.0, "the narrower area is 800 points wide: {narrow:?}");
        let expected = fit_percent(narrow, width);
        assert!((zoom(&w) - expected).abs() < 0.2, "{command}: {}% against {expected}%", zoom(&w));
        assert!(zoom(&w) < before, "{command} follows the narrower area: {before}% -> {}%", zoom(&w));
        let page = page_rect(&w);
        let (left, top) = (page.left() - narrow.left(), page.top() - narrow.top());
        let right = narrow.right() - page.right();
        let bottom = narrow.bottom() - page.bottom();
        let beside = 0.5 * page.width() / PAGE_W as f32;
        assert!(left + right >= beside - 0.5, "{command}: {page:?} leaves {:.1} beside it in {narrow:?}", left + right);
        assert!((left - right).abs() < 1.0, "{command} centres across: {page:?} in {narrow:?}");
        if width {
            assert!((top - ROOM_ABOVE).abs() < 1.0, "Page Width keeps the room above the page at the top of the area: {page:?} in {narrow:?}");
        } else {
            assert!(page.height() <= narrow.height() - 54.0 + 0.5, "{command}: page {:.1} high in {narrow:?}", page.height());
            assert!(top + bottom >= 53.5, "{command}: {page:?} leaves {:.1} above and below in {narrow:?}", top + bottom);
            assert!((top - bottom).abs() < 1.0, "Fit Page centres down: {page:?} in {narrow:?}");
        }
    }
}

/// Two windows side by side: each Page Width view is worked out again for its tile, and again when the whole window changes width.
#[test]
fn two_windows_side_by_side_refit_page_width_to_each_tile() {
    let mut w = drawing_window(WIDE);
    let wide = area(&w);
    assert!((wide.width() - 1200.0).abs() < 1.0, "the starting area is 1200 points wide: {wide:?}");
    run_command(&mut w, "view.fitWidth", json!({}));
    let single = zoom(&w);
    run_command(&mut w, "window.newView", json!({}));
    run_command(&mut w, "window.arrangeAll", json!({}));
    let tiles = state(&w)["tiles"]["list"].as_array().expect("tiles").clone();
    assert_eq!(tiles.len(), 2, "{tiles:?}");
    let views = state(&w)["views"]["list"].as_array().expect("views").clone();
    let zooms = |w: &Window| -> Vec<(u64, f64)> {
        state(w)["views"]["list"]
            .as_array()
            .expect("views")
            .iter()
            .map(|entry| (entry["view"].as_u64().unwrap(), entry["zoomPercent"].as_f64().unwrap()))
            .collect()
    };
    let before = zooms(&w);
    assert_eq!(before.len(), 2, "{views:?}");
    for (view, z) in &before {
        assert!(*z < single, "window {view} refits Page Width to its tile: {z}% against {single}% whole");
    }
    assert!((before[0].1 - before[1].1).abs() < 0.2, "two equal tiles have the same zoom: {before:?}");
    w.set_size(vec2(1200.0, 900.0));
    w.rest();
    assert_eq!(state(&w)["tiles"]["list"].as_array().map(Vec::len), Some(2), "still side by side");
    let after = zooms(&w);
    for (view, z) in &after {
        let earlier = before.iter().find(|(id, _)| id == view).map(|(_, z)| *z).unwrap_or_default();
        assert!(*z < earlier, "window {view} follows the narrower window: {earlier}% -> {z}%");
    }
}

/// A scroll up or down keeps Page Width; the new width refits it and keeps the height scrolled to.
#[test]
fn a_scroll_down_keeps_page_width_and_a_new_width_keeps_the_height() {
    let mut w = drawing_window(WIDE);
    run_command(&mut w, "view.fitWidth", json!({}));
    let room = area(&w);
    scroll_down(&mut w, -120.0);
    let scrolled = height_at_the_top(&w);
    assert!(page_rect(&w).top() < room.top(), "the wheel scrolled the page down: {:?} in {room:?}", page_rect(&w));
    w.set_size(vec2(NARROW[0], NARROW[1]));
    w.rest();
    let narrow = area(&w);
    let expected = fit_percent(narrow, true);
    assert!((zoom(&w) - expected).abs() < 0.2, "a new width refits: {}% against {expected}%", zoom(&w));
    let after = height_at_the_top(&w);
    assert!((after - scrolled).abs() < 1e-6, "the height scrolled to stays at the top: {scrolled} then {after}");
}

/// A zoom by hand or a move across ends Page Width; a new width changes nothing after it.
#[test]
fn a_hand_zoom_or_a_move_across_ends_page_width() {
    for (command, params) in [("view.zoom", json!({"percent": 150})), ("view.pan", json!({"dx": 40.0, "dy": 0.0}))] {
        let mut w = drawing_window(WIDE);
        run_command(&mut w, "view.fitWidth", json!({}));
        run_command(&mut w, command, params);
        let kept = w.state().shown_view().expect("a page is shown").0;
        let before = zoom(&w);
        w.set_size(vec2(NARROW[0], NARROW[1]));
        w.rest();
        assert!((zoom(&w) - before).abs() < 0.05, "{command} ends Page Width: {before}% -> {}%", zoom(&w));
        assert_eq!(w.state().shown_view().expect("a page is shown").0.center, kept.center, "{command}: a new width does not move the view");
    }
}

/// The window's width changes after `act`, and whether Page Width follows it: the zoom is then that of the narrower area.
#[track_caller]
fn follows_the_narrower_area(w: &mut Window) -> bool {
    let before = zoom(w);
    w.set_size(vec2(NARROW[0], NARROW[1]));
    w.rest();
    let expected = fit_percent(area(w), true);
    if (zoom(w) - expected).abs() < 0.2 {
        return true;
    }
    assert!((zoom(w) - before).abs() < 0.05, "neither fitted nor left as it was: {before}% -> {}%, a fit would be {expected}%", zoom(w));
    false
}

/// Fit to Window ends with a move up or down too: one notch of the wheel and one press of a bar's arrow each leave the page where they took it.
#[test]
fn a_scroll_up_or_down_ends_fit_to_window() {
    for by_the_wheel in [true, false] {
        let mut w = drawing_window(WIDE);
        run_command(&mut w, "view.fitPage", json!({}));
        let before = page_rect(&w);
        if by_the_wheel {
            scroll_down(&mut w, -50.0);
        } else {
            press(&mut w, "canvas.scroll.y.more");
        }
        assert!(
            page_rect(&w).top() < before.top() - 20.0,
            "wheel {by_the_wheel}: the page went up and stays there: {before:?} -> {:?}",
            page_rect(&w)
        );
        let kept = zoom(&w);
        w.set_size(vec2(NARROW[0], NARROW[1]));
        w.rest();
        assert!((zoom(&w) - kept).abs() < 0.05, "wheel {by_the_wheel}: the fit is over: {kept}% -> {}%", zoom(&w));
    }
}

/// A move up or down keeps Page Width, whatever made it: an arrow of the right bar, Page Down, Home and a move by a command.
#[test]
fn a_move_up_or_down_keeps_page_width() {
    for how in ["arrow", "page down", "home", "command"] {
        let mut w = drawing_window(WIDE);
        run_command(&mut w, "view.fitWidth", json!({}));
        match how {
            "arrow" => press(&mut w, "canvas.scroll.y.more"),
            "page down" => key(&mut w, Key::PageDown, Modifiers::NONE),
            "home" => key(&mut w, Key::Home, Modifiers::NONE),
            _ => {
                run_command(&mut w, "view.pan", json!({"dx": 0.0, "dy": -40.0}));
            }
        }
        assert!(follows_the_narrower_area(&mut w), "{how} keeps Page Width");
    }
}

/// A move across ends Page Width: an arrow of the lower bar.
#[test]
fn a_move_across_by_a_bar_ends_page_width() {
    let mut w = drawing_window(WIDE);
    run_command(&mut w, "view.fitWidth", json!({}));
    press(&mut w, "canvas.scroll.x.more");
    assert!(!follows_the_narrower_area(&mut w), "a move across ends Page Width");
}

/// Two rectangles 6 inches apart from the left of one to the right of the other, grouped, and the group's window open.
fn open_a_group_six_inches_wide(w: &mut Window) {
    let ids: Vec<Value> = [[[2.0, 3.0], [3.0, 4.0]], [[7.0, 4.0], [8.0, 5.0]]]
        .iter()
        .map(|points| w.state_mut().execute("shape.draw", &json!({"page": 1, "tool": "rectangle", "points": points})).expect("drawn")["id"].clone())
        .collect();
    let group = w.state_mut().execute("shape.group", &json!({"ids": ids, "page": 1})).expect("grouped")["id"].clone();
    run_command(w, "window.openGroup", json!({"id": group, "page": 1}));
}

/// The box of the members, from x = 2 to 8 inches, fills the area across with about a quarter of an inch of it on each side.
#[track_caller]
fn the_box_fills_the_area_across(w: &Window, what: &str) {
    let room = area(w);
    let at = |x: f64| w.state().screen_point_at((x, 3.0)).expect("the page point maps to the screen").x;
    let (left, right) = (at(2.0) - room.left(), room.right() - at(8.0));
    let quarter = 0.25 * (at(3.0) - at(2.0));
    let beside = quarter - 0.5..quarter + 4.0;
    assert!(beside.contains(&left) && beside.contains(&right), "{what}: {left} left and {right} right of the members, {quarter} wanted, in {room:?}");
}

/// Both fits take the box round a group's members for the page in the group's window, and follow the area.
#[test]
fn both_fits_take_the_box_of_the_members_in_the_window_of_a_group() {
    for command in ["view.fitPage", "view.fitWidth"] {
        let mut w = drawing_window(WIDE);
        open_a_group_six_inches_wide(&mut w);
        run_command(&mut w, command, json!({}));
        the_box_fills_the_area_across(&w, command);
        w.set_size(vec2(NARROW[0], NARROW[1]));
        w.rest();
        the_box_fills_the_area_across(&w, command);
    }
}
