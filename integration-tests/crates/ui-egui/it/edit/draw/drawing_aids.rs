//! Drawing aids: the end of a line that is let go near one of the eight directions from its start goes onto it, and a rectangle or an ellipse near a
//! diagonal comes out square or round, with a dotted line past the end. An arc takes no direction. The pointer and the keys are given to egui as a person's would be.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::prefs_host::{LocaleSource, MemoryHost, Profile, WindowPrefs};
use diacraft_ui_egui::theme::Tokens;
use eframe::App;
use egui::{Modifiers, Pos2, Shape};
use serde_json::{Value, json};

use crate::edit::select_look::selection_look::painted;
use crate::edit::text::editing::{at, edit_window, frame_of, hold, shape_ids};
use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::{Rest, Window, button, fast_window_with, move_to, press, run_command, window};

/// The pixels of an inch of the page at 100%.
const PPI: f64 = 96.0;

/// The eight directions from a start, counterclockwise from level: the degrees, and the step along x and y.
const WAYS: [(u16, f64, f64); 8] =
    [(0, 1.0, 0.0), (45, 1.0, 1.0), (90, 0.0, 1.0), (135, -1.0, 1.0), (180, -1.0, 0.0), (225, -1.0, -1.0), (270, 0.0, -1.0), (315, 1.0, -1.0)];

/// The options of Snap to that leave Shape geometry as the only target of a shape.
const GEOMETRY_ALONE: &str =
    r#"{"snap_vertices": false, "snap_handles": false, "snap_connection_points": false, "intersections": false, "alignment_box": false}"#;

fn near(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < 2.0e-3 && (a.1 - b.1).abs() < 2.0e-3
}

/// A window at 100% with the grid, the ruler, the guides and the dynamic grid not pulling, so that only the direction can move an end.
fn plain() -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "snap.set", json!({"grid": false, "ruler": false, "guides": false, "dynamic_grid": false}));
    w
}

/// A press at `from`, the pointer taken to `to` and let go there, with `modifiers` held from the press, begun with nothing selected.
fn drag(w: &mut Window, from: (f64, f64), to: (f64, f64), modifiers: Modifiers) {
    w.state_mut().select(&[]);
    w.rest();
    press_and_move(w, from, to, modifiers);
    let spot = at(w, to.0, to.1);
    button(w, spot, false);
    hold(w, Modifiers::NONE);
    w.rest();
}

/// A press at `from` and the pointer taken to `to` with the button still down.
fn press_and_move(w: &mut Window, from: (f64, f64), to: (f64, f64), modifiers: Modifiers) {
    let (a, b) = (at(w, from.0, from.1), at(w, to.0, to.1));
    for _ in 0..3 {
        move_to(w, a);
    }
    hold(w, modifiers);
    button(w, a, true);
    for step in 1..=5 {
        move_to(w, a + (b - a) * (step as f32 / 5.0));
    }
}

/// The shape a drag drew: the last one, which must be new.
fn drawn(w: &mut Window, from: (f64, f64), to: (f64, f64), modifiers: Modifiers) -> u32 {
    let before = shape_ids(w).len();
    drag(w, from, to, modifiers);
    assert_eq!(shape_ids(w).len(), before + 1, "the drag from {from:?} to {to:?} drew one shape");
    *shape_ids(w).last().unwrap()
}

/// The place of the begin or the end (`Begin` or `End`) of shape `id`, in paper inches.
fn end_of(w: &Window, id: u32, end: &str) -> (f64, f64) {
    let doc = w.state().session().document().unwrap();
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(doc.pages.get(0).unwrap().id), id).unwrap());
    let number = |cell: &str| {
        Resolver::new(doc)
            .resolve(&sheet, &CellAddr::direct(cell))
            .and_then(|found| found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()))
            .unwrap_or(f64::NAN)
    };
    (number(&format!("{end}X")), number(&format!("{end}Y")))
}

/// The point `inches` along the direction `(x, y)` from `start`, then `pixels` screen pixels square to it, at `percent` zoom.
fn beside(start: (f64, f64), (x, y): (f64, f64), inches: f64, pixels: f64, percent: f64) -> (f64, f64) {
    let length = x.hypot(y);
    let (ux, uy) = (x / length, y / length);
    let off = pixels / (PPI * percent / 100.0);
    (start.0 + ux * inches - uy * off, start.1 + uy * inches + ux * off)
}

/// The point `inches` along the direction `(x, y)` from `start`.
fn on(start: (f64, f64), way: (f64, f64), inches: f64) -> (f64, f64) {
    beside(start, way, inches, 0.0, 100.0)
}

