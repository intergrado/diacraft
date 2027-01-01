//! The wheel, Ctrl with the wheel, a pinch and a drag with the middle button over the window that is not in front.

use diacraft_engine::draw::text_view;
use egui::{Event, Modifiers, MouseWheelSource, MouseWheelUnit, PointerButton, Pos2, Rect, TouchPhase, pos2, vec2};
use serde_json::{Value, json};

use super::master_window::{a_box, edit as edit_master};
use super::side_by_side::tiles;
use super::strip::{new_view, show, state};
use crate::edit::text::editing::type_text;
use crate::files::saving::ctrl;
use crate::support::{Rest, Window, drawing_window, move_to, run_command};

const SIZE: [f32; 2] = [1200.0, 800.0];

fn arrange(w: &mut Window) {
    run_command(w, "window.arrangeAll", json!({}));
}

fn two_views() -> Window {
    let mut w = drawing_window(SIZE);
    run_command(&mut w, "view.zoom", json!({"percent": 100.0}));
    new_view(&mut w);
    arrange(&mut w);
    w
}

fn view_entry(w: &Window, view: u64) -> Value {
    let list = state(w)["views"]["list"].as_array().cloned().unwrap_or_default();
    list.into_iter().find(|entry| entry["view"] == view).unwrap_or_else(|| panic!("no window {view}"))
}

fn zoom_of(w: &Window, view: u64) -> f64 {
    view_entry(w, view)["zoomPercent"].as_f64().unwrap_or_else(|| panic!("no zoom for {view}"))
}

fn active(w: &Window) -> u64 {
    state(w)["views"]["active"].as_u64().unwrap_or(0)
}

fn area_of(w: &Window, view: u64) -> Rect {
    let entry = view_entry(w, view);
    let corners: Vec<f32> =
        entry["rect"].as_array().unwrap_or_else(|| panic!("no rectangle for {view}")).iter().map(|v| v.as_f64().expect("a number") as f32).collect();
    Rect::from_min_size(pos2(corners[0], corners[1]), vec2(corners[2], corners[3]))
}

fn wheel(w: &mut Window, at: Pos2, delta: egui::Vec2, unit: MouseWheelUnit, modifiers: Modifiers, source: MouseWheelSource) {
    for _ in 0..3 {
        move_to(w, at);
    }
    w.input_mut().events.push(Event::MouseWheel { unit, delta, phase: TouchPhase::Move, modifiers, source });
    for _ in 0..12 {
        w.step();
    }
    w.rest();
}

fn middle_drag(w: &mut Window, from: Pos2, to: Pos2) {
    let button = |w: &mut Window, pos: Pos2, pressed: bool| {
        w.input_mut().events.push(Event::PointerButton { pos, button: PointerButton::Middle, pressed, modifiers: Modifiers::NONE });
        w.step();
    };
    for _ in 0..3 {
        move_to(w, from);
    }
    button(w, from, true);
    for step in 1..=5 {
        move_to(w, from + (to - from) * (step as f32 / 5.0));
    }
    button(w, to, false);
    w.rest();
}

fn close(a: (f64, f64), b: (f64, f64), within: f64) -> bool {
    (a.0 - b.0).abs() <= within && (a.1 - b.1).abs() <= within
}

fn same_view(a: &Value, b: &Value) -> bool {
    ["view", "page", "zoomPercent", "shown", "rect"].iter().all(|key| a[key] == b[key])
}

/// The wheel over the window behind scrolls it by as much as it scrolls the one in front, and the window in front keeps its view, selection and place.
#[test]
fn the_wheel_scrolls_the_window_behind_by_as_much_as_the_window_in_front() {
    let mut w = two_views();
    let made = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0})).unwrap();
    w.rest();
    let shape = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    run_command(&mut w, "edit.select", json!({"ids": [shape]}));
    let front_entry = view_entry(&w, 2);
    let selection = w.state().selection().to_vec();
    let places = tiles(&w);
    let steps = w.state().session().history().unwrap().undo_len();
    let revision = w.state().session().revision();
    let front_view = w.state().shown_view().unwrap().0;
    show(&mut w, 1);
    let behind_before = w.state().shown_view().unwrap().0;
    show(&mut w, 2);
    let at = area_of(&w, 1).center();
    wheel(&mut w, at, vec2(0.0, -60.0), MouseWheelUnit::Point, Modifiers::NONE, MouseWheelSource::Unknown);
    assert_eq!(active(&w), 2, "the window in front stays in front");
    assert!(same_view(&view_entry(&w, 2), &front_entry), "the window in front keeps its view");
    assert_eq!(w.state().selection(), selection, "the selection in front stays");
    assert_eq!(tiles(&w), places, "the place of each window stays");
    assert_eq!(w.state().session().history().unwrap().undo_len(), steps, "no step of the drawing");
    assert_eq!(w.state().session().revision(), revision, "the drawing does not change");
    let now_front = w.state().shown_view().unwrap().0;
    assert!(close(now_front.center, front_view.center, 1e-6) && (now_front.zoom - front_view.zoom).abs() < 1e-9, "the window in front does not turn");
    show(&mut w, 1);
    let behind_after = w.state().shown_view().unwrap().0;
    show(&mut w, 2);
    let behind_delta = (behind_after.center.0 - behind_before.center.0, behind_after.center.1 - behind_before.center.1);
    assert!(behind_delta.1.abs() > 0.05, "the wheel scrolled the window behind: {behind_before:?} -> {behind_after:?}");
    let front_at = area_of(&w, 2).center();
    wheel(&mut w, front_at, vec2(0.0, -60.0), MouseWheelUnit::Point, Modifiers::NONE, MouseWheelSource::Unknown);
    let front_after = w.state().shown_view().unwrap().0;
    let front_delta = (front_after.center.0 - front_view.center.0, front_after.center.1 - front_view.center.1);
    assert!(close(behind_delta, front_delta, 0.001), "the same wheel scrolls the window in front by as much: {behind_delta:?} and {front_delta:?}");
}

