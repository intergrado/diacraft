//! Panes in windows of their own outside the program's window (`inner_window/outside.rs`): sent out by the command, by the menu and by the title let go beyond the edge, moved by
//! the system, brought back, and what becomes of them when a screen, the program or a dialog comes in between. A pretended desktop stands for the system's.

#[cfg(not(target_arch = "wasm32"))]
mod covered;

use std::cell::Cell;
use std::rc::Rc;

use egui::{Event, Key, Modifiers, Pos2, Rect, Vec2, ViewportCommand, ViewportEvent, ViewportId, pos2, vec2};
use serde_json::{Value, json};

use diacraft_ui_egui::canvas::grid::RULER_THICKNESS;
use diacraft_ui_egui::prefs_host::{LocaleSource, MemoryHost, Profile, WindowPrefs};
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::{DiacraftApp, Pane, Stage};

use crate::edit::text::editing::{at, drag_tile_to, edit_window, edit_window_on, edit_window_with, key, shape_ids};
use crate::panes::external_data::{drawing, parts};
use crate::support::pretended_desktop::{Desktop, program};
use crate::support::{Rest, Window, button, click, commands, drag, move_to, run_command};

/// The program's window lies here on the first of the two screens.
const HOME: Pos2 = pos2(100.0, 50.0);
pub(super) const PANE: &str = "size_position";

fn window_on_a_desktop() -> (Window, Desktop) {
    let mut w = edit_window([1280.0, 900.0]);
    let desktop = Desktop::under(&mut w, Some(HOME));
    w.state_mut().pretend_screens(&two_screens());
    w.rest();
    (w, desktop)
}

pub(super) fn two_screens() -> [Rect; 2] {
    let size = vec2(1920.0, 1080.0);
    [Rect::from_min_size(Pos2::ZERO, size), Rect::from_min_size(pos2(1920.0, 0.0), size)]
}

fn docked(w: &Window) -> Value {
    w.state().window_state()["panes"].clone()
}

fn floating(w: &Window) -> Value {
    w.state().window_state()["paneFloating"].clone()
}

fn element(w: &Window, name: &str) -> diacraft_ui_egui::Element {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).clone()
}

fn drawn(w: &Window, name: &str) -> bool {
    w.state().element(name).is_some()
}

/// Sends the pane out with its corner at (x, y), points from the corner of the program's window.
fn send_out(w: &mut Window, x: f32, y: f32) {
    run_command(w, "window.paneFloat", json!({"pane": PANE, "outside": true, "x": x, "y": y, "width": 300.0, "height": 400.0}));
}

/// Fails unless the window of the pane is at `wanted` on the desktop, but for what a sum of parts of points leaves over.
#[track_caller]
fn stands_at(desktop: &Desktop, wanted: Rect) {
    let rect = desktop.rect(PANE);
    assert!((rect.min - wanted.min).length() < 0.05 && (rect.max - wanted.max).length() < 0.05, "{rect:?}, not {wanted:?}");
}

/// Whether the pane is in a window of its own, by the window state and by the desktop, which have to agree.
fn is_outside(w: &Window, desktop: &Desktop) -> bool {
    let said = floating(w)[0]["outside"] == json!(true);
    assert_eq!(said, desktop.shows(w, PANE), "the window state and the desktop agree: {}", floating(w));
    said
}

