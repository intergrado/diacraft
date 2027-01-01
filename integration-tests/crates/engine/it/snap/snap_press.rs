//! What stops a press of an arrow key: the next place where a side of the shape comes to a tick of the ruler or a line of the grid, whichever is snapped
//! to, or a guide. Lines and places of other shapes and of the page do not. The drawing is a 20 by 20 inch page in fractional inches, at 100 %.

use diacraft_engine::Session;
use diacraft_engine::snap::Axis;
use diacraft_engine::snap::guides::add_guide;
use serde_json::{Value, json};

use super::snap_library_settings::{box_in, close, page_of_shapes, rect, session_of};
use crate::run;

/// One Fine tick at 100 % in inches: 3 pixels.
const TICK: f64 = 1.0 / 32.0;

const MM: f64 = 1.0 / 25.4;

/// A session with the shapes in `units` and the snap settings `settings`, the grid and the ruler off before them.
fn drawing(shapes: Vec<diacraft_testkit::build::ShapeBuilder>, units: &str, settings: Value) -> Session {
    let mut s = session_of(page_of_shapes(shapes));
    run(&mut s, "page.units", json!({"units": units}));
    run(&mut s, "snap.set", settings);
    s
}

/// One press of the arrow key to the right on shape 1 at `zoom` points to an inch, with the tick taken from the zoom.
fn press_at(s: &mut Session, zoom: f64) -> Value {
    run(s, "shape.move", json!({"ids": [1], "dx": 1.0, "dy": 0.0, "snap": {"zoom": zoom, "nudge": {}}}))
}

/// The left side of shape 1 after a press at 100 %.
fn left_after_a_press(s: &mut Session) -> f64 {
    let answer = press_at(s, 96.0);
    let left = box_in(s, 1).x0;
    assert!(left > 0.0, "{answer}");
    left
}

/// A fixed grid with a line every `spacing` from the page's corner.
fn grid_every(s: &mut Session, spacing: &str) {
    let cell = |name: &str, formula: &str| json!({"page": 1, "cell": name, "formula": formula});
    let writes = [cell("XGridDensity", "0"), cell("YGridDensity", "0"), cell("XGridSpacing", spacing), cell("YGridSpacing", spacing)];
    run(s, "sheet.set_cells", json!({ "writes": writes }));
}

#[test]
fn with_ruler_subdivisions_ticked_a_press_takes_a_side_to_the_next_drawn_tick() {
    let mut s = drawing(vec![rect(1, 2.0, 4.0, 3.0, 5.0)], "IN_F", json!({"ruler": true}));
    for presses in 1..=3 {
        let left = left_after_a_press(&mut s);
        assert!(close(left, 2.0 + f64::from(presses) * TICK, 1e-9), "press {presses}: {left}");
    }
    // From 4.01 inch: to 4.031 and then 4.062.
    let mut s = drawing(vec![rect(1, 4.01, 4.0, 5.01, 5.0)], "IN_F", json!({"ruler": true}));
    let answer = press_at(&mut s, 96.0);
    assert!(close(box_in(&s, 1).x0, 4.03125, 1e-9), "{answer}");
    let hit = &answer["snap"]["hits"][0];
    assert_eq!((hit["target"].clone(), hit["anchor"].clone(), hit["axis"].clone()), (json!("ruler"), json!("low"), json!("x")), "{answer}");
    assert!(close(left_after_a_press(&mut s), 4.0625, 1e-9));
}

/// At 50 % a metric ruler numbers every 20 mm and ticks every 10 mm.
#[test]
fn the_sides_and_the_middle_of_the_shape_count() {
    // 25 mm wide with its pin at 100 mm: the left side, at 87.5, comes to 90 after 2.5 mm, before the right side, at 112.5, and the middle come to a tick.
    let mut s = drawing(vec![rect(1, 87.5 * MM, 4.0, 112.5 * MM, 5.0)], "MM", json!({"ruler": true}));
    press_at(&mut s, 48.0);
    assert!(close(box_in(&s, 1).x0, 90.0 * MM, 1e-9), "{:?}", box_in(&s, 1));
    // 10 mm wide from 90 to 100: its middle, at 95, is half way between two ticks, and it goes half a tick.
    let mut s = drawing(vec![rect(1, 90.0 * MM, 4.0, 100.0 * MM, 5.0)], "MM", json!({"ruler": true}));
    let answer = press_at(&mut s, 48.0);
    assert!(close(box_in(&s, 1).x0, 95.0 * MM, 1e-9), "{:?}", box_in(&s, 1));
    assert_eq!(answer["snap"]["hits"][0]["anchor"], json!("middle"), "{answer}");
}

/// The page's x and y in mm of shape 1's sides and middle, after one press toward (`dx`, `dy`) at 100 %.
fn middle_after_a_press(s: &mut Session, dx: f64, dy: f64) -> (f64, f64) {
    run(s, "shape.move", json!({"ids": [1], "dx": dx, "dy": dy, "snap": {"zoom": 96.0, "nudge": {}}}));
    let at = box_in(s, 1);
    ((at.x0 + at.x1) / 2.0 / MM, (at.y0 + at.y1) / 2.0 / MM)
}