/// Ctrl with the wheel zooms the window behind about the pointer, and leaves the window in front as it was.
#[test]
fn ctrl_with_the_wheel_zooms_the_window_behind_about_the_pointer() {
    let mut w = two_views();
    let at = area_of(&w, 1).center() + vec2(-70.0, 35.0);
    let front_entry = view_entry(&w, 2);
    let places = tiles(&w);
    show(&mut w, 1);
    let before = w.state().page_point_at(at).unwrap_or_else(|| panic!("the pointer is over the page"));
    let zoom_before = zoom_of(&w, 1);
    show(&mut w, 2);
    wheel(&mut w, at, vec2(0.0, 1.0), MouseWheelUnit::Line, ctrl(), MouseWheelSource::Unknown);
    assert_eq!(active(&w), 2, "the window in front stays in front");
    assert!(same_view(&view_entry(&w, 2), &front_entry), "the window in front keeps its view");
    assert_eq!(tiles(&w), places, "the place of each window stays");
    show(&mut w, 1);
    assert!(zoom_of(&w, 1) > zoom_before + 1.0, "Ctrl with the wheel zoomed the window behind: {zoom_before} -> {}", zoom_of(&w, 1));
    let after = w.state().page_point_at(at).unwrap_or_else(|| panic!("the pointer is still over the page"));
    assert!(close(before, after, 0.01), "about the pointer: {before:?} then {after:?}");
}

/// A pinch glides the window behind about the pointer.
#[test]
fn a_pinch_glides_the_window_behind_about_the_pointer() {
    let mut w = two_views();
    let at = area_of(&w, 1).center() + vec2(55.0, -45.0);
    let front_entry = view_entry(&w, 2);
    show(&mut w, 1);
    let before = w.state().page_point_at(at).unwrap_or_else(|| panic!("the pointer is over the page"));
    show(&mut w, 2);
    for _ in 0..3 {
        move_to(&mut w, at);
    }
    w.input_mut().events.push(Event::Zoom(1.1));
    w.step();
    w.rest();
    assert_eq!(active(&w), 2, "the window in front stays in front");
    assert!(same_view(&view_entry(&w, 2), &front_entry), "the window in front keeps its view");
    show(&mut w, 1);
    let zoom = zoom_of(&w, 1);
    assert!((zoom - 110.0).abs() < 0.2, "the pinch zoomed the window behind: {zoom}");
    let after = w.state().page_point_at(at).unwrap_or_else(|| panic!("the pointer is still over the page"));
    assert!(close(before, after, 0.01), "about the pointer: {before:?} then {after:?}");
}

/// With the box Zoom with the mouse wheel on, the wheel alone zooms the window behind about the pointer.
#[test]
fn the_wheel_setting_zooms_the_window_behind() {
    let mut w = two_views();
    run_command(&mut w, "window.zoomWithWheel", json!({"on": true}));
    let at = area_of(&w, 1).center() + vec2(50.0, -30.0);
    let front_entry = view_entry(&w, 2);
    show(&mut w, 1);
    let before = w.state().page_point_at(at).unwrap_or_else(|| panic!("the pointer is over the page"));
    let zoom_before = zoom_of(&w, 1);
    show(&mut w, 2);
    wheel(&mut w, at, vec2(0.0, 1.0), MouseWheelUnit::Line, Modifiers::NONE, MouseWheelSource::Wheel);
    assert_eq!(active(&w), 2, "the window in front stays in front");
    assert!(same_view(&view_entry(&w, 2), &front_entry), "the window in front keeps its view");
    show(&mut w, 1);
    assert!(zoom_of(&w, 1) > zoom_before + 1.0, "the wheel zoomed the window behind: {zoom_before} -> {}", zoom_of(&w, 1));
    let after = w.state().page_point_at(at).unwrap_or_else(|| panic!("the pointer is still over the page"));
    assert!(close(before, after, 0.01), "about the pointer: {before:?} then {after:?}");
}