#[test]
fn a_line_let_go_11_pixels_off_one_of_the_eight_directions_ends_on_it() {
    let mut w = plain();
    run_command(&mut w, "tool.line", json!({}));
    let start = (3.0, 3.0);
    for (degrees, x, y) in WAYS {
        let id = drawn(&mut w, start, beside(start, (x, y), 1.2, 11.0, 100.0), Modifiers::NONE);
        assert!(near(end_of(&w, id, "Begin"), start), "{degrees}: the start stays");
        let end = end_of(&w, id, "End");
        assert!(near(end, on(start, (x, y), 1.2)), "{degrees}: the end is on the direction: {end:?}");
        run_command(&mut w, "edit.undo", json!({}));
    }
}

#[test]
fn an_end_14_pixels_off_a_direction_is_not_pulled_and_the_reach_is_the_same_at_any_zoom() {
    let start = (4.0, 3.5);
    for percent in [100.0, 200.0] {
        let mut w = plain();
        run_command(&mut w, "view.zoom", json!({"percent": percent}));
        run_command(&mut w, "tool.line", json!({}));
        for way in [(1.0, 0.0), (1.0, 1.0)] {
            let pulled = drawn(&mut w, start, beside(start, way, 0.8, 11.0, percent), Modifiers::NONE);
            assert!(near(end_of(&w, pulled, "End"), on(start, way, 0.8)), "{percent} {way:?}: 11 pixels are pulled");
            run_command(&mut w, "edit.undo", json!({}));
            let let_go = beside(start, way, 0.8, 14.0, percent);
            let free = drawn(&mut w, start, let_go, Modifiers::NONE);
            assert!(near(end_of(&w, free, "End"), let_go), "{percent} {way:?}: 14 pixels are not");
            run_command(&mut w, "edit.undo", json!({}));
        }
    }
}

#[test]
fn a_line_at_30_degrees_is_not_pulled() {
    let mut w = plain();
    run_command(&mut w, "tool.line", json!({}));
    let let_go = (3.0 + 2.0 * 30.0_f64.to_radians().cos(), 3.0 + 2.0 * 30.0_f64.to_radians().sin());
    let id = drawn(&mut w, (3.0, 3.0), let_go, Modifiers::NONE);
    assert!(near(end_of(&w, id, "End"), let_go), "{:?}", end_of(&w, id, "End"));
}

/// Lets an arc go `pixels` beside the direction `way` from `start` with `modifiers` held: the end stays where the pointer is, no
/// direction holds it and no dotted line shows.
fn an_arc_stays_free(w: &mut Window, t: &Tokens, start: (f64, f64), way: (f64, f64), pixels: f64, modifiers: Modifiers) {
    let pointer = beside(start, way, 1.5, pixels, 100.0);
    w.state_mut().select(&[]);
    w.rest();
    press_and_move(w, start, pointer, modifiers);
    w.step();
    assert!(near(preview_end(w), pointer), "{pixels} pixels beside {way:?}: the preview ends where the pointer is: {:?}", preview_end(w));
    assert_eq!(w.state().window_state()["drawing"]["aid"], Value::Null, "{pixels} pixels beside {way:?}: no direction holds it");
    assert_eq!(dots_past(w, t, start, pointer), 0, "{pixels} pixels beside {way:?}: no dotted line");
    let spot = at(w, pointer.0, pointer.1);
    button(w, spot, false);
    hold(w, Modifiers::NONE);
    w.rest();
    let id = *shape_ids(w).last().unwrap();
    assert!(near(end_of(w, id, "End"), pointer), "{pixels} pixels beside {way:?}: the arc ends where the pointer was: {:?}", end_of(w, id, "End"));
    run_command(w, "edit.undo", json!({}));
}

#[test]
fn an_arc_let_go_5_10_and_20_pixels_beside_a_diagonal_stays_where_the_pointer_was_and_shows_no_dotted_line() {
    let t = Tokens::light();
    let mut w = plain();
    run_command(&mut w, "tool.arc", json!({}));
    let start = (3.0, 3.0);
    for way in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
        for pixels in [5.0, 10.0, 20.0] {
            an_arc_stays_free(&mut w, &t, start, way, pixels, Modifiers::NONE);
        }
    }
}

/// An arc takes no direction whether Shift is held or not.
#[test]
fn an_arc_drawn_with_shift_held_is_not_pulled_either() {
    let t = Tokens::light();
    let mut w = plain();
    run_command(&mut w, "tool.arc", json!({}));
    an_arc_stays_free(&mut w, &t, (3.0, 3.0), (1.0, 0.0), 9.0, Modifiers::SHIFT);
}