/// At 100 % a metric ruler ticks every 5 mm, and the nearest of the two sides and the middle that comes to a tick stops the press, across and up.
#[test]
fn a_press_goes_to_the_tick_a_side_or_the_middle_comes_to_first() {
    for (from, width, stops) in [(100.0, 25.0, vec![102.5, 105.0]), (101.0, 24.0, vec![102.0, 103.0, 105.0])] {
        let (low, high) = ((from - width / 2.0) * MM, (from + width / 2.0) * MM);
        let mut across = drawing(vec![rect(1, low, 4.0, high, 5.0)], "MM", json!({"ruler": true}));
        let mut up = drawing(vec![rect(1, 4.0, low, 5.0, high)], "MM", json!({"ruler": true}));
        for want in stops {
            let x = middle_after_a_press(&mut across, 1.0, 0.0).0;
            let y = middle_after_a_press(&mut up, 0.0, 1.0).1;
            assert!(close(x, want, 1e-9) && close(y, want, 1e-9), "{width} mm wide from {from}: {x} and {y}, not {want}");
        }
    }
}

/// The same for a line of the grid: a press stops where the middle of the shape comes to one, when that is the nearest.
#[test]
fn a_press_goes_to_the_grid_line_the_middle_comes_to_first() {
    let mut s = drawing(vec![rect(1, 2.4, 4.0, 3.5, 5.0)], "IN_F", json!({"grid": true}));
    grid_every(&mut s, "1 in");
    let left = left_after_a_press(&mut s);
    assert!(close(left, 2.45, 1e-9), "the middle, 2.95, comes to 3: {left}");
}

/// A drag with Ruler subdivisions alone stops at every drawn tick, 1/32 in with Fine at 100 %, 1/16 with Normal and 1/8 with Coarse.
#[test]
fn a_drag_with_ruler_subdivisions_alone_stops_at_the_drawn_ticks() {
    for (density, tick) in [("32", 1.0 / 32.0), ("16", 1.0 / 16.0), ("8", 1.0 / 8.0)] {
        let mut s = drawing(vec![rect(1, 2.0, 4.0, 3.0, 5.0)], "IN_F", json!({"ruler": true}));
        let cell = |name: &str| json!({"page": 1, "cell": name, "formula": density});
        run(&mut s, "sheet.set_cells", json!({"writes": [cell("XRulerDensity"), cell("YRulerDensity")]}));
        // Let go 0.3 of a tick past the second: it stands on the second.
        run(&mut s, "shape.move", json!({"ids": [1], "dx": 2.3 * tick, "dy": 0.0, "snap": {"zoom": 96.0}}));
        let left = box_in(&s, 1).x0;
        assert!(close(left, 2.0 + 2.0 * tick, 1e-9), "density {density}: {left}");
    }
}

#[test]
fn the_grid_alone_takes_a_side_to_its_next_line_however_far() {
    let mut s = drawing(vec![rect(1, 2.0, 4.0, 3.0, 5.0)], "IN_F", json!({"grid": true}));
    grid_every(&mut s, "5 in");
    // The right side comes to 5 first, 2 inches on.
    assert!(close(left_after_a_press(&mut s), 4.0, 1e-9));
}

#[test]
fn with_the_grid_and_the_ruler_both_ticked_the_nearer_stops_the_press() {
    for (left, stop, target) in [(2.0, 2.0 + TICK, "ruler"), (2.39, 2.4, "grid")] {
        let mut s = drawing(vec![rect(1, left, 4.0, left + 1.0, 5.0)], "IN_F", json!({"grid": true, "ruler": true}));
        grid_every(&mut s, "0.6 in");
        let answer = press_at(&mut s, 96.0);
        assert!(close(box_in(&s, 1).x0, stop, 1e-9), "from {left}: {:?} {answer}", box_in(&s, 1));
        assert_eq!(answer["snap"]["hits"][0]["target"], json!(target), "{answer}");
    }
}

#[test]
fn lines_and_places_of_other_shapes_do_not_stop_a_press_also_not_within_a_tick() {
    // The left side of shape 2 is 0.01 inch ahead of shape 1's right side, nearer than the tick, and every option of other shapes is on.
    let others = json!({"ruler": true, "alignment_box": true, "dynamic_grid": true, "snap_handles": true, "snap_connection_points": true, "snap_vertices": true});
    let mut s = drawing(vec![rect(1, 2.0, 4.0, 3.0, 5.0), rect(2, 3.01, 4.0, 4.0, 5.0)], "IN_F", others);
    let answer = press_at(&mut s, 96.0);
    assert!(close(box_in(&s, 1).x0, 2.0 + TICK, 1e-9), "{:?} {answer}", box_in(&s, 1));
    assert_eq!(answer["snap"]["hits"][0]["target"], json!("ruler"), "{answer}");
}

#[test]
fn with_neither_ticked_or_snap_off_a_press_goes_one_tick_whatever_stands_ahead() {
    for settings in [json!({"grid": false, "ruler": false}), json!({"snap": false, "grid": true, "ruler": true})] {
        let mut s = drawing(vec![rect(1, 4.01, 4.0, 5.01, 5.0), rect(2, 5.02, 4.0, 6.0, 5.0)], "IN_F", settings.clone());
        press_at(&mut s, 96.0);
        assert!(close(box_in(&s, 1).x0, 4.01 + TICK, 1e-9), "{settings}: {:?}", box_in(&s, 1));
    }
}

#[test]
fn a_guide_stops_a_press_however_far_ahead_it_is() {
    let mut doc = page_of_shapes(vec![rect(1, 2.0, 4.0, 3.0, 5.0)]);
    add_guide(&mut doc, 1, Axis::X, 3.5, 0).unwrap();
    let mut s = session_of(doc);
    run(&mut s, "page.units", json!({"units": "IN_F"}));
    assert!(close(left_after_a_press(&mut s), 2.5, 1e-9), "the right side onto the guide");
}
