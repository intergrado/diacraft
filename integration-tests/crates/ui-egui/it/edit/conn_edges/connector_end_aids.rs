//! Drawing aids hold an end of a straight line or straight connector dragged later with the Pointer tool, as they hold a drawn end: the
//! nearest of eight directions from the other end within 12 screen pixels, with a dotted line, while Snap and Drawing aids are on.

use diacraft_doc::{CellAddr, Owner, Resolver, SheetRef};
use diacraft_ui_egui::theme::Tokens;
use egui::{Modifiers, Pos2, Shape};
use serde_json::json;

use crate::edit::select_look::selection_look::painted;
use crate::edit::text::editing::{at, edit_window, hold};
use crate::support::{Rest, Window, button, move_to, run_command};

/// The screen points of an inch at 100%.
const PPI: f64 = 96.0;

fn near(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < 2.0e-3 && (a.1 - b.1).abs() < 2.0e-3
}

/// Snap on and every box of Snap to clear; the grid, ruler, guides and dynamic grid off; Glue as the window has it.
fn clear_snap(w: &mut Window) {
    run_command(
        w,
        "snap.set",
        json!({
            "snap": true,
            "ruler": false,
            "grid": false,
            "guides": false,
            "snap_handles": false,
            "snap_vertices": false,
            "snap_connection_points": false,
            "snap_geometry": false,
            "alignment_box": false,
            "snap_extensions": false,
            "intersections": false,
            "dynamic_grid": false,
        }),
    );
}

/// A window on a line from (2, 3) to (5, 3) inches, selected with the Pointer tool, with Snap's boxes clear.
fn line_window() -> (Window, u32) {
    let mut w = edit_window([1280.0, 900.0]);
    let answer = w.state_mut().execute("shape.draw", &json!({"page": 1, "tool": "line", "points": [[2.0, 3.0], [5.0, 3.0]]})).unwrap();
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    w.rest();
    clear_snap(&mut w);
    run_command(&mut w, "tool.pointer", json!({}));
    w.state_mut().select(&[id]);
    w.rest();
    (w, id)
}

/// The begin and the end of shape `id`, in paper inches.
fn ends(w: &Window, id: u32) -> ((f64, f64), (f64, f64)) {
    let doc = w.state().session().document().unwrap();
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(doc.pages.get(0).unwrap().id), id).unwrap());
    let number = |cell: &str| {
        Resolver::new(doc)
            .resolve(&sheet, &CellAddr::direct(cell))
            .and_then(|found| found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()))
            .unwrap_or(f64::NAN)
    };
    ((number("BeginX"), number("BeginY")), (number("EndX"), number("EndY")))
}

/// A connector in the style `style` from `from` to `to`, in paper inches. → its `ID`.
fn add_connector(w: &mut Window, style: &str, from: (f64, f64), to: (f64, f64)) -> u32 {
    let answer =
        w.state_mut().execute("connector.add", &json!({"page": 1, "from": {"x": from.0, "y": from.1}, "to": {"x": to.0, "y": to.1}})).unwrap();
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    run_command(w, "connector.style", json!({"style": style, "ids": [id]}));
    w.rest();
    id
}

/// Presses the end of `id` at `from`, drags with `modifiers` held to `to`, and stops with the button still down. → the pointer's screen place.
fn press_end(w: &mut Window, id: u32, from: (f64, f64), to: (f64, f64), modifiers: Modifiers) -> Pos2 {
    w.state_mut().select(&[id]);
    w.rest();
    let (a, b) = (at(w, from.0, from.1), at(w, to.0, to.1));
    for _ in 0..3 {
        move_to(w, a);
    }
    hold(w, modifiers);
    button(w, a, true);
    for step in 1..5 {
        move_to(w, a + (b - a) * (step as f32 / 5.0));
    }
    move_to(w, b);
    w.step();
    b
}

/// Lets go of the button at `spot` and lets the window come to rest.
fn let_go(w: &mut Window, spot: Pos2) {
    button(w, spot, false);
    hold(w, Modifiers::NONE);
    w.rest();
}

/// Where the end that the drag holds is shown, in paper inches.
fn preview_end(w: &Window) -> (f64, f64) {
    w.state().drag_preview().and_then(|preview| preview.end).expect("the dragged end is previewed")
}