#[test]
fn a_rectangle_and_an_ellipse_near_a_diagonal_come_out_exactly_square_and_round() {
    let start = (3.0, 3.0);
    for tool in ["tool.rectangle", "tool.ellipse"] {
        let mut w = plain();
        run_command(&mut w, tool, json!({}));
        for way in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
            let id = drawn(&mut w, start, beside(start, way, 1.2, 11.0, 100.0), Modifiers::NONE);
            let (_, _, width, height) = frame_of(&w, id);
            let side = 1.2 / 2.0_f64.sqrt();
            assert!((width - side).abs() < 2.0e-3 && (width - height).abs() < 1.0e-9, "{tool} {way:?}: {width} x {height}");
            run_command(&mut w, "edit.undo", json!({}));
            let free = drawn(&mut w, start, beside(start, way, 1.2, 14.0, 100.0), Modifiers::NONE);
            let (_, _, width, height) = frame_of(&w, free);
            assert!((width - height).abs() > 0.1, "{tool} {way:?}: 14 pixels off stays as drawn: {width} x {height}");
            run_command(&mut w, "edit.undo", json!({}));
        }
    }
}

/// With snap to the grid on, the start goes to a grid point and the pulled end is on the direction, not on the grid.
#[test]
fn the_direction_wins_over_the_grid() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "tool.line", json!({}));
    let id = drawn(&mut w, (2.02, 2.01), (4.04, 4.10), Modifiers::NONE);
    assert!(near(end_of(&w, id, "Begin"), (2.0, 2.0)), "the start is on the grid: {:?}", end_of(&w, id, "Begin"));
    assert!(near(end_of(&w, id, "End"), (4.07, 4.07)), "the end is on the direction and off the grid: {:?}", end_of(&w, id, "End"));
    run_command(&mut w, "tool.rectangle", json!({}));
    let square = drawn(&mut w, (6.02, 2.01), (8.04, 4.10), Modifiers::NONE);
    let (x, y, width, height) = frame_of(&w, square);
    assert!((x - 6.0).abs() < 1.0e-3 && (y - 2.0).abs() < 1.0e-3, "{x} {y}");
    assert!((width - 2.07).abs() < 2.0e-3 && (width - height).abs() < 1.0e-9, "{width} x {height}");
}

/// A line shorter than the reach finds every direction in reach: the nearest wins, and no line has no length.
#[test]
fn a_line_shorter_than_the_reach_takes_the_nearest_direction() {
    let mut w = plain();
    run_command(&mut w, "tool.line", json!({}));
    let start = (3.0, 3.0);
    let near_diagonal = drawn(&mut w, start, (3.0 + 8.0 / PPI, 3.0 + 6.0 / PPI), Modifiers::NONE);
    assert!(near(end_of(&w, near_diagonal, "End"), (3.0 + 7.0 / PPI, 3.0 + 7.0 / PPI)), "{:?}", end_of(&w, near_diagonal, "End"));
    run_command(&mut w, "edit.undo", json!({}));
    let near_level = drawn(&mut w, start, (3.0 + 10.0 / PPI, 3.0 + 2.0 / PPI), Modifiers::NONE);
    assert!(near(end_of(&w, near_level, "End"), (3.0 + 10.0 / PPI, 3.0)), "{:?}", end_of(&w, near_level, "End"));
}

#[test]
fn with_alt_held_nothing_is_pulled() {
    let mut w = plain();
    run_command(&mut w, "tool.line", json!({}));
    let let_go = beside((3.0, 3.0), (1.0, 0.0), 1.5, 5.0, 100.0);
    let id = drawn(&mut w, (3.0, 3.0), let_go, Modifiers::ALT);
    assert!(near(end_of(&w, id, "End"), let_go), "{:?}", end_of(&w, id, "End"));
}

/// An end the snap glues or puts on a point stays there, though a direction is in reach.
#[test]
fn a_glued_end_and_a_point_win_over_the_direction() {
    let mut w = plain();
    let dropped = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 5.0, "y": 3.0})).unwrap();
    let rectangle = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
    w.rest();
    let doc = w.state().session().document().unwrap();
    let points = diacraft_engine::draw::connection_points(doc, doc.pages.get(0).unwrap().id, rectangle);
    let right = points.iter().max_by(|a, b| a.x.total_cmp(&b.x)).map(|p| (p.x, p.y)).unwrap();
    let (_, y, _, height) = frame_of(&w, rectangle);
    let corner = (right.0, y + height);
    run_command(&mut w, "tool.line", json!({}));
    // Each start makes the end's place 6 pixels off level.
    let off = 6.0 / PPI;
    for (glue, what, target) in [(true, "glued", right), (false, "on a point", right), (true, "on a corner", corner)] {
        run_command(&mut w, "snap.set", json!({"glue": glue}));
        let id = drawn(&mut w, (target.0 + 1.5, target.1 + off), target, Modifiers::NONE);
        assert!(near(end_of(&w, id, "End"), target), "{what}: {:?} for {target:?}", end_of(&w, id, "End"));
        run_command(&mut w, "edit.undo", json!({}));
    }
}

