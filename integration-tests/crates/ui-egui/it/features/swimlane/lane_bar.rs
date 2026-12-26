//! The mark of a dragged lane in the window (to -7): a bar between two lanes while a lane is dragged by its heading, or from the Shapes window. The pointer is given to
//! egui as a person's would be; what is checked is the drawing the commands changed and what the window drew.

use diacraft_engine::draw::container::ListPlace;
use diacraft_ui_egui::edit::list_place::seams as bar_cost;
use egui::{Key, Modifiers};
use serde_json::{Value as Json, json};

use crate::edit::list_place::classifier_lists::{
    assert_bar, assert_painted, bars, hold_drag, hold_tile, last_undo, painted_bars, press_and_move, release, undo_steps,
};
use crate::edit::text::editing::{at, edit_window, hold, key};
use crate::support::{Rest, TempDir, Window, click, move_to, run_command};

/// The heading of the first of the lying lanes, on its left.
const HEADING: (f64, f64) = (1.25, 7.25);

/// The lanes: 6 inches long and 1.5 inches thick from (1, 8), in a window at 75% with Snap off.
struct Lanes {
    w: Window,
    list: u32,
    /// The lanes in their order when the window opened.
    lanes: Vec<u32>,
}

/// A bar: its two ends, in paper inches.
type Bar = ((f64, f64), (f64, f64));

fn execute(w: &mut Window, id: &str, params: Json) -> Json {
    let answer = w.state_mut().execute(id, &params).unwrap_or_else(|e| panic!("`{id}` failed: {e}"));
    w.rest();
    answer
}

fn number(value: &Json) -> u32 {
    u32::try_from(value.as_u64().unwrap()).unwrap()
}