#[test]
fn a_dragged_end_let_go_5_and_10_pixels_above_level_returns_to_level() {
    let (mut w, id) = line_window();
    for pixels in [5.0, 10.0] {
        let pointer = (5.0, 3.0 + pixels / PPI);
        let spot = press_end(&mut w, id, (5.0, 3.0), pointer, Modifiers::NONE);
        assert!(near(preview_end(&w), (5.0, 3.0)), "{pixels} pixels above level: the preview ends on the level: {:?}", preview_end(&w));
        let_go(&mut w, spot);
        let (begin, end) = ends(&w, id);
        assert!(near(begin, (2.0, 3.0)) && near(end, (5.0, 3.0)), "{pixels} pixels above level: {begin:?} {end:?}");
    }
}

#[test]
fn a_dragged_end_let_go_at_5_6_0625_lands_on_the_45_degree_direction() {
    let (mut w, id) = line_window();
    let pointer = (5.0, 6.0625);
    let spot = press_end(&mut w, id, (5.0, 3.0), pointer, Modifiers::NONE);
    assert!(near(preview_end(&w), (5.03125, 6.03125)), "the preview ends on the direction: {:?}", preview_end(&w));
    let_go(&mut w, spot);
    let (begin, end) = ends(&w, id);
    assert!(near(begin, (2.0, 3.0)) && near(end, (5.03125, 6.03125)), "{begin:?} {end:?}");
    assert!(((end.1 - 3.0) - (end.0 - 2.0)).abs() < 1.0e-6, "the end is on the 45 degree direction: {end:?}");
}

#[test]
fn with_drawing_aids_off_or_alt_a_dragged_end_stays_where_it_was_let_go() {
    let pointer = (5.0, 3.0 + 6.0 / PPI);
    for (what, off, modifiers) in [("drawing aids off", true, Modifiers::NONE), ("Alt", false, Modifiers::ALT)] {
        let (mut w, id) = line_window();
        // With the aids on, the same place pulls the end to level.
        let spot = press_end(&mut w, id, (5.0, 3.0), pointer, Modifiers::NONE);
        assert!(near(preview_end(&w), (5.0, 3.0)), "{what}: the control ends on the level: {:?}", preview_end(&w));
        let_go(&mut w, spot);
        if off {
            run_command(&mut w, "window.drawingAids", json!({"on": false}));
            w.rest();
        }
        let spot = press_end(&mut w, id, (5.0, 3.0), pointer, modifiers);
        assert!(near(preview_end(&w), pointer), "{what}: the preview ends where the pointer is: {:?}", preview_end(&w));
        let_go(&mut w, spot);
        let (begin, end) = ends(&w, id);
        assert!(near(begin, (2.0, 3.0)) && near(end, pointer), "{what}: {begin:?} {end:?}");
    }
}

#[test]
fn the_left_end_of_a_line_is_pulled_onto_its_direction_too() {
    let (mut w, id) = line_window();
    let pointer = (2.0, 3.0 + 5.0 / PPI);
    let spot = press_end(&mut w, id, (2.0, 3.0), pointer, Modifiers::NONE);
    assert!(near(preview_end(&w), (2.0, 3.0)), "the preview ends on the level: {:?}", preview_end(&w));
    let_go(&mut w, spot);
    let (begin, end) = ends(&w, id);
    assert!(near(begin, (2.0, 3.0)) && near(end, (5.0, 3.0)), "{begin:?} {end:?}");
}

#[test]
fn an_end_let_go_on_a_connection_point_glues_there_and_is_not_pulled() {
    let (mut w, id) = line_window();
    run_command(&mut w, "snap.set", json!({"snap": false}));
    let height = diacraft_engine::stencil::find_master("rectangle").unwrap().height;
    let point = (5.0, 6.0 + 6.0 / PPI);
    let center_y = point.1 + height / 2.0;
    let answer = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 5.0, "y": center_y})).unwrap();
    let rectangle = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    w.rest();
    clear_snap(&mut w);
    let (px, py, index) = {
        let doc = w.state().session().document().unwrap();
        let points: Vec<(f64, f64, u32)> =
            diacraft_engine::draw::connection_points(doc, 1, rectangle).into_iter().map(|p| (p.x, p.y, p.index)).collect();
        points
            .iter()
            .copied()
            .min_by(|a, b| (a.0 - point.0).hypot(a.1 - point.1).total_cmp(&(b.0 - point.0).hypot(b.1 - point.1)))
            .expect("the rectangle has connection points")
    };
    assert!(near((px, py), point), "the rectangle's point is at {point:?}, not ({px}, {py})");
    let spot = press_end(&mut w, id, (5.0, 3.0), (px, py), Modifiers::NONE);
    let preview = w.state().drag_preview().unwrap();
    assert!(near(preview.end.unwrap(), (px, py)), "the preview ends on the connection point: {:?}", preview.end);
    assert_eq!(preview.end_glued, Some((rectangle, Some(index))), "the point would hold the end");
    let_go(&mut w, spot);
    let (_, end) = ends(&w, id);
    assert!(near(end, (px, py)), "the end is glued there: {end:?}");
    let glued = w.state().session().document().unwrap().pages.get(0).unwrap().connects.iter().any(|c| c.from_sheet == id && c.to_sheet == rectangle);
    assert!(glued, "a connection holds the end to the rectangle");
}