/// A guide holds an end against the direction, as a point does.
#[test]
fn a_guide_wins_over_the_direction() {
    let mut w = plain();
    run_command(&mut w, "snap.set", json!({"guides": true}));
    w.state_mut().execute("guide.add", &json!({"page": 1, "orientation": "vertical", "at": 4.5})).unwrap();
    w.rest();
    run_command(&mut w, "tool.line", json!({}));
    let id = drawn(&mut w, (3.0, 3.0), (4.5 + 4.0 / PPI, 3.0 + 5.0 / PPI), Modifiers::NONE);
    let end = end_of(&w, id, "End");
    assert!((end.0 - 4.5).abs() < 2.0e-3, "on the guide: {end:?}");
}

/// A window with the guides `lines` (`vertical` or `horizontal`, and the place) on its page, which pull as the grid, the ruler and the dynamic grid do not.
fn guided(lines: &[(&str, f64)]) -> Window {
    let mut w = plain();
    run_command(&mut w, "snap.set", json!({"guides": true}));
    for (orientation, place) in lines {
        w.state_mut().execute("guide.add", &json!({"page": 1, "orientation": orientation, "at": place})).unwrap();
    }
    w.rest();
    w
}

/// Whether the preview of the drag draws a guide's line that holds the end.
fn guide_marked(w: &Window) -> bool {
    let marks = w.state().window_state()["drag"]["marks"].as_array().cloned().unwrap_or_default();
    marks.iter().any(|m| m["mark"] == "line" && m["hit"] == true && m["targets"].as_array().is_some_and(|t| t.contains(&json!("guide"))))
}

/// How many guides hold the end of the line if the button comes up now.
fn held_guides(w: &Window) -> usize {
    w.state().window_state()["drawing"]["glued"]["end"]["guides"].as_array().map_or(0, Vec::len)
}

/// The end of the line the preview draws, as the drag's corners tell it.
fn preview_end(w: &Window) -> (f64, f64) {
    let corners = w.state().window_state()["drag"]["corners"].clone();
    (corners[1][0].as_f64().unwrap_or(f64::NAN), corners[1][1].as_f64().unwrap_or(f64::NAN))
}

/// A guide holds one coordinate and the direction gives the other: the end is where the two meet, the guide's mark stays, and the dotted line of the
/// direction shows too. The end that is let go is the end that the preview shows.
#[test]
fn a_guide_and_a_direction_hold_an_end_together() {
    let t = Tokens::light();
    let mut w = guided(&[("vertical", 5.0)]);
    run_command(&mut w, "tool.line", json!({}));
    let start = (3.0, 3.0);
    for (pointer, degrees, meeting) in [((5.03, 3.1), 0, (5.0, 3.0)), ((5.03, 5.1), 45, (5.0, 5.0))] {
        w.state_mut().select(&[]);
        w.rest();
        press_and_move(&mut w, start, pointer, Modifiers::NONE);
        w.step();
        assert!(near(preview_end(&w), meeting), "{degrees}: the preview ends where the direction meets the guide: {:?}", preview_end(&w));
        assert_eq!(w.state().window_state()["drawing"]["aid"], json!(degrees), "{degrees}: the direction holds too");
        assert!(guide_marked(&w), "{degrees}: the guide's mark stays");
        assert_eq!(held_guides(&w), 1, "{degrees}: the guide holds the end there");
        assert!(dots_past(&w, &t, start, meeting) >= 5, "{degrees}: the direction shows past the end");
        let spot = at(&w, pointer.0, pointer.1);
        button(&mut w, spot, false);
        w.rest();
        let id = *shape_ids(&w).last().unwrap();
        assert!(near(end_of(&w, id, "End"), meeting), "{degrees}: as the preview had it: {:?}", end_of(&w, id, "End"));
        run_command(&mut w, "edit.undo", json!({}));
    }
}