#[test]
fn a_pane_goes_out_and_comes_back_by_the_command() {
    let (mut w, desktop) = window_on_a_desktop();
    run_command(&mut w, "window.paneFloat", json!({"pane": PANE, "x": 300.0, "y": 200.0, "width": 320.0, "height": 380.0}));
    let inside = floating(&w);
    assert!(!is_outside(&w, &desktop) && element(&w, "pane.size_position").window.is_none());
    send_out(&mut w, 1400.0, 40.0);
    assert_eq!(floating(&w), json!([{"pane": PANE, "outside": true, "x": 1400.0, "y": 40.0, "width": 300.0, "height": 400.0}]));
    assert_eq!(desktop.rect(PANE), Rect::from_min_size(pos2(1500.0, 90.0), vec2(300.0, 400.0)), "beside the program's window");
    assert_eq!(desktop.title(PANE), "Size & Position - DiaCraft", "a screen reader names it");
    assert_eq!(desktop.owner(PANE), Some(ViewportId::ROOT), "it belongs to the program's window");
    assert!(!desktop.minimizes_alone(PANE), "nothing would bring it back");
    assert!(is_outside(&w, &desktop) && w.state().pane_open(Pane::SizePosition));
    // The same pane with the same names, in the points of its own window.
    for name in ["pane.size_position", "pane.size_position.title", "pane.size_position.menu", "pane.size_position.close", "pane.size.width"] {
        assert_eq!(element(&w, name).window, Some(PANE), "{name}");
    }
    assert_eq!(element(&w, "pane.size_position").rect, Rect::from_min_size(Pos2::ZERO, vec2(300.0, 400.0)));
    assert!(element(&w, "canvas").window.is_none() && docked(&w) == json!([]));
    // Named again it moves, and stays outside.
    run_command(&mut w, "window.paneFloat", json!({"pane": PANE, "floating": true, "x": -90.0}));
    assert_eq!(desktop.rect(PANE).min, pos2(10.0, 90.0), "what is left out stays");
    run_command(&mut w, "window.paneFloat", json!({"pane": PANE, "outside": false}));
    assert_eq!(floating(&w), inside, "back where it floated inside");
    assert!(!is_outside(&w, &desktop));
    // Sent out again, it stands where it stood outside; docked, it leaves no window behind.
    run_command(&mut w, "window.paneFloat", json!({"pane": PANE, "outside": true}));
    assert_eq!(desktop.rect(PANE), Rect::from_min_size(pos2(10.0, 90.0), vec2(300.0, 400.0)));
    run_command(&mut w, "window.paneFloat", json!({"pane": PANE}));
    assert!(docked(&w) == json!([[PANE]]) && !desktop.shows(&w, PANE));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_pane_sent_out_with_no_place_finds_room_beside_the_program() {
    let (mut w, desktop) = window_on_a_desktop();
    run_command(&mut w, "window.paneFloat", json!({"pane": PANE, "outside": true, "width": 300.0, "height": 400.0}));
    assert_eq!(desktop.rect(PANE).min, pos2(1392.0, 50.0), "at the right of the program's window");
}

#[test]
fn a_title_let_go_beyond_the_edge_takes_a_floating_pane_out() {
    let (mut w, desktop) = window_on_a_desktop();
    run_command(&mut w, "window.paneFloat", json!({"pane": PANE, "x": 300.0, "y": 120.0, "width": 320.0, "height": 400.0}));
    let title = element(&w, "pane.size_position.title").rect.center();
    let to = pos2(1500.0, 300.0);
    for _ in 0..3 {
        move_to(&mut w, title);
    }
    button(&mut w, title, true);
    for step in 1..=5 {
        move_to(&mut w, title + (to - title) * (step as f32 / 5.0));
    }
    assert!(!is_outside(&w, &desktop), "while it is held it stays at the edge");
    assert!(w.ctx.content_rect().contains_rect(element(&w, "pane.size_position").rect));
    button(&mut w, to, false);
    w.rest();
    assert!(is_outside(&w, &desktop));
    let hold = title - pos2(300.0, 120.0);
    // Where it was let go, at the size it had.
    stands_at(&desktop, Rect::from_min_size(HOME + (to - hold).to_vec2(), vec2(320.0, 400.0)));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_title_let_go_beyond_the_edge_takes_a_docked_pane_out() {
    let (mut w, desktop) = window_on_a_desktop();
    run_command(&mut w, "window.pane", json!({"pane": PANE, "shown": true}));
    // As high as it was docked, and not as its rows.
    run_command(&mut w, "window.paneAutoFit", json!({"pane": PANE, "on": false}));
    let dock = element(&w, "pane.size_position").rect;
    let title = element(&w, "pane.size_position.title").rect.center();
    drag(&mut w, title, vec2(400.0, 100.0));
    w.rest();
    assert!(is_outside(&w, &desktop) && docked(&w) == json!([]));
    stands_at(&desktop, Rect::from_min_size(HOME + (dock.min + vec2(400.0, 100.0)).to_vec2(), dock.size()));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_pane_let_go_outside_docks_again_at_its_home() {
    let (mut w, desktop) = window_on_a_desktop();
    run_command(&mut w, "window.paneDock", json!({"pane": PANE, "side": "right"}));
    let canvas = element(&w, "canvas").rect;
    let top = pos2(canvas.center().x, canvas.top() - RULER_THICKNESS + 10.0);
    let title = element(&w, "pane.size_position.title").rect.center();
    for _ in 0..3 {
        move_to(&mut w, title);
    }
    button(&mut w, title, true);
    for step in 1..=5 {
        move_to(&mut w, title + (top - title) * (step as f32 / 5.0));
    }
    assert_eq!(w.state().window_state()["paneDocks"]["top"]["panes"], json!([[PANE]]));

    let outside = pos2(top.x, w.ctx.content_rect().top() - 20.0);
    move_to(&mut w, outside);
    button(&mut w, outside, false);
    w.rest();
    assert!(is_outside(&w, &desktop));
    desktop.click_on(&mut w, PANE, "pane.size_position.menu");
    desktop.click_on(&mut w, PANE, "pane.menu.dock");
    assert!(!desktop.shows(&w, PANE) && floating(&w) == json!([]));
    assert_eq!(w.state().window_state()["paneDocks"]["right"]["panes"], json!([[PANE]]));
}

#[test]
fn a_pane_dragged_back_over_the_window_floats_there() {
    let (mut w, desktop) = window_on_a_desktop();
    send_out(&mut w, 1400.0, 40.0);
    desktop.asked(PANE);
    desktop.take_title(&mut w, PANE);
    assert!(desktop.asked(PANE).contains(&ViewportCommand::StartDrag), "the system moves the window");
    // On the way over the program's window it stays a window of the desktop, for the button is down and the system says nothing of the pointer.
    desktop.carry(&mut w, PANE, pos2(500.0, 300.0));
    desktop.carry(&mut w, PANE, pos2(520.0, 310.0));
    assert!(is_outside(&w, &desktop));
    desktop.input(&mut w, PANE, Event::PointerMoved(pos2(60.0, 14.0)));
    w.rest();
    assert!(!is_outside(&w, &desktop));
    assert_eq!(floating(&w), json!([{"pane": PANE, "x": 420.0, "y": 260.0, "width": 300.0, "height": 400.0}]));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_pane_moved_beside_the_window_stays_out() {
    let (mut w, desktop) = window_on_a_desktop();
    send_out(&mut w, 1400.0, 40.0);
    desktop.take_title(&mut w, PANE);
    desktop.carry(&mut w, PANE, pos2(2200.0, 300.0));
    desktop.input(&mut w, PANE, Event::PointerMoved(pos2(60.0, 14.0)));
    w.rest();
    assert!(is_outside(&w, &desktop));
    assert_eq!(floating(&w)[0]["x"], json!(2100.0), "the window state follows it to the other screen");
    // The move is over: the pointer over the pane where it covers the program's window brings nothing back.
    desktop.carry(&mut w, PANE, pos2(1200.0, 300.0));
    desktop.input(&mut w, PANE, Event::PointerMoved(pos2(60.0, 200.0)));
    w.rest();
    assert!(is_outside(&w, &desktop));
}

#[test]
fn a_double_click_on_the_title_outside_docks_the_pane() {
    let (mut w, desktop) = window_on_a_desktop();
    send_out(&mut w, 1400.0, 40.0);
    let title = element(&w, "pane.size_position.title").rect.center();
    for _ in 0..3 {
        desktop.input(&mut w, PANE, Event::PointerMoved(title));
    }
    for pressed in [true, false, true, false] {
        desktop.button(&mut w, PANE, title, pressed);
    }
    w.rest();
    assert!(docked(&w) == json!([[PANE]]) && !desktop.shows(&w, PANE));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_menu_sends_a_floating_pane_out_and_brings_it_back() {
    let (mut w, desktop) = window_on_a_desktop();
    run_command(&mut w, "window.pane", json!({"pane": PANE, "shown": true}));
    let menu = element(&w, "pane.size_position.menu").rect.center();
    click(&mut w, menu);
    w.rest();
    assert!(drawn(&w, "pane.menu.float") && !drawn(&w, "pane.menu.outside"), "a docked pane floats first");
    let float = element(&w, "pane.menu.float").rect.center();
    click(&mut w, float);
    w.rest();
    let menu = element(&w, "pane.size_position.menu").rect.center();
    click(&mut w, menu);
    w.rest();
    let out = element(&w, "pane.menu.outside").rect.center();
    click(&mut w, out);
    w.rest();
    assert!(is_outside(&w, &desktop));
    // The menu of the pane outside opens in its own window.
    desktop.click_on(&mut w, PANE, "pane.size_position.menu");
    let row = element(&w, "pane.menu.outside");
    assert!(row.window == Some(PANE) && element(&w, "pane.size_position").rect.contains_rect(row.rect), "{:?}", row.rect);
    desktop.click_on(&mut w, PANE, "pane.menu.outside");
    assert!(!is_outside(&w, &desktop) && floating(&w)[0]["pane"] == PANE);
    assert_eq!(w.state().ui_panics(), 0);
}

/// The menu is longer than the least window: a press on the strip at its end scrolls it, and neither closes it nor reaches the row under the strip.
#[test]
fn a_long_menu_outside_scrolls_by_its_strip() {
    let (mut w, desktop) = window_on_a_desktop();
    run_command(&mut w, "window.paneFloat", json!({"pane": PANE, "outside": true, "x": 1400.0, "y": 40.0, "width": 260.0, "height": 320.0}));
    desktop.click_on(&mut w, PANE, "pane.size_position.menu");
    let whole = |w: &Window, name: &str| w.state().element(name).is_some_and(|row| row.rect.bottom() < 300.0 && row.window == Some(PANE));
    assert!(!whole(&w, "pane.menu.down"), "the menu goes on below");
    desktop.click_on(&mut w, PANE, "menuStrip.down");
    assert!(whole(&w, "pane.menu.down") && is_outside(&w, &desktop));
    // Its strip is no control of the program's window.
    assert_eq!(element(&w, "menuStrip.up").window, Some(PANE));
}

#[test]
fn a_control_outside_shows_its_tip_under_a_pointer_that_rests() {
    let (mut w, desktop) = window_on_a_desktop();
    send_out(&mut w, 1400.0, 40.0);
    let close = element(&w, "pane.size_position.close").rect.center();
    let tip = |desktop: &Desktop| desktop.words(PANE).iter().any(|words| words.contains("Close"));
    desktop.input(&mut w, PANE, Event::PointerMoved(close));
    assert!(!tip(&desktop));
    for _ in 0..120 {
        w.step();
    }
    assert!(tip(&desktop), "{:?}", desktop.words(PANE));
    desktop.input(&mut w, PANE, Event::PointerGone);
    w.step();
    assert!(!tip(&desktop));
}

#[test]
fn a_program_with_one_window_keeps_every_pane_inside() {
    // A browser: egui opens no window there, as in every other test of this suite.
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "window.pane", json!({"pane": PANE, "shown": true}));
    let title = element(&w, "pane.size_position.title").rect.center();
    drag(&mut w, title, vec2(400.0, 100.0));
    w.rest();
    assert!(
        docked(&w) == json!([]) && w.ctx.content_rect().contains_rect(element(&w, "pane.size_position").rect),
        "let go beyond the edge it floats at the edge"
    );
    run_command(&mut w, "window.paneFloat", json!({"pane": PANE, "x": 300.0, "y": 120.0, "width": 320.0, "height": 400.0}));
    let title = element(&w, "pane.size_position.title").rect.center();
    drag(&mut w, title, vec2(1200.0, 0.0));
    w.rest();
    assert!(w.ctx.content_rect().contains_rect(element(&w, "pane.size_position").rect) && floating(&w)[0]["outside"].is_null());
    let menu = element(&w, "pane.size_position.menu").rect.center();
    click(&mut w, menu);
    w.rest();
    assert!(drawn(&w, "pane.menu.dock") && !drawn(&w, "pane.menu.outside"));
    let said = w.state_mut().execute("window.paneFloat", &json!({"pane": PANE, "outside": true})).unwrap_err().to_string();
    assert!(said.contains("one window here"), "{said}");
}

#[test]
fn some_windows_and_some_words_are_refused() {
    let (mut w, desktop) = window_on_a_desktop();
    for (params, words) in [
        (json!({"pane": "help", "outside": true}), "stays docked"),
        (json!({"pane": PANE, "outside": true, "floating": false}), "a docked window stands inside"),
        (json!({"pane": PANE, "outside": "far"}), "outside"),
    ] {
        let said = w.state_mut().execute("window.paneFloat", &params).unwrap_err().to_string();
        assert!(said.contains(words), "{params}: {said}");
    }
    assert_eq!((floating(&w), desktop.opened()), (json!([]), 0));
}

#[test]
fn where_the_system_tells_no_places_a_pane_goes_out_and_is_brought_back_by_its_menu() {
    let mut w = edit_window([1280.0, 900.0]);
    let desktop = Desktop::under(&mut w, None);
    let said = w.state_mut().execute("window.paneFloat", &json!({"pane": "shapes", "outside": true})).unwrap_err().to_string();
    assert!(said.contains("the Shapes window stays in the program's window here"), "no master could be dragged from there: {said}");
    run_command(&mut w, "window.paneFloat", json!({"pane": PANE, "x": 300.0, "y": 120.0, "width": 320.0, "height": 400.0}));
    let title = element(&w, "pane.size_position.title").rect.center();
    drag(&mut w, title, vec2(1200.0, 0.0));
    w.rest();
    assert_eq!(floating(&w), json!([{"pane": PANE, "outside": true, "x": null, "y": null, "width": 320.0, "height": 400.0}]));
    assert!(!desktop.asked(PANE).iter().any(|c| matches!(c, ViewportCommand::OuterPosition(_))), "no place is asked for");
    desktop.take_title(&mut w, PANE);
    assert!(desktop.asked(PANE).contains(&ViewportCommand::StartDrag));
    desktop.carry(&mut w, PANE, pos2(500.0, 300.0));
    desktop.input(&mut w, PANE, Event::PointerMoved(pos2(60.0, 14.0)));
    w.rest();
    assert!(is_outside(&w, &desktop), "nobody says that it is over the program's window");
    desktop.click_on(&mut w, PANE, "pane.size_position.menu");
    desktop.click_on(&mut w, PANE, "pane.menu.outside");
    assert!(!is_outside(&w, &desktop));
}

#[test]
fn a_pane_keeps_its_place_and_size_on_a_screen_of_another_scale() {
    let (mut w, desktop) = window_on_a_desktop();
    desktop.open_at_scale(2.0);
    send_out(&mut w, 1900.0, 40.0);
    assert_eq!(desktop.rect(PANE), Rect::from_min_size(pos2(2000.0, 90.0), vec2(600.0, 800.0)), "in pixels of the desktop");
    assert_eq!(floating(&w), json!([{"pane": PANE, "outside": true, "x": 1900.0, "y": 40.0, "width": 300.0, "height": 400.0}]));
    desktop.take_title(&mut w, PANE);
    desktop.carry(&mut w, PANE, pos2(400.0, 250.0));
    desktop.input(&mut w, PANE, Event::PointerMoved(pos2(60.0, 14.0)));
    w.rest();
    assert_eq!(floating(&w), json!([{"pane": PANE, "x": 300.0, "y": 200.0, "width": 300.0, "height": 400.0}]));
}

#[test]
fn an_edge_outside_is_sized_by_the_system_and_the_size_is_kept() {
    let (mut w, desktop) = window_on_a_desktop();
    send_out(&mut w, 1400.0, 40.0);
    desktop.asked(PANE);
    let corner = pos2(297.0, 397.0);
    for _ in 0..3 {
        desktop.input(&mut w, PANE, Event::PointerMoved(corner));
    }
    desktop.button(&mut w, PANE, corner, true);
    let asked = desktop.asked(PANE);
    assert!(asked.contains(&ViewportCommand::BeginResize(egui::ResizeDirection::SouthEast)), "{asked:?}");
    // Smaller than a menu needs it is never opened.
    run_command(&mut w, "window.paneFloat", json!({"pane": PANE, "outside": true, "width": 50.0, "height": 50.0}));
    assert_eq!(desktop.rect(PANE).size(), vec2(260.0, 320.0));
    run_command(&mut w, "window.paneFloat", json!({"pane": PANE, "outside": true, "width": 1.0e9, "height": 1.0e9}));
    assert_eq!(desktop.rect(PANE).size(), Vec2::splat(2400.0));
}

#[test]
fn a_pane_whose_screen_is_gone_comes_back() {
    let (mut w, desktop) = window_on_a_desktop();
    send_out(&mut w, 2200.0, 40.0);
    assert!(is_outside(&w, &desktop));
    w.state_mut().pretend_screens(&two_screens()[..1]);
    w.rest();
    assert!(!is_outside(&w, &desktop) && w.state().pane_open(Pane::SizePosition));
    assert!(w.ctx.content_rect().contains_rect(element(&w, "pane.size_position").rect));
    // The same for one that was closed out there and opens again.
    w.state_mut().pretend_screens(&two_screens());
    send_out(&mut w, 2200.0, 40.0);
    run_command(&mut w, "window.pane", json!({"pane": PANE, "shown": false}));
    w.state_mut().pretend_screens(&two_screens()[..1]);
    w.rest();
    run_command(&mut w, "window.pane", json!({"pane": PANE, "shown": true}));
    assert!(!is_outside(&w, &desktop) && floating(&w)[0]["pane"] == PANE);
    // With the first screen alone the pane goes out again where that screen shows it.
    run_command(&mut w, "window.paneFloat", json!({"pane": PANE, "outside": true}));
    assert!(is_outside(&w, &desktop));
    let first = two_screens()[0];
    let rect = desktop.rect(PANE);
    assert!(first.contains_rect(rect), "{rect:?} is not on {first:?}");
}

#[test]
fn the_desktops_close_closes_the_pane_and_not_the_program() {
    let (mut w, desktop) = window_on_a_desktop();
    send_out(&mut w, 1400.0, 40.0);
    desktop.close(&mut w, PANE);
    assert!(!w.state().pane_open(Pane::SizePosition) && !desktop.shows(&w, PANE));
    assert!(!w.state().quit_requested() && !commands(&w).contains(&ViewportCommand::Close));
    run_command(&mut w, "window.pane", json!({"pane": PANE, "shown": true}));
    assert_eq!(desktop.rect(PANE), Rect::from_min_size(pos2(1500.0, 90.0), vec2(300.0, 400.0)), "opened again it stands where it stood");
    assert!(is_outside(&w, &desktop));
}

#[test]
fn cancel_keeps_the_shapes_window_outside_when_both_are_asked_to_close() {
    let (mut w, desktop) = window_on_a_desktop();
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    let stood = send_shapes_out(&mut w, &desktop);

    cancel_the_programs_close(&mut w, &desktop, "shapes");
    assert!(desktop.shows(&w, "shapes"), "Cancel keeps the Shapes window outside");
    assert_eq!(desktop.rect("shapes"), stood);
    assert_eq!(w.state().window_state()["shapesCollapsed"], json!(false));
}

#[test]
fn cancel_keeps_the_pane_outside_when_both_are_asked_to_close() {
    let (mut w, desktop) = window_on_a_desktop();
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    send_out(&mut w, 1400.0, 40.0);
    assert!(is_outside(&w, &desktop));
    let stood = desktop.rect(PANE);

    cancel_the_programs_close(&mut w, &desktop, PANE);
    assert!(is_outside(&w, &desktop), "Cancel keeps Size & Position outside");
    assert_eq!(desktop.rect(PANE), stood);
}

#[test]
fn a_close_of_both_windows_keeps_the_shapes_window_outside_for_the_next_start() {
    let host = std::sync::Arc::new(MemoryHost::default());
    let screens = two_screens();
    let (mut w, desktop) = start(&host, &screens);
    let stood = send_shapes_out(&mut w, &desktop);

    desktop.close_with_program(&mut w, "shapes");
    assert!(!commands(&w).contains(&ViewportCommand::CancelClose));
    assert!(!w.state().prompt_open());
    close(w);

    let (w, desktop) = start(&host, &screens);
    assert!(desktop.shows(&w, "shapes"), "the settings keep the Shapes window outside");
    assert_eq!(desktop.rect("shapes"), stood);
    assert_eq!(w.state().window_state()["shapesCollapsed"], json!(false));
}

fn send_shapes_out(w: &mut Window, desktop: &Desktop) -> Rect {
    run_command(w, "window.paneFloat", json!({"pane": "shapes", "outside": true, "x": 1400.0, "y": 40.0, "width": 300.0, "height": 640.0}));
    assert!(desktop.shows(w, "shapes"));
    desktop.rect("shapes")
}

fn cancel_the_programs_close(w: &mut Window, desktop: &Desktop, pane: &str) {
    desktop.close_with_program(w, pane);
    assert!(commands(w).contains(&ViewportCommand::CancelClose), "the program asks first");
    assert!(w.state().prompt_open());
    w.rest();
    let cancel = element(w, "prompt.cancel").rect.center();
    click(w, cancel);
    assert!(!commands(w).contains(&ViewportCommand::Close), "Cancel keeps the program's window open");
    w.rest();
    assert!(!w.state().prompt_open());
}

#[test]
fn the_question_about_unsaved_changes_is_the_programs() {
    let (mut w, desktop) = window_on_a_desktop();
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    send_out(&mut w, 1400.0, 40.0);
    program(&mut w, |info| info.events.push(ViewportEvent::Close));
    w.step();
    assert!(commands(&w).contains(&ViewportCommand::CancelClose), "the program asks first");
    assert!(w.state().is_modal_open() && is_outside(&w, &desktop), "the pane beside it stays");
}

#[test]
fn a_dialog_takes_away_a_pane_that_stands_over_the_program_and_gives_it_back() {
    let (mut w, desktop) = window_on_a_desktop();
    send_out(&mut w, 400.0, 200.0);
    let stood = desktop.rect(PANE);
    run_command(&mut w, "window.pageSetup", json!({"tab": "Page Size"}));
    assert!(!desktop.shows(&w, PANE) && !drawn(&w, "pane.size_position"), "it could hide the dialog");
    assert_eq!(floating(&w)[0]["outside"], json!(true), "it is out all the same");
    crate::edit::text::editing::key(&mut w, egui::Key::Escape, egui::Modifiers::NONE);
    assert!(!w.state().is_modal_open() && is_outside(&w, &desktop));
    assert_eq!(desktop.rect(PANE), stood);
}

#[test]
fn a_dialog_ends_a_move_of_the_pane_it_takes_away() {
    let (mut w, desktop) = window_on_a_desktop();
    send_out(&mut w, 1400.0, 40.0);
    desktop.take_title(&mut w, PANE);
    desktop.carry(&mut w, PANE, pos2(500.0, 300.0));
    run_command(&mut w, "window.pageSetup", json!({"tab": "Page Size"}));
    assert!(!desktop.shows(&w, PANE));
    crate::edit::text::editing::key(&mut w, egui::Key::Escape, egui::Modifiers::NONE);
    assert!(is_outside(&w, &desktop));
    assert_eq!(desktop.rect(PANE).min, pos2(500.0, 300.0), "it opens again where the move had brought it");
    desktop.input(&mut w, PANE, Event::PointerMoved(pos2(60.0, 200.0)));
    w.rest();
    assert!(is_outside(&w, &desktop), "the drag is over: a pointer over the pane brings it nowhere");
}

#[test]
fn a_pane_beside_the_program_stays_under_a_cover_while_a_dialog_is_open() {
    let (mut w, desktop) = window_on_a_desktop();
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    send_out(&mut w, 1400.0, 40.0);
    run_command(&mut w, "window.pageSetup", json!({"tab": "Page Size"}));
    assert!(is_outside(&w, &desktop));
    let close = element(&w, "pane.size_position.close").rect.center();
    for _ in 0..3 {
        desktop.input(&mut w, PANE, Event::PointerMoved(close));
    }
    desktop.button(&mut w, PANE, close, true);
    desktop.button(&mut w, PANE, close, false);
    assert!(commands(&w).contains(&ViewportCommand::Focus), "a press shows the dialog");
    w.rest();
    assert!(w.state().pane_open(Pane::SizePosition) && w.state().is_modal_open(), "and does nothing else");
}

#[test]
fn the_file_view_and_a_minimized_program_take_the_pane_along() {
    let (mut w, desktop) = window_on_a_desktop();
    send_out(&mut w, 1400.0, 40.0);
    let stood = desktop.rect(PANE);
    run_command(&mut w, "window.backstage", json!({"page": "Info"}));
    assert!(!desktop.shows(&w, PANE));
    run_command(&mut w, "window.backstage", json!({"page": "close"}));
    assert!(is_outside(&w, &desktop) && desktop.rect(PANE) == stood);
    program(&mut w, |info| info.minimized = Some(true));
    w.rest();
    assert!(!desktop.shows(&w, PANE));
    program(&mut w, |info| info.minimized = Some(false));
    w.rest();
    assert!(is_outside(&w, &desktop) && desktop.rect(PANE) == stood);
}

#[test]
fn a_window_the_system_does_not_open_leaves_the_pane_inside() {
    let (mut w, desktop) = window_on_a_desktop();
    desktop.refuse(true);
    send_out(&mut w, 1400.0, 40.0);
    assert!(!is_outside(&w, &desktop) && floating(&w)[0]["pane"] == PANE);
    let notice = w.state().notice().unwrap_or_default().to_owned();
    assert!(notice.contains("The system opened no window for Size & Position"), "{notice}");
    assert!(w.ctx.content_rect().contains_rect(element(&w, "pane.size_position").rect));
}

#[test]
fn a_panic_in_a_pane_outside_leaves_the_program_and_the_pane_working() {
    let once = Rc::new(Cell::new(false));
    let panics = Rc::clone(&once);
    let mut w = edit_window_with([1280.0, 900.0], |app| {
        app.with_probe(move |stage| {
            if matches!(stage, Stage::Panel("pane_window")) && panics.take() {
                panic!("a panic in the pane's window");
            }
        })
    });
    let desktop = Desktop::under(&mut w, Some(HOME));
    send_out(&mut w, 1400.0, 40.0);
    once.set(true);
    w.step();
    assert_eq!(w.state().ui_panics(), 1);
    assert!(drawn(&w, "canvas"), "the frame of the program went on");
    assert_eq!(w.ctx.viewport_id(), ViewportId::ROOT);
    w.rest();
    assert_eq!(w.state().ui_panics(), 1);
    assert!(is_outside(&w, &desktop) && drawn(&w, "pane.size.width"));
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    assert_eq!(shape_ids(&w).len(), 1);
}

#[test]
fn a_pane_outside_covers_nothing_of_the_drawing() {
    let (mut w, desktop) = window_on_a_desktop();
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    // Its place inside lies over a blank spot of the page, and outside it stands far away.
    let blank = at(&w, 6.5, 4.0);
    run_command(&mut w, "window.paneFloat", json!({"pane": PANE, "x": blank.x - 100.0, "y": blank.y - 200.0, "width": 300.0, "height": 400.0}));
    send_out(&mut w, 1400.0, 40.0);
    assert!(is_outside(&w, &desktop));
    click(&mut w, blank);
    w.rest();
    assert_eq!(w.state().window_state()["selection"], json!([]), "the click reached the page");
    drag_tile_to(&mut w, "Rectangle", 6.5, 4.0);
    assert_eq!(shape_ids(&w).len(), 2, "and so does a master");
}

#[test]
fn nothing_is_asked_of_the_system_while_no_pane_is_out() {
    let (mut w, desktop) = window_on_a_desktop();
    run_command(&mut w, "window.paneFloat", json!({"pane": PANE}));
    for _ in 0..10 {
        w.step();
    }
    assert_eq!(desktop.opened(), 0);
    // With one out, a still program comes to rest: `rest` fails on a window that asks for frames for ever.
    send_out(&mut w, 1400.0, 40.0);
    desktop.asked(PANE);
    for _ in 0..10 {
        w.step();
    }
    let asked = desktop.asked(PANE);
    assert!(asked.is_empty(), "a still pane asks the system for nothing: {asked:?}");
    w.rest();
}

#[test]
fn a_pane_outside_is_as_high_as_its_rows_until_a_person_sizes_it() {
    let (mut w, desktop) = window_on_a_desktop();
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    run_command(&mut w, "window.paneFloat", json!({"pane": PANE, "outside": true, "x": 1400.0, "y": 40.0}));
    let fitted = desktop.rect(PANE).height();
    let last = element(&w, "pane.size_position").rect.bottom();
    assert!(fitted >= 320.0 && (last - fitted).abs() < 1.0, "{fitted}");
    // The bottom edge, held and moved by the system.
    let edge = pos2(150.0, fitted - 2.0);
    for _ in 0..3 {
        desktop.input(&mut w, PANE, Event::PointerMoved(edge));
    }
    desktop.button(&mut w, PANE, edge, true);
    desktop.size(&mut w, PANE, vec2(desktop.rect(PANE).width(), fitted + 90.0));
    w.rest();
    assert_eq!(desktop.rect(PANE).height(), fitted + 90.0, "the height is the person's");
    run_command(&mut w, "window.paneAutoFit", json!({"pane": PANE, "on": true}));
    assert!((desktop.rect(PANE).height() - fitted).abs() < 1.0, "turned on again it follows the rows");
}

/// A start of the program on the desktop, with the settings of `host`.
pub(super) fn start(host: &std::sync::Arc<MemoryHost>, screens: &[Rect]) -> (Window, Desktop) {
    start_on(host, screens, |_| {})
}

/// As [`start`], after `set` has made the desktop act as the test wants before the program's window opens.
fn start_on(host: &std::sync::Arc<MemoryHost>, screens: &[Rect], set: impl FnOnce(&Desktop)) -> (Window, Desktop) {
    start_as(host, screens, |app| app, set)
}

/// As [`start_on`], with the program as `made` leaves it.
pub(super) fn start_as(
    host: &std::sync::Arc<MemoryHost>,
    screens: &[Rect],
    made: impl FnOnce(DiacraftApp) -> DiacraftApp,
    set: impl FnOnce(&Desktop),
) -> (Window, Desktop) {
    let profile = Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None)).0;
    let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_inline_pictures(bundled_drawer()).with_prefs(profile);
    let (mut w, desktop) = Desktop::with_window_on(made(app), [1280.0, 900.0], HOME, set);
    w.state_mut().pretend_screens(screens);
    w.rest();
    (w, desktop)
}

/// Closes the program: what waits to be saved is saved.
pub(super) fn close(mut w: Window) {
    w.rest();
    w.state_mut().prefs_mut().expect("the window has its settings").flush().unwrap();
}

#[test]
fn the_next_start_has_the_pane_outside_where_it_stood() {
    let host = std::sync::Arc::new(MemoryHost::default());
    let at_the_left = Rect::from_min_size(pos2(-1920.0, 0.0), vec2(1920.0, 1080.0));
    let three = [at_the_left, two_screens()[0], two_screens()[1]];
    // Half over the edge of the program's window, wholly outside it on the screen at the right and above its top, and on the screen at the left, where a place is less than 0.
    for (x, y) in [(1150.0, 300.0), (2200.0, -30.0), (-500.0, 120.0)] {
        let (mut w, desktop) = start(&host, &three);
        send_out(&mut w, x, y);
        let stood = desktop.rect(PANE);
        stands_at(&desktop, Rect::from_min_size(HOME + vec2(x, y), vec2(300.0, 400.0)));
        close(w);
        let text = host.config_text().expect("the arrangement is saved");
        assert!(text.contains("[interface.docks.panes.size_position.outside]"), "{text}");
        let (w, desktop) = start(&host, &three);
        assert!(is_outside(&w, &desktop), "at {x}, {y}");
        stands_at(&desktop, stood);
        close(w);
    }
    // The screen at the left is not there any more: the pane, last at -400 on the desktop, floats in the program's window.
    let (w, desktop) = start(&host, &two_screens());
    assert!(!is_outside(&w, &desktop) && floating(&w)[0]["pane"] == PANE);
}

#[test]
fn five_starts_on_a_desktop_that_rounds_lower_keep_the_first_place() {
    let host = std::sync::Arc::new(MemoryHost::default());
    let screens = two_screens();
    let (mut w, desktop) = start_on(&host, &screens, |desktop| desktop.rounds_lower_by(1.0));
    send_out(&mut w, 1400.0, 40.0);
    let first = floating(&w);
    stands_at(&desktop, Rect::from_min_size(pos2(1500.0, 91.0), vec2(300.0, 400.0)));
    close(w);
    for start_no in 2..=5 {
        let (w, desktop) = start_on(&host, &screens, |desktop| desktop.rounds_lower_by(1.0));
        assert!(is_outside(&w, &desktop), "start {start_no}");
        assert_eq!(floating(&w), first, "start {start_no} keeps the first place, not one more dot lower");
        stands_at(&desktop, Rect::from_min_size(pos2(1500.0, 91.0), vec2(300.0, 400.0)));
        close(w);
    }
}

#[test]
fn a_pane_moved_by_one_dot_by_hand_keeps_the_new_place() {
    let host = std::sync::Arc::new(MemoryHost::default());
    let screens = two_screens();
    let (mut w, desktop) = start_on(&host, &screens, |desktop| desktop.rounds_lower_by(1.0));
    send_out(&mut w, 1400.0, 40.0);
    assert_eq!(floating(&w)[0]["y"], json!(40.0), "the rounding desktop does not move the kept place");
    let corner = desktop.rect(PANE).min;
    desktop.carry(&mut w, PANE, corner + vec2(0.0, 1.0));
    w.rest();
    assert_eq!(desktop.rect(PANE).min, corner + vec2(0.0, 1.0));
    assert_eq!(floating(&w)[0]["y"], json!(42.0), "the place the hand moved it to is kept");
}

/// Catches a drag that is taken for ended by the first word of the pointer, before the system has moved the window: the corner it was told is not the one it has.
#[test]
fn a_pane_that_the_desktop_put_one_dot_lower_is_dragged_as_any_other() {
    // Beside the program's window: dragged over it and let go, it floats there.
    let (mut w, desktop) = window_on_a_desktop();
    desktop.rounds_lower_by(1.0);
    send_out(&mut w, 1400.0, 40.0);
    assert_eq!(desktop.rect(PANE).min, pos2(1500.0, 91.0), "the fixture: one dot lower than it was told");
    desktop.take_title(&mut w, PANE);
    desktop.carry(&mut w, PANE, pos2(520.0, 310.0));
    assert!(is_outside(&w, &desktop), "while it is held");
    desktop.input(&mut w, PANE, Event::PointerMoved(pos2(60.0, 14.0)));
    w.rest();
    assert!(!is_outside(&w, &desktop), "let go over the program's window");
    assert_eq!(floating(&w), json!([{"pane": PANE, "x": 420.0, "y": 260.0, "width": 300.0, "height": 400.0}]));
    // Over the program's window: it goes with the pointer to the other screen, and is not taken in where it was taken hold of.
    let (mut w, desktop) = window_on_a_desktop();
    desktop.rounds_lower_by(1.0);
    send_out(&mut w, 400.0, 200.0);
    desktop.take_title(&mut w, PANE);
    assert!(is_outside(&w, &desktop), "it has not moved yet");
    desktop.carry(&mut w, PANE, pos2(2200.0, 300.0));
    desktop.input(&mut w, PANE, Event::PointerMoved(pos2(60.0, 14.0)));
    w.rest();
    assert!(is_outside(&w, &desktop));
    assert_eq!(floating(&w)[0]["x"], json!(2100.0));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_pane_the_desktop_puts_elsewhere_is_kept_there() {
    let host = std::sync::Arc::new(MemoryHost::default());
    let screens = two_screens();
    let away = pos2(1800.0, 90.0);
    let (mut w, desktop) = start_on(&host, &screens, |desktop| desktop.puts_windows_at(away));
    send_out(&mut w, 1400.0, 40.0);
    stands_at(&desktop, Rect::from_min_size(away, vec2(300.0, 400.0)));
    assert_eq!(floating(&w)[0]["x"], json!(1700.0), "the kept place is where the system put it");
    assert_eq!(floating(&w)[0]["y"], json!(40.0));
    close(w);
    let (w, desktop) = start_on(&host, &screens, |desktop| desktop.puts_windows_at(away));
    assert!(is_outside(&w, &desktop));
    stands_at(&desktop, Rect::from_min_size(away, vec2(300.0, 400.0)));
    assert_eq!(floating(&w)[0]["x"], json!(1700.0), "and it is kept there on the next start");
    close(w);
}

/// F1 in the Shapes window outside the program's window opens the topic of the Shapes window, as F1 over the docked Shapes window does.
#[test]
fn f1_in_the_shapes_window_outside_opens_the_docked_shapes_topic() {
    let (mut w, desktop) = window_on_a_desktop();
    let shapes = element(&w, "shapes.pane").rect.center();
    for _ in 0..3 {
        move_to(&mut w, shapes);
    }
    key(&mut w, Key::F1, Modifiers::NONE);
    let docked = w.state().window_state()["help"]["topic"].clone();
    assert!(docked.is_string() && docked != json!("home"), "the docked Shapes window has a topic: {docked}");
    run_command(&mut w, "window.help", json!({"close": true}));
    run_command(&mut w, "window.paneFloat", json!({"pane": "shapes", "outside": true, "x": 1400.0, "y": 40.0, "width": 300.0, "height": 640.0}));
    assert!(desktop.shows(&w, "shapes"), "the Shapes window stands outside");
    desktop.key(&mut w, "shapes", Key::F1, Modifiers::NONE);
    let h = w.state().window_state()["help"].clone();
    assert_eq!(h["topic"], docked, "F1 in the Shapes window outside opens its topic: {h}");
    assert_eq!(h["context"], "window:shapes", "{h}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Rows let go on a floating pane over the drawing from an External Data window outside make no shape on the page under the pane.
#[test]
fn rows_let_go_from_an_external_data_window_outside_on_a_floating_pane_do_nothing() {
    let mut w = edit_window_on(drawing(vec![parts()]), [1280.0, 900.0]);
    let desktop = Desktop::under(&mut w, Some(HOME));
    run_command(&mut w, "window.externalData", json!({"shown": true}));
    run_command(
        &mut w,
        "window.paneFloat",
        json!({"pane": "external_data", "outside": true, "x": 1500.0, "y": 20.0, "width": 400.0, "height": 400.0}),
    );
    let target = at(&w, 4.0, 4.0);
    run_command(&mut w, "window.paneFloat", json!({"pane": PANE, "x": target.x - 120.0, "y": target.y - 150.0, "width": 300.0, "height": 400.0}));
    assert!(element(&w, "pane.size_position").rect.contains(target), "the pane floats over the drop point");
    let row = element(&w, "externaldata.line.2");
    assert_eq!(row.window, Some("external_data"), "the row is in the External Data window outside");
    let shapes = shape_ids(&w);
    let steps = w.state().session().history().map_or(0, |h| h.undo_len());
    let held = desktop.hold_over_the_program(&mut w, "external_data", row.rect.center(), target);
    desktop.button(&mut w, "external_data", held, false);
    w.rest();
    assert_eq!(shape_ids(&w), shapes, "no shape is made on the page under the floating pane");
    assert_eq!(w.state().session().history().map_or(0, |h| h.undo_len()), steps, "no step");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Pictures of a pane in a window of its own and of the program's window without it, written to the folder `PANE_WINDOW_SHOTS` names, for a person to look at: at two scales, with its menu
/// open, at its least size, and under a dialog's cover, in each theme. Not a test of anything.
#[test]
#[ignore = "writes pictures of a pane outside the program's window to PANE_WINDOW_SHOTS, for a person to look at"]
fn a_look_at_a_pane_outside() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("PANE_WINDOW_SHOTS").expect("PANE_WINDOW_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    for theme in ["light", "dark"] {
        let textures = Textures::default();
        let app = diacraft_ui_egui::DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None)
            .with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer())
            .with_clock(diacraft_ui_egui::clock::Clock::manual())
            .with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline());
        let mut w =
            egui_kittest::Harness::builder().with_size([1280.0, 800.0]).with_step_dt(1.0 / 60.0).renderer(textures.clone()).build_eframe(|_| app);
        w.rest();
        run_command(&mut w, "window.theme", json!({ "theme": theme }));
        drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
        let desktop = Desktop::under(&mut w, Some(HOME));
        desktop.keep_pictures(&textures);
        let save = |name: &str, picture| save_png(&dir.join(format!("{theme}-{name}.png")), picture);
        for (pane, high) in [("format_shape", 620.0), (PANE, 420.0)] {
            run_command(&mut w, "window.paneFloat", json!({"pane": pane, "outside": true, "x": 1400.0, "y": 40.0, "width": 300.0, "height": high}));
            save(pane, desktop.picture(pane));
        }
        save("program", paint(&w, &textures));
        desktop.click_on(&mut w, PANE, "pane.size_position.menu");
        save("menu", desktop.picture(PANE));
        run_command(&mut w, "window.pageSetup", json!({"tab": "Page Size"}));
        save("cover", desktop.picture(PANE));
        crate::edit::text::editing::key(&mut w, egui::Key::Escape, egui::Modifiers::NONE);
        desktop.open_at_scale(1.5);
        run_command(
            &mut w,
            "window.paneFloat",
            json!({"pane": "pan_zoom", "outside": true, "x": 1400.0, "y": 40.0, "width": 260.0, "height": 320.0}),
        );
        save("least-size-at-150", desktop.picture("pan_zoom"));
        run_command(&mut w, "window.paneFloat", json!({"pane": "shapes", "outside": true, "x": 1400.0, "y": 20.0, "width": 300.0, "height": 640.0}));
        save("shapes-at-150", desktop.picture("shapes"));
        assert_eq!(w.state().ui_panics(), 0);
    }
}