fn lane_window(orientation: &str) -> Lanes {
    let mut w = edit_window([1400.0, 900.0]);
    run_command(&mut w, "view.zoom", json!({"percent": 75}));
    run_command(&mut w, "snap.set", json!({"snap": false}));
    let made =
        execute(&mut w, "swimlane.create", json!({"x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.5, "lanes": 3, "orientation": orientation}));
    w.state_mut().select(&[]);
    w.rest();
    let lanes = made["lanes"].as_array().unwrap().iter().map(number).collect();
    Lanes { w, list: number(&made["lane_list"]), lanes }
}

/// The lanes as the drawing has them.
fn order(w: &mut Window) -> Vec<u32> {
    let answer = w.state_mut().execute("swimlane.info", &json!({})).unwrap();
    answer["structures"][0]["lanes"].as_array().unwrap().iter().map(|lane| number(&lane["id"])).collect()
}

fn move_over(w: &mut Window, (x, y): (f64, f64)) {
    let to = at(w, x, y);
    move_to(w, to);
}

/// One bar, on the list, at `place`, from and to, drawn in the theme's accent; or none at all.
fn shows(w: &Window, list: u32, want: Option<(usize, Bar)>, what: &str) {
    let found: Vec<ListPlace> = bars(w);
    match want {
        None => assert!(found.is_empty() && painted_bars(w).is_empty(), "{what}: {found:?}"),
        Some((place, line)) => {
            assert_eq!(found.len(), 1, "{what}: {found:?}");
            assert_bar(&found[0], list, place, line);
            assert_painted(w, &found[0]);
        }
    }
}

fn level(y: f64) -> Bar {
    ((1.0, y), (7.0, y))
}

#[test]
fn a_lane_dragged_by_its_heading_shows_where_it_will_land_and_lands_there() {
    let Lanes { mut w, list, lanes } = lane_window("horizontal");
    hold_drag(&mut w, HEADING, (HEADING.0, 6.35));
    assert_eq!(w.state().selection(), [lanes[0]], "the drag took the lane by its heading");
    shows(&w, list, None, "over its own place");
    // The bar follows the pointer from gap to gap, and is gone over the lane's own place and sideways.
    for (what, to, want) in [
        ("past the second lane's middle", (1.25, 5.65), Some((1, level(5.0)))),
        ("past the third lane's middle", (1.25, 4.15), Some((2, level(3.5)))),
        ("back over its own place", (1.25, 7.25), None),
        ("sideways", (3.25, 7.25), None),
        ("past the second lane's middle again", (1.25, 5.65), Some((1, level(5.0)))),
    ] {
        move_over(&mut w, to);
        shows(&w, list, want, what);
    }
    let steps = undo_steps(&w);
    let to_release = at(&w, 1.25, 5.65);
    release(&mut w, to_release);
    assert!(bars(&w).is_empty() && painted_bars(&w).is_empty());
    assert_eq!(order(&mut w), [lanes[1], lanes[0], lanes[2]], "the lane is where the bar said");
    assert_eq!(undo_steps(&w), steps + 1, "one step");
    assert_eq!(last_undo(&w).as_deref(), Some("Move Object"));
}

#[test]
fn a_standing_lane_has_an_upright_bar() {
    let Lanes { mut w, list, lanes } = lane_window("vertical");
    let to = hold_drag(&mut w, (1.75, 7.75), (3.35, 7.75));
    shows(&w, list, Some((1, ((4.0, 2.0), (4.0, 8.0)))), "past the second lane's middle");
    release(&mut w, to);
    assert_eq!(order(&mut w), [lanes[1], lanes[0], lanes[2]]);
}

#[test]
fn a_copy_drag_of_a_lane_shows_no_bar() {
    let Lanes { mut w, list, .. } = lane_window("horizontal");
    hold(&mut w, Modifiers::CTRL);
    let to = hold_drag(&mut w, HEADING, (1.25, 5.65));
    shows(&w, list, None, "a copy joins no list");
    release(&mut w, to);
    hold(&mut w, Modifiers::NONE);
}

#[test]
fn escape_takes_the_bar_away_and_leaves_no_step() {
    let Lanes { mut w, list, lanes } = lane_window("horizontal");
    let steps = undo_steps(&w);
    let to = hold_drag(&mut w, HEADING, (1.25, 5.65));
    shows(&w, list, Some((1, level(5.0))), "during the drag");
    key(&mut w, Key::Escape, Modifiers::NONE);
    shows(&w, list, None, "after Escape");
    release(&mut w, to);
    assert_eq!(order(&mut w), lanes);
    assert_eq!(undo_steps(&w), steps);
}

#[test]
fn the_bar_has_the_accent_of_each_theme() {
    for theme in ["light", "dark"] {
        let Lanes { mut w, list, .. } = lane_window("horizontal");
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        w.rest();
        let to = hold_drag(&mut w, HEADING, (1.25, 5.65));
        shows(&w, list, Some((1, level(5.0))), theme);
        release(&mut w, to);
    }
}

#[test]
fn a_drag_of_two_hundred_places_reads_the_page_once() {
    let Lanes { mut w, .. } = lane_window("horizontal");
    bar_cost::reset_queries();
    let (from, to) = (at(&w, HEADING.0, HEADING.1), at(&w, 1.25, 5.65));
    press_and_move(&mut w, from, to);
    for n in 0..200_u32 {
        move_over(&mut w, (1.25, 7.25 - 3.5 * f64::from(n) / 199.0));
    }
    assert_eq!(bar_cost::queries(), 1, "one read for the whole drag");
    key(&mut w, Key::Escape, Modifiers::NONE);
    release(&mut w, to);
}

/// What an export and a print preview of the drawing give: the bytes of the SVG and the preview's answer. No frame is waited for, since a drag is under way.
fn pictures(w: &mut Window, dir: &TempDir, name: &str) -> (Vec<u8>, Json) {
    let path = dir.file(name);
    w.state_mut().execute("file.export", &json!({"path": path.to_str().unwrap()})).unwrap();
    let preview = w.state_mut().execute("file.print_preview", &json!({})).unwrap();
    (std::fs::read(path).unwrap(), preview)
}

#[test]
fn no_export_or_print_preview_holds_the_bar() {
    let Lanes { mut w, list, .. } = lane_window("horizontal");
    let dir = TempDir::new("lane-bar");
    let without = pictures(&mut w, &dir, "without.svg");
    let to = hold_drag(&mut w, HEADING, (1.25, 5.65));
    shows(&w, list, Some((1, level(5.0))), "the bar is up");
    let with = pictures(&mut w, &dir, "with.svg");
    assert_eq!(with, without);
    release(&mut w, to);
}

/// The Shapes window with the Cross-Functional Flowchart's masters.
fn open_masters(w: &mut Window) {
    run_command(w, "stencil.open", json!({"id": "cross-functional"}));
    run_command(w, "window.stencil", json!({"stencil": "cross-functional"}));
    w.rest();
}

#[test]
fn a_swimlane_from_the_shapes_window_shows_where_it_will_go_in_and_goes_there() {
    let Lanes { mut w, list, lanes } = lane_window("horizontal");
    open_masters(&mut w);
    hold_tile(&mut w, "Swimlane", (4.0, 6.2));
    shows(&w, list, Some((1, level(6.5))), "over the upper half of the second lane");
    for (what, at_point, want) in [
        ("over its lower half", (4.0, 5.3), Some((2, level(5.0)))),
        ("beside the flowchart", (9.0, 6.0), Some((3, level(3.5)))),
        ("over its upper half again", (4.0, 6.2), Some((1, level(6.5)))),
    ] {
        move_over(&mut w, at_point);
        shows(&w, list, want, what);
    }
    let steps = undo_steps(&w);
    let to = at(&w, 4.0, 6.2);
    release(&mut w, to);
    assert!(bars(&w).is_empty() && painted_bars(&w).is_empty(), "the bar leaves with the drag");
    let now = order(&mut w);
    assert_eq!(now.len(), 4);
    assert!(!lanes.contains(&now[1]), "the new lane is where the bar said: {now:?}");
    assert_eq!([now[0], now[2], now[3]], [lanes[0], lanes[1], lanes[2]]);
    assert_eq!(undo_steps(&w), steps + 1, "one step");
    assert_eq!(last_undo(&w).as_deref(), Some("Insert Swimlane"));
}

#[test]
fn a_swimlane_tile_over_a_page_with_no_lanes_has_no_bar() {
    let mut w = edit_window([1400.0, 900.0]);
    open_masters(&mut w);
    let to = hold_tile(&mut w, "Swimlane", (4.0, 5.0));
    assert!(bars(&w).is_empty() && painted_bars(&w).is_empty(), "{:?}", bars(&w));
    key(&mut w, Key::Escape, Modifiers::NONE);
    release(&mut w, to);
}

#[test]
fn escape_and_a_release_outside_the_page_leave_nothing_of_a_tile_s_bar() {
    let Lanes { mut w, list, lanes } = lane_window("horizontal");
    open_masters(&mut w);
    let steps = undo_steps(&w);
    let to = hold_tile(&mut w, "Swimlane", (4.0, 6.2));
    shows(&w, list, Some((1, level(6.5))), "during the drag");
    key(&mut w, Key::Escape, Modifiers::NONE);
    shows(&w, list, None, "after Escape");
    release(&mut w, to);
    hold_tile(&mut w, "Swimlane", (4.0, 6.2));
    shows(&w, list, Some((1, level(6.5))), "during the second drag");
    let outside = w.state().element("shapes.tile.Swimlane").unwrap().rect.center();
    move_to(&mut w, outside);
    shows(&w, list, None, "over the Shapes window");
    release(&mut w, outside);
    assert_eq!(order(&mut w), lanes);
    assert_eq!(undo_steps(&w), steps);
}

/// A tile that was clicked on has the keyboard, and Escape is then read by the Shapes window: it ends the drag there too, and drops nothing.
#[test]
fn escape_ends_the_drag_of_a_tile_that_has_the_keyboard() {
    let Lanes { mut w, list, lanes } = lane_window("horizontal");
    open_masters(&mut w);
    let steps = undo_steps(&w);
    let tile = w.state().element("shapes.tile.Swimlane").unwrap().rect.center();
    click(&mut w, tile);
    w.rest();
    let to = hold_tile(&mut w, "Swimlane", (4.0, 6.2));
    shows(&w, list, Some((1, level(6.5))), "during the drag");
    key(&mut w, Key::Escape, Modifiers::NONE);
    shows(&w, list, None, "after Escape");
    release(&mut w, to);
    assert_eq!(order(&mut w), lanes);
    assert_eq!(undo_steps(&w), steps);
}

#[test]
fn a_tile_s_drag_of_two_hundred_places_reads_the_page_once() {
    let Lanes { mut w, .. } = lane_window("horizontal");
    open_masters(&mut w);
    bar_cost::reset_queries();
    let to = hold_tile(&mut w, "Swimlane", (4.0, 7.0));
    for n in 0..200_u32 {
        move_over(&mut w, (4.0, 7.0 - 3.0 * f64::from(n) / 199.0));
    }
    assert_eq!(bar_cost::queries(), 1, "one read for the whole drag");
    key(&mut w, Key::Escape, Modifiers::NONE);
    release(&mut w, to);
}