/// A guide that is neither level nor upright gives its line to the direction as any other does, and holds the end where the two meet.
#[test]
fn a_slanted_guide_and_a_direction_hold_an_end_together() {
    // Through (5, 3.5) at 30 degrees: a level line from (3, 3) meets it at x 5 - 0.5 / tan 30.
    let mut w = guided(&[("horizontal", 3.5)]);
    let listed = w.state_mut().execute("guide.list", &json!({"page": 1})).unwrap();
    let guide = &listed["guides"][0]["id"];
    run_command(&mut w, "guide.move", json!({"page": 1, "id": guide, "pin": {"x": 5.0}}));
    run_command(&mut w, "guide.move", json!({"page": 1, "id": guide, "angle": 30.0}));
    let meeting = (5.0 - 0.5 / 30.0_f64.to_radians().tan(), 3.0);
    run_command(&mut w, "tool.line", json!({}));
    let pointer = (meeting.0 + 0.04, 3.04);
    press_and_move(&mut w, (3.0, 3.0), pointer, Modifiers::NONE);
    w.step();
    assert!(near(preview_end(&w), meeting), "{:?} against {meeting:?}", preview_end(&w));
    assert_eq!((held_guides(&w), &w.state().window_state()["drawing"]["aid"]), (1, &json!(0)));
    let spot = at(&w, pointer.0, pointer.1);
    button(&mut w, spot, false);
    w.rest();
    let id = *shape_ids(&w).last().unwrap();
    assert!(near(end_of(&w, id, "End"), meeting), "as the preview had it: {:?}", end_of(&w, id, "End"));
}

/// A square or a circle with one corner on a guide: the diagonal gives the side.
#[test]
fn a_square_and_a_circle_have_their_corner_on_a_guide() {
    let mut w = guided(&[("vertical", 4.0)]);
    for tool in ["tool.rectangle", "tool.ellipse"] {
        run_command(&mut w, tool, json!({}));
        let id = drawn(&mut w, (3.0, 3.0), (4.03, 4.1), Modifiers::NONE);
        let (x, y, width, height) = frame_of(&w, id);
        assert!((x - 3.0).abs() < 2.0e-3 && (y - 3.0).abs() < 2.0e-3, "{tool}: {x} {y}");
        assert!((width - 1.0).abs() < 2.0e-3 && (width - height).abs() < 1.0e-9, "{tool}: {width} x {height}");
        run_command(&mut w, "edit.undo", json!({}));
    }
}

/// A guide along the direction, the crossing of two guides and a guide point hold the end alone, on both coordinates.
#[test]
fn a_guide_along_the_direction_a_crossing_and_a_guide_point_hold_the_end_alone() {
    let start = (3.0, 3.0);
    let crossing: &[(&str, f64)] = &[("vertical", 5.0), ("horizontal", 3.08)];
    for (what, lines, pointer, held) in
        [("a level guide", &[("horizontal", 3.08)][..], (5.0, 3.1), (5.0, 3.08)), ("a crossing", crossing, (5.03, 3.1), (5.0, 3.08))]
    {
        let mut w = guided(lines);
        run_command(&mut w, "tool.line", json!({}));
        let id = drawn(&mut w, start, pointer, Modifiers::NONE);
        assert!(near(end_of(&w, id, "End"), held), "{what}: {:?}", end_of(&w, id, "End"));
    }
    let mut w = guided(&[]);
    w.state_mut().execute("guide.add", &json!({"page": 1, "x": 5.0, "y": 3.08})).unwrap();
    w.rest();
    run_command(&mut w, "tool.line", json!({}));
    let id = drawn(&mut w, start, (5.03, 3.1), Modifiers::NONE);
    assert!(near(end_of(&w, id, "End"), (5.0, 3.08)), "a guide point: {:?}", end_of(&w, id, "End"));
}

/// With the box off, a guide holds its own coordinate and the other stays where the pointer is.
#[test]
fn with_drawing_aids_off_a_guide_holds_one_coordinate_alone() {
    let mut w = guided(&[("vertical", 5.0)]);
    run_command(&mut w, "window.drawingAids", json!({"on": false}));
    run_command(&mut w, "tool.line", json!({}));
    let id = drawn(&mut w, (3.0, 3.0), (5.03, 3.1), Modifiers::NONE);
    assert!(near(end_of(&w, id, "End"), (5.0, 3.1)), "{:?}", end_of(&w, id, "End"));
}