/// A drag with the middle button that begins in the window behind moves it until the button comes up, also over the window in front.
#[test]
fn a_middle_drag_in_the_window_behind_moves_it_until_the_button_comes_up() {
    let mut w = two_views();
    let front_entry = view_entry(&w, 2);
    let places = tiles(&w);
    let steps = w.state().session().history().unwrap().undo_len();
    show(&mut w, 1);
    let before = w.state().shown_view().unwrap().0;
    show(&mut w, 2);
    let from = area_of(&w, 1).center();
    let to = area_of(&w, 2).center() + vec2(0.0, 20.0);
    let by = to - from;
    assert!(area_of(&w, 1).contains(from) && area_of(&w, 2).contains(to), "the drag leaves the tile of the window behind");
    middle_drag(&mut w, from, to);
    assert_eq!(active(&w), 2, "the middle press does not make its window active");
    assert!(same_view(&view_entry(&w, 2), &front_entry), "the window in front keeps its view");
    assert_eq!(tiles(&w), places, "the place of each window stays");
    assert_eq!(w.state().session().history().unwrap().undo_len(), steps, "no step of the drawing");
    show(&mut w, 1);
    let after = w.state().shown_view().unwrap().0;
    let expected = (-f64::from(by.x) / 96.0, f64::from(by.y) / 96.0);
    let moved = (after.center.0 - before.center.0, after.center.1 - before.center.1);
    assert!(close(moved, expected, 0.15), "the window behind followed the middle drag: {moved:?}, expected {expected:?}");
}

/// The wheel and Ctrl with the wheel turn a master's window behind its drawing, and leave the drawing's window as it was.
#[test]
fn a_master_window_behind_its_drawing_turns_with_the_wheel() {
    let mut w = drawing_window(SIZE);
    let master = a_box(&mut w);
    edit_master(&mut w, master);
    arrange(&mut w);
    show(&mut w, 1);
    assert_eq!(active(&w), 1, "the drawing is in front of its master");
    let views: Vec<u64> = tiles(&w).into_iter().map(|(view, _)| view).collect();
    assert!(views.contains(&1) && views.contains(&2), "the drawing and its master have tiles: {views:?}");
    let at = area_of(&w, 2).center() + vec2(30.0, 20.0);
    let drawing_entry = view_entry(&w, 1);
    show(&mut w, 2);
    let point_before = w.state().page_point_at(at).unwrap_or_else(|| panic!("the pointer is over the master's page"));
    let zoom_before = zoom_of(&w, 2);
    show(&mut w, 1);
    wheel(&mut w, at, vec2(0.0, 1.0), MouseWheelUnit::Line, ctrl(), MouseWheelSource::Unknown);
    assert_eq!(active(&w), 1, "the drawing stays in front");
    assert!(same_view(&view_entry(&w, 1), &drawing_entry), "the drawing keeps its view");
    let zoom_after = zoom_of(&w, 2);
    assert!(zoom_after > zoom_before + 1.0, "the master's window zoomed: {zoom_before} -> {zoom_after}");
    show(&mut w, 2);
    let shown = w.state().shown_view().unwrap().0;
    assert!(
        (shown.zoom * 100.0 - zoom_after).abs() < 0.11,
        "the master's view came to the front as it was given: {}% for {zoom_after}%",
        shown.zoom * 100.0
    );
    let after = w.state().page_point_at(at).unwrap_or_else(|| panic!("the pointer is still over the master's page"));
    assert!(close(point_before, after, 0.01), "about the pointer: {point_before:?} then {after:?}");
}