#[test]
fn a_straight_connector_is_pulled_and_a_routed_one_is_not() {
    let mut w = edit_window([1280.0, 900.0]);
    let straight = add_connector(&mut w, "straight", (2.0, 3.0), (5.0, 3.0));
    let routed = add_connector(&mut w, "right_angle", (2.0, 5.0), (5.0, 4.2));
    clear_snap(&mut w);
    w.rest();
    let pointer = (5.0, 6.0625);
    let spot = press_end(&mut w, straight, (5.0, 3.0), pointer, Modifiers::NONE);
    assert!(near(preview_end(&w), (5.03125, 6.03125)), "the straight connector's end is pulled: {:?}", preview_end(&w));
    let_go(&mut w, spot);
    let (begin, end) = ends(&w, straight);
    assert!(near(begin, (2.0, 3.0)) && near(end, (5.03125, 6.03125)), "{begin:?} {end:?}");
    let pointer = (5.0, 5.0 + 6.0 / PPI);
    let spot = press_end(&mut w, routed, (5.0, 4.2), pointer, Modifiers::NONE);
    assert!(near(preview_end(&w), pointer), "the routed connector's end is not pulled: {:?}", preview_end(&w));
    let_go(&mut w, spot);
    let (_, end) = ends(&w, routed);
    assert!(near(end, pointer), "the routed connector's end stays where let go: {end:?}");
}

#[test]
fn a_guide_and_a_direction_hold_a_dragged_end_together() {
    let (mut w, id) = line_window();
    run_command(&mut w, "snap.set", json!({"guides": true}));
    let answer = w.state_mut().execute("guide.add", &json!({"page": 1, "orientation": "vertical", "at": 5.0})).unwrap();
    let guide = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    w.rest();
    let pointer = (5.03, 6.1);
    let spot = press_end(&mut w, id, (5.0, 3.0), pointer, Modifiers::NONE);
    assert!(near(preview_end(&w), (5.0, 6.0)), "the preview ends where the direction meets the guide: {:?}", preview_end(&w));
    let_go(&mut w, spot);
    let (begin, end) = ends(&w, id);
    assert!(near(begin, (2.0, 3.0)) && near(end, (5.0, 6.0)), "{begin:?} {end:?}");
    let held = w.state().session().document().unwrap().pages.get(0).unwrap().connects.iter().any(|c| c.from_sheet == id && c.to_sheet == guide);
    assert!(held, "the guide holds the end where the direction meets it");
}

/// Catches a release that snaps the end once more, so that the ruler takes it off the direction the preview showed.
#[test]
fn an_end_where_a_direction_meets_a_guide_is_let_go_there_with_the_ruler_on() {
    let (mut w, id) = line_window();
    run_command(&mut w, "snap.set", json!({"guides": true, "ruler": true}));
    let answer = w.state_mut().execute("guide.add", &json!({"page": 1, "orientation": "vertical", "at": 5.11})).unwrap();
    let guide = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    w.rest();
    let spot = press_end(&mut w, id, (5.0, 3.0), (5.13, 6.16), Modifiers::NONE);
    assert!(near(preview_end(&w), (5.11, 6.11)), "the preview ends where the direction meets the guide: {:?}", preview_end(&w));
    let_go(&mut w, spot);
    let (begin, end) = ends(&w, id);
    assert!(near(begin, (2.0, 3.0)) && near(end, (5.11, 6.11)), "{begin:?} {end:?}");
    let held = w.state().session().document().unwrap().pages.get(0).unwrap().connects.iter().any(|c| c.from_sheet == id && c.to_sheet == guide);
    assert!(held, "the guide holds the end there");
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
fn a_dotted_line_runs_on_past_a_dragged_pulled_end() {
    let t = Tokens::light();
    let (mut w, id) = line_window();
    let pointer = (5.0, 3.0 + 6.0 / PPI);
    let spot = press_end(&mut w, id, (5.0, 3.0), pointer, Modifiers::NONE);
    assert!(near(preview_end(&w), (5.0, 3.0)), "the end is pulled: {:?}", preview_end(&w));
    assert!(dots_past(&w, &t, (2.0, 3.0), (5.0, 3.0)) >= 5, "the direction shows past the end");
    let_go(&mut w, spot);
    assert_eq!(w.state().ui_panics(), 0);
}