/// A line from (3, 3) is let go at `pointer`, by a side of the rectangle of `corners` turned `turn` degrees about its pin: the end stays at `held`, where
/// the snap put it, in the preview and as drawn, and no direction holds it.
fn a_side_holds_the_end(corners: [[f64; 2]; 2], turn: f64, pointer: (f64, f64), held: (f64, f64)) {
    let t = Tokens::light();
    let start = (3.0, 3.0);
    let mut w = plain();
    run_command(&mut w, "snap.set", serde_json::from_str(GEOMETRY_ALONE).unwrap());
    w.state_mut().execute("shape.draw", &json!({"tool": "rectangle", "page": 1, "points": corners})).unwrap();
    let side = *shape_ids(&w).last().unwrap();
    w.state_mut().execute("shape.rotate", &json!({"ids": [side], "angle": turn, "page": 1})).unwrap();
    w.rest();
    run_command(&mut w, "tool.line", json!({}));
    w.state_mut().select(&[]);
    w.rest();
    press_and_move(&mut w, start, pointer, Modifiers::NONE);
    w.step();
    assert!(near(preview_end(&w), held), "on the side: {:?}", preview_end(&w));
    assert_eq!(w.state().window_state()["drawing"]["aid"], Value::Null, "no direction holds it");
    assert_eq!(dots_past(&w, &t, start, held), 0, "no dotted line");
    let spot = at(&w, pointer.0, pointer.1);
    button(&mut w, spot, false);
    w.rest();
    let id = *shape_ids(&w).last().unwrap();
    assert!(near(end_of(&w, id, "End"), held), "as the preview had it: {:?}", end_of(&w, id, "End"));
}

/// The outline of a shape holds an end that a direction passes by: a level side under the pointer.
#[test]
fn shape_geometry_wins_over_the_direction() {
    a_side_holds_the_end([[4.5, 3.08], [5.5, 4.0]], 0.0, (5.0, 3.1), (5.0, 3.08));
}

/// So does a slanted side: the end is on it at the place nearest to the pointer, not where the level direction meets it. The side is the left one of a turned
/// rectangle, from (4.75, 2.5) to (5.25, 3.5): a line is one-dimensional and no snap target.
#[test]
fn shape_geometry_wins_over_the_direction_on_a_slanted_side() {
    a_side_holds_the_end([[4.947214, 2.217376], [5.947214, 3.33541]], 333.434949, (5.0, 3.1), (5.04, 3.08));
}

/// A path that goes on is pulled from its end vertex, and an end let go on its other vertex closes it, though a direction that passes it by is in reach.
#[test]
fn a_path_that_goes_on_is_pulled_from_its_end_vertex_and_still_closes() {
    let mut w = plain();
    // Vertices do not pull, so that only the closing keeps the end on the first vertex.
    run_command(&mut w, "snap.set", json!({"snap_vertices": false}));
    run_command(&mut w, "tool.line", json!({}));
    let id = drawn(&mut w, (3.0, 3.0), (4.5, 3.0), Modifiers::NONE);
    // The second segment, 7 pixels off upright, ends so high that the diagonal back from it passes 14 pixels from the first vertex.
    let top = 4.5 + 14.0 * 2.0_f64.sqrt() / PPI;
    press_and_move(&mut w, (4.5, 3.0), (4.5 + 7.0 / PPI, top), Modifiers::NONE);
    let corners = w.state().window_state()["drag"]["corners"].clone();
    let end = (corners[1][0].as_f64().unwrap(), corners[1][1].as_f64().unwrap());
    assert!(near(end, (4.5, top)), "upright from the end vertex: {corners}");
    let spot = at(&w, 4.5 + 7.0 / PPI, top);
    button(&mut w, spot, false);
    w.rest();
    // Let go 6 pixels from the first vertex and 8 from the diagonal: the vertex closes the path, the pull would take the end 14 pixels away.
    let by = 6.0 / PPI / 2.0_f64.sqrt();
    let near_first = (3.0 - by, 3.0 + by);
    press_and_move(&mut w, (4.5, top), near_first, Modifiers::NONE);
    assert_eq!(w.state().window_state()["drawing"]["closing"], json!(true), "the preview says it will close");
    let spot = at(&w, near_first.0, near_first.1);
    button(&mut w, spot, false);
    w.rest();
    assert_eq!(shape_ids(&w), [id]);
}

/// With the box off, or Snap off, the shape stays as it is drawn.
#[test]
fn with_drawing_aids_off_or_snap_off_the_shape_stays_as_drawn() {
    let mut w = plain();
    let start = (3.0, 3.0);
    let level = beside(start, (1.0, 0.0), 1.5, 9.0, 100.0);
    let diagonal = beside(start, (1.0, 1.0), 1.5, 9.0, 100.0);
    for (command, on, off) in
        [("window.drawingAids", json!({"on": true}), json!({"on": false})), ("snap.set", json!({"snap": true}), json!({"snap": false}))]
    {
        run_command(&mut w, command, off);
        run_command(&mut w, "tool.line", json!({}));
        let id = drawn(&mut w, start, level, Modifiers::NONE);
        assert!(near(end_of(&w, id, "End"), level), "{command} off: {:?}", end_of(&w, id, "End"));
        run_command(&mut w, "edit.undo", json!({}));
        run_command(&mut w, "tool.rectangle", json!({}));
        let free = drawn(&mut w, start, diagonal, Modifiers::NONE);
        let (_, _, width, height) = frame_of(&w, free);
        assert!((width - height).abs() > 0.1, "{command} off: {width} x {height}");
        run_command(&mut w, "edit.undo", json!({}));
        run_command(&mut w, command, on);
    }
}