/// A floating pane over the tile keeps the wheel, while the wheel clear of it still turns the window behind.
#[test]
fn a_floating_pane_over_the_tile_keeps_the_wheel() {
    let mut w = two_views();
    run_command(&mut w, "window.zoomWithWheel", json!({"on": true}));
    let area = area_of(&w, 1);
    let x = f64::from(area.left() + 25.0);
    let y = f64::from(area.top() + 25.0);
    run_command(&mut w, "window.paneFloat", json!({"pane": "size_position", "floating": true, "x": x, "y": y, "width": 180.0, "height": 220.0}));
    let pane = w.state().element("pane.size_position").unwrap_or_else(|| panic!("the floating pane is drawn")).rect;
    let covered = pos2(pane.left() + 40.0, pane.top() + 40.0);
    assert!(area.contains(covered), "the pane stands over the tile of the window behind: {pane:?} in {area:?}");
    let zoom1 = zoom_of(&w, 1);
    let zoom2 = zoom_of(&w, 2);
    wheel(&mut w, covered, vec2(0.0, 1.0), MouseWheelUnit::Line, Modifiers::NONE, MouseWheelSource::Wheel);
    assert_eq!((zoom_of(&w, 1), zoom_of(&w, 2), active(&w)), (zoom1, zoom2, 2), "the pane keeps the wheel");
    let free = pos2(area.right() - 25.0, area.bottom() - 25.0);
    assert!(area.contains(free) && !pane.contains(free), "the point is clear of the pane");
    wheel(&mut w, free, vec2(0.0, 1.0), MouseWheelUnit::Line, Modifiers::NONE, MouseWheelSource::Wheel);
    assert!(zoom_of(&w, 1) > zoom1 + 1.0, "the wheel clear of the pane still zooms the window behind: {zoom1} -> {}", zoom_of(&w, 1));
    assert_eq!((zoom_of(&w, 2), active(&w)), (zoom2, 2), "the window in front stays as it was");
}

/// An open text box in the window in front stays open and its text is not sent when the wheel turns the window behind.
#[test]
fn an_open_text_box_in_front_stays_open_and_its_text_is_not_sent() {
    let mut w = two_views();
    let made = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0})).unwrap();
    w.rest();
    let shape = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    run_command(&mut w, "window.editText", json!({"id": shape}));
    type_text(&mut w, "abc");
    assert_eq!(state(&w)["editingText"], json!(true), "the text box is open");
    let page = w.state().session().document().unwrap().pages.get(0).unwrap().id;
    let text = |w: &Window| text_view(w.state().session().document().unwrap(), page, shape).map(|view| view.chars);
    let text_before = text(&w);
    let steps = w.state().session().history().unwrap().undo_len();
    let front_entry = view_entry(&w, 2);
    let zoom_before = zoom_of(&w, 1);
    let at = area_of(&w, 1).center();
    wheel(&mut w, at, vec2(0.0, 1.0), MouseWheelUnit::Line, ctrl(), MouseWheelSource::Unknown);
    assert_eq!(active(&w), 2, "the window in front stays in front");
    assert_eq!(state(&w)["editingText"], json!(true), "the text box stays open");
    assert_eq!(w.state().session().history().unwrap().undo_len(), steps, "the text is not sent as a step");
    assert_eq!(text(&w), text_before, "the text does not change");
    assert_ne!(text(&w), Some("abc".to_owned()), "the typed text is not sent");
    assert!(same_view(&view_entry(&w, 2), &front_entry), "the window in front keeps its view");
    assert!(zoom_of(&w, 1) > zoom_before + 1.0, "the wheel still turns the window behind: {zoom_before} -> {}", zoom_of(&w, 1));
}

/// With one window alone the wheel, Ctrl with the wheel, a pinch and a middle drag still scroll and zoom it as before.
#[test]
fn one_window_alone_still_scrolls_and_zooms() {
    let mut w = drawing_window(SIZE);
    run_command(&mut w, "view.zoom", json!({"percent": 100.0}));
    let area = w.state().element("canvas").unwrap_or_else(|| panic!("the drawing area is drawn")).rect;
    let at = area.center() + vec2(45.0, -30.0);
    let before = w.state().shown_view().unwrap().0.center;
    wheel(&mut w, area.center(), vec2(0.0, -60.0), MouseWheelUnit::Point, Modifiers::NONE, MouseWheelSource::Unknown);
    let scrolled = w.state().shown_view().unwrap().0.center;
    assert!((scrolled.1 - before.1).abs() > 0.05, "the wheel scrolls the single window: {before:?} -> {scrolled:?}");
    let zoom_before = w.state().zoom();
    wheel(&mut w, at, vec2(0.0, 1.0), MouseWheelUnit::Line, ctrl(), MouseWheelSource::Unknown);
    assert!(w.state().zoom() > zoom_before + 0.01, "Ctrl with the wheel zooms the single window");
    let zoom_before = w.state().zoom();
    for _ in 0..3 {
        move_to(&mut w, at);
    }
    w.input_mut().events.push(Event::Zoom(1.1));
    w.step();
    w.rest();
    assert!((w.state().zoom() - zoom_before * 1.1).abs() < 0.01, "a pinch glides the single window");
    let from = area.center();
    let centre_before = w.state().shown_view().unwrap().0.center;
    middle_drag(&mut w, from, from + vec2(-80.0, 40.0));
    let centre_after = w.state().shown_view().unwrap().0.center;
    assert!(centre_after.0 > centre_before.0 && centre_after.1 > centre_before.1, "the middle button pans the single window");
}