/// `shape.draw` of a program draws what it says.
#[test]
fn shape_draw_is_not_pulled() {
    let mut w = plain();
    let answer = w.state_mut().execute("shape.draw", &json!({"tool": "line", "page": 1, "points": [[3.0, 3.0], [4.5, 3.05]]})).unwrap();
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    assert!(near(end_of(&w, id, "End"), (4.5, 3.05)), "{:?}", end_of(&w, id, "End"));
}

/// The setting is the person's: a command turns it, `snap.settings` tells it and says that no drawing holds it, and a new drawing keeps it.
#[test]
fn drawing_aids_is_the_persons_and_no_part_of_the_drawing() {
    let mut w = edit_window([1280.0, 900.0]);
    let aids = |w: &mut Window| w.state_mut().execute("snap.settings", &json!({})).unwrap()["drawing_aids"].clone();
    assert_eq!(w.state().window_state()["drawingAids"], json!(true), "on for a new person");
    assert_eq!(aids(&mut w), json!({"on": true, "in_drawing": false}));
    let (revision, dirty) = (w.state().session().revision(), w.state().is_dirty());
    run_command(&mut w, "window.drawingAids", json!({}));
    assert_eq!(w.state().window_state()["drawingAids"], json!(false), "with no `on` it is turned");
    assert_eq!(aids(&mut w), json!({"on": false, "in_drawing": false}));
    assert_eq!((w.state().session().revision(), w.state().is_dirty()), (revision, dirty), "the drawing is as it was");
    run_command(&mut w, "file.new", json!({}));
    w.rest();
    assert_eq!(w.state().window_state()["drawingAids"], json!(false), "a new drawing opens as the person left it");
    run_command(&mut w, "window.drawingAids", json!({"on": true}));
    assert_eq!(w.state().window_state()["drawingAids"], json!(true));
    assert!(w.state_mut().execute("window.drawingAids", &json!({"on": 3})).is_err());
}

/// A window on a drawing whose settings are in `host`, drawn until it settles.
fn with_settings(host: &Arc<MemoryHost>) -> Window {
    let (profile, _) = Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None));
    let mut w = window(DiacraftApp::new(Session::new(), None).with_prefs(profile), [1280.0, 900.0]);
    w.rest();
    w
}

#[test]
fn drawing_aids_is_kept_with_the_persons_settings() {
    let host: Arc<MemoryHost> = Arc::default();
    let mut w = with_settings(&host);
    run_command(&mut w, "window.drawingAids", json!({"on": false}));
    w.state_mut().on_exit();
    let text = host.config_text().unwrap_or_default();
    assert!(text.contains("drawing_aids = false"), "{text}");
    let again = with_settings(&host);
    assert_eq!(again.state().window_state()["drawingAids"], json!(false));
}

/// The dots of the colour of the snap marks that lie past `end` in the direction from `start`, within the length the trace has.
fn dots_past(w: &Window, t: &Tokens, start: (f64, f64), end: (f64, f64)) -> usize {
    let (a, b): (Pos2, Pos2) = (at(w, start.0, start.1), at(w, end.0, end.1));
    let way = (b - a).normalized();
    painted(w)
        .iter()
        .filter(|shape| match shape {
            Shape::Circle(dot) if dot.fill == t.snap_mark => {
                let from_end = dot.center - b;
                let along = from_end.dot(way);
                (2.0..50.0).contains(&along) && (from_end - way * along).length() < 1.0
            }
            _ => false,
        })
        .count()
}

#[test]
fn a_dotted_line_runs_on_past_a_pulled_end_in_both_looks() {
    for (theme, t) in [("light", Tokens::light()), ("dark", Tokens::dark())] {
        let mut w = plain();
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        for tool in ["tool.line", "tool.rectangle"] {
            run_command(&mut w, tool, json!({}));
            w.state_mut().select(&[]);
            w.rest();
            let (start, end) = ((3.0, 3.0), (4.2, 4.2));
            press_and_move(&mut w, start, beside(start, (1.0, 1.0), 1.2 * 2.0_f64.sqrt(), 8.0, 100.0), Modifiers::NONE);
            w.step();
            assert_eq!(w.state().window_state()["drawing"]["aid"], json!(45), "{theme} {tool}");
            assert!(dots_past(&w, &t, start, end) >= 5, "{theme} {tool}: the direction shows past the end");
            let away = (4.9, 3.8);
            let spot = at(&w, away.0, away.1);
            move_to(&mut w, spot);
            w.step();
            assert_eq!(w.state().window_state()["drawing"]["aid"], Value::Null, "{theme} {tool}: out of reach");
            assert_eq!(dots_past(&w, &t, start, away), 0, "{theme} {tool}: no line out of reach");
            button(&mut w, spot, false);
            w.rest();
        }
    }
}

/// Pictures of the four boxes and of the pull with its dotted line, in both looks, written to the folder `DRAWING_AIDS_SHOTS` names. Not a test of anything.
#[test]
#[ignore = "writes pictures of the Drawing aids to DRAWING_AIDS_SHOTS, for a person to look at"]
fn a_look_at_the_drawing_aids() {
    let dir = std::path::PathBuf::from(std::env::var_os("DRAWING_AIDS_SHOTS").expect("DRAWING_AIDS_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    for theme in ["light", "dark"] {
        let textures = Textures::default();
        let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None)
            .with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
        let mut w = fast_window_with(app, [1100.0, 800.0], textures.clone());
        w.rest();
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{theme}-{name}.png")), paint(w, &textures));
        for (tool, name, end) in [("tool.line", "line-pulled-to-45", (4.3, 4.2)), ("tool.rectangle", "square", (6.3, 4.2))] {
            run_command(&mut w, tool, json!({}));
            w.state_mut().select(&[]);
            w.rest();
            let start = if name == "square" { (5.0, 3.0) } else { (3.0, 3.0) };
            press_and_move(&mut w, start, end, Modifiers::NONE);
            w.step();
            shot(&w, name);
            let spot = at(&w, end.0, end.1);
            button(&mut w, spot, false);
            w.rest();
        }
        run_command(&mut w, "window.snapGlue", json!({"tab": "General"}));
        w.rest();
        shot(&w, "snap-and-glue");
        press(&mut w, "snapglue.option.snap");
        w.rest();
        shot(&w, "snap-and-glue-snap-clear");
        run_command(&mut w, "window.snapGlue", json!({"close": true}));
    }
}

/// A window like [`plain`] whose frames can be written as pictures, in the look `theme`.
fn pictured(textures: &Textures, theme: &str) -> Window {
    let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None)
        .with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
    let mut w = fast_window_with(app, [1100.0, 800.0], textures.clone());
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    run_command(&mut w, "window.theme", json!({"theme": theme}));
    run_command(&mut w, "snap.set", json!({"grid": false, "ruler": false, "guides": false, "dynamic_grid": false}));
    w
}

/// Pictures of an end where a direction meets a guide, and of an end that a side of a shape holds, in both looks, written to the folder `DRAWING_AIDS_SHOTS` names.
/// Not a test of anything.
#[test]
#[ignore = "writes pictures of what holds an end before the Drawing aids to DRAWING_AIDS_SHOTS, for a person to look at"]
fn a_look_at_what_holds_an_end() {
    let dir = std::path::PathBuf::from(std::env::var_os("DRAWING_AIDS_SHOTS").expect("DRAWING_AIDS_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    for theme in ["light", "dark"] {
        let textures = Textures::default();
        let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{theme}-{name}.png")), paint(w, &textures));

        let mut w = pictured(&textures, theme);
        run_command(&mut w, "snap.set", json!({"guides": true}));
        w.state_mut().execute("guide.add", &json!({"page": 1, "orientation": "vertical", "at": 5.0})).unwrap();
        w.rest();
        run_command(&mut w, "tool.line", json!({}));
        press_and_move(&mut w, (3.0, 3.0), (5.03, 5.1), Modifiers::NONE);
        w.step();
        shot(&w, "end-on-a-guide-at-45");

        let mut w = pictured(&textures, theme);
        run_command(&mut w, "snap.set", serde_json::from_str(GEOMETRY_ALONE).unwrap());
        w.state_mut().execute("shape.draw", &json!({"tool": "rectangle", "page": 1, "points": [[4.5, 3.08], [5.5, 4.0]]})).unwrap();
        w.rest();
        run_command(&mut w, "tool.line", json!({}));
        w.state_mut().select(&[]);
        w.rest();
        press_and_move(&mut w, (3.0, 3.0), (5.0, 3.1), Modifiers::NONE);
        w.step();
        shot(&w, "end-on-a-side");
    }
}
