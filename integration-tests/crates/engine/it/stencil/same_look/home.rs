//! What the furniture, appliance, bathroom and cabinet shapes that drew like a neighbor show now, each in the state it drops in, and the items that turn their drawing.
//!
//! Places are shares of the box from its lower left corner. A dash is a stretch of a side that a line covers.

use diacraft_geom::kurbo::{ParamCurveNearest, Point};
use serde_json::json;

use super::reader::Reader;
use super::shell_and_office::{Dropped, assert_mirrored, hide_arms};

/// The corners of the box, from the lower left round.
const CORNERS: [(f64, f64); 4] = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];

/// The dashes along the straight run from `a` to `b`: the stretches of it that a line covers.
fn dashes_along(shape: &Dropped, a: (f64, f64), b: (f64, f64)) -> usize {
    const STEPS: u32 = 400;
    let lines = shape.lines();
    let segments: Vec<_> = lines.iter().flat_map(|path| path.segments()).collect();
    let mut found = 0;
    let mut on = false;
    for step in 0..=STEPS {
        let t = f64::from(step) / f64::from(STEPS);
        let at = Point::new(a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
        let covered = segments.iter().any(|segment| segment.nearest(at, 1e-9).distance_sq <= 0.01 * 0.01);
        found += usize::from(covered && !on);
        on = covered;
    }
    found
}

/// Each side of `shape` from one of `points` to the next, the last back to the first, holds its number of dashes.
fn dashed(shape: &Dropped, points: &[(f64, f64)], counts: &[usize]) {
    assert_eq!(points.len(), counts.len(), "{}", shape.name);
    for (i, (&a, &want)) in points.iter().zip(counts).enumerate() {
        let b = points[(i + 1) % points.len()];
        assert_eq!(dashes_along(shape, a, b), want, "{}: dashes from {a:?} to {b:?}", shape.name);
    }
}

/// The body is filled and draws no line of its own, so that only the dashes are seen.
fn body_has_no_line(shape: &Dropped) {
    let doc = shape.session.document().unwrap();
    let drawing = Reader::new(doc, &shape.shapes).drawing();
    let filled: Vec<bool> = drawing.strokes().iter().filter(|stroke| stroke.fill).map(|stroke| stroke.line).collect();
    assert!(!filled.is_empty() && !filled.contains(&true), "{}: the filled sections draw lines: {filled:?}", shape.name);
}

/// Runs the menu item `row` and asserts that the figure is turned over, about the pin, in the direction that sets `cell`.
fn turns(shape: &mut Dropped, row: &str, cell: &str) {
    let across_x = cell == "FlipX";
    let (before, pin) = (shape.on_page(), shape.cell(if across_x { "PinX" } else { "PinY" }));
    shape.run("shape.run_action", json!({"row": row}));
    assert_eq!(shape.cell(cell), 1.0, "{}: {row}", shape.name);
    assert_mirrored(&before, &shape.on_page(), pin, across_x, &shape.name);
}

#[test]
fn a_chair_is_a_square_seat_with_a_back_bar_and_no_arms() {
    for stencil in ["furniture", "furniture-classic", "crime-scene-indoor"] {
        let chair = Dropped::new(stencil, "chair");
        chair.block(0.0, 0.0, 1.0, 0.76);
        chair.block(0.0, 0.86, 1.0, 1.0);
        chair.clear((0.14, 0.4));
        chair.clear((0.5, 0.81));
    }
}

#[test]
fn a_recliner_is_a_closed_armchair_with_a_footrest_line_two_back_lines_and_a_lever() {
    for stencil in ["furniture", "furniture-classic", "crime-scene-indoor"] {
        let mut recliner = Dropped::new(stencil, "recliner");
        recliner.line((0.14, 0.18), (0.76, 0.18));
        recliner.line((0.05, 0.76), (0.85, 0.76));
        recliner.line((0.05, 0.9), (0.85, 0.9));
        recliner.line((1.0, 0.34), (1.0, 0.56));
        recliner.block(0.02, 0.1, 0.14, 0.7);
        recliner.block(0.76, 0.1, 0.88, 0.7);
        hide_arms(&mut recliner);
        assert!(!recliner.has_box(0.02, 0.1, 0.14, 0.7) && !recliner.has_box(0.76, 0.1, 0.88, 0.7), "{stencil}: the arms go");
        recliner.line((0.14, 0.18), (0.76, 0.18));
        // The armchair beside it keeps its arms and gives them up the same way.
        let mut lounge = Dropped::new(stencil, "lounge-chair");
        lounge.block(0.02, 0.1, 0.14, 0.75);
        hide_arms(&mut lounge);
        assert!(!lounge.has_box(0.02, 0.1, 0.14, 0.75), "{stencil}: the arms of the armchair go");
    }
}

#[test]
fn a_love_seat_has_the_back_the_arms_and_two_cushions_that_meet_in_the_middle() {
    // Seen from above with its back to the left: two cushions meet in the middle, before the line of the back.
    for (stencil, back, cushions) in
        [("furniture", (0.2, 0.115, 0.885), (0.2, 0.092, 0.907, 0.908)), ("crime-scene-indoor", (0.172, 0.125, 0.875), (0.188, 0.087, 0.953, 0.913))]
    {
        let seat = Dropped::new(stencil, "love-seat");
        let (x0, y0, x1, y1) = cushions;
        seat.block(x0, 0.5, x1, y1);
        seat.block(x0, y0, x1, 0.5);
        seat.line((back.0, back.1), (back.0, back.2));
        // A sofa for three has a line at a third of the length.
        seat.clear((0.4, 0.366_667));
        seat.clear((0.4, 0.633_333));
    }
}

#[test]
fn a_desk_has_a_pedestal_with_a_drawer_at_each_end_of_its_front() {
    for stencil in ["furniture", "furniture-classic", "crime-scene-indoor"] {
        let desk = Dropped::new(stencil, "desk");
        desk.block(0.0, 0.0, 0.3, 0.6);
        desk.block(0.7, 0.0, 1.0, 0.6);
        desk.line((0.0, 0.34), (0.3, 0.34));
        desk.line((0.7, 0.34), (1.0, 0.34));
        desk.clear((0.5, 0.34));
    }
}

#[test]
fn a_mini_bar_has_a_counter_line_inside_its_edge_and_a_round_mark() {
    let bar = Dropped::new("furniture", "mini-bar");
    bar.block(0.12, 0.12, 0.88, 0.88);
    for at in [(0.375, 0.5), (0.625, 0.5), (0.5, 0.6), (0.5, 0.4)] {
        bar.through(at);
    }
    bar.clear((0.5, 0.5));
    bar.clear((0.06, 0.2));
}

#[test]
fn a_night_stand_has_a_round_knob_at_its_front_and_no_line_across() {
    for stencil in ["furniture", "furniture-classic", "crime-scene-indoor"] {
        let stand = Dropped::new(stencil, "night-stand");
        for at in [(0.38, 0.22), (0.62, 0.22), (0.5, 0.34), (0.5, 0.1)] {
            stand.through(at);
        }
        stand.clear((0.5, 0.22));
        stand.clear((0.1, 0.2));
    }
}

#[test]
fn a_tv_unit_has_its_screen_as_a_thin_bar_on_a_short_foot() {
    for stencil in ["furniture", "crime-scene-indoor"] {
        let unit = Dropped::new(stencil, "tv-unit");
        unit.block(0.28, 0.15, 0.46, 0.85);
        unit.block(0.46, 0.4, 0.78, 0.6);
        unit.clear((0.1, 0.2));
    }
}

#[test]
fn a_refrigerator_has_a_long_upright_stroke_its_door_line_a_handle_in_front_and_a_hinge_square() {
    let classic = ["refrg-1", "refrg-2", "refrg-3"].map(|m| ("appliances-classic", m));
    for (stencil, master) in [("appliances", "refrigerator")].into_iter().chain(classic) {
        let fridge = Dropped::new(stencil, master);
        // The stroke stops short of the back and of the door line, so that it cuts off no part of the face.
        fridge.line((0.75, 0.4), (0.75, 0.9));
        fridge.block(0.0, 0.14, 1.0, 1.0);
        fridge.line((0.0, 0.28), (1.0, 0.28));
        fridge.block(0.72, 0.0, 0.84, 0.14);
        fridge.block(0.06, 0.16, 0.2, 0.26);
    }
}

#[test]
fn pedestal_sink_1_is_a_round_basin_before_a_narrower_foot_with_no_box() {
    for stencil in ["bath-kitchen", "bath-kitchen-classic"] {
        let sink = Dropped::new(stencil, "pedestal-sink-1");
        sink.block(0.325, 0.6, 0.675, 1.0);
        for at in [(0.0, 0.4), (1.0, 0.4), (0.5, 0.0), (0.5, 0.8)] {
            sink.through(at);
        }
        sink.clear((0.0, 0.0));
        sink.clear((0.0, 1.0));
    }
    let sink = Dropped::new("crime-scene-indoor", "pedestal-sink-1");
    sink.block(0.347, 0.767, 0.653, 0.953);
    sink.block(0.02, 0.023, 0.98, 0.814);
    sink.block(0.163, 0.163, 0.837, 0.674);
    sink.clear((0.0, 0.0));
    sink.clear((0.0, 1.0));
}

#[test]
fn the_wall_hung_sinks_have_a_bold_wall_line_a_basin_with_a_flat_back_and_a_tap_mark() {
    for master in ["wall-hung-sink-1", "wall-hung-sink-2"] {
        let sink = Dropped::new("bath-kitchen", master);
        sink.block(0.0, 0.88, 1.0, 1.0);
        sink.line((0.1, 0.88), (0.1, 0.5));
        sink.line((0.9, 0.5), (0.9, 0.88));
        sink.through((0.5, 0.0));
        sink.line((0.5, 0.88), (0.5, 0.62));
        sink.clear((0.0, 0.0));
    }
}

#[test]
fn flip_orientation_turns_the_new_sinks() {
    const SINKS: [(&str, &str); 3] =
        [("bath-kitchen", "wall-hung-sink-1"), ("bath-kitchen", "wall-hung-sink-2"), ("bath-kitchen-classic", "pedestal-sink-1")];
    for (stencil, master) in SINKS {
        let mut sink = Dropped::new(stencil, master);
        // The foot of the pedestal sink and the wall line of the wall hung sinks.
        if master == "pedestal-sink-1" {
            sink.block(0.325, 0.6, 0.675, 1.0);
        } else {
            sink.block(0.0, 0.88, 1.0, 1.0);
        }
        turns(&mut sink, "FlipOrientation", "FlipX");
    }
}

#[test]
fn a_wall_cabinet_draws_dashes_where_the_base_cabinet_draws_lines_but_the_wall_corner_is_in_full_lines() {
    for stencil in ["cabinets", "cabinets-classic"] {
        for master in ["wall-1", "wall-2"] {
            let cabinet = Dropped::new(stencil, master);
            dashed(&cabinet, &CORNERS, &[5, 5, 5, 5]);
            assert_eq!(dashes_along(&cabinet, (0.0, 0.0), (1.0, 1.0)), 6, "{stencil}.{master}");
            body_has_no_line(&cabinet);
        }
        for master in ["wall-blind-corner-1", "wall-blind-corner-2", "wall-blind-peninsula"] {
            let blind = Dropped::new(stencil, master);
            dashed(&blind, &CORNERS, &[5, 5, 5, 5]);
            assert_eq!(dashes_along(&blind, (0.5, 0.0), (0.5, 1.0)), 5, "{stencil}.{master}: the blind part");
            assert_eq!(dashes_along(&blind, (0.0, 0.1), (0.5, 0.1)), 3, "{stencil}.{master}: the front line");
            body_has_no_line(&blind);
        }
        let angle = Dropped::new(stencil, "wall-angle-cabinet");
        dashed(&angle, &[(0.0, 0.0), (1.0, 0.0), (1.0, 0.6), (0.6, 1.0), (0.0, 1.0)], &[5, 3, 3, 3, 5]);
        body_has_no_line(&angle);
        // The Wall corner is in full lines, cut at the upper right in the current stencil and at the lower right in the older one (M18).
        let cut = if stencil == "cabinets" {
            [(0.0, 0.0), (1.0, 0.0), (1.0, 0.292_893), (0.292_893, 1.0), (0.0, 1.0)]
        } else {
            [(0.0, 0.0), (0.5, 0.0), (1.0, 0.5), (1.0, 1.0), (0.0, 1.0)]
        };
        dashed(&Dropped::new(stencil, "wall-corner"), &cut, &[1, 1, 1, 1, 1]);
        // The base cabinets beside them stay solid.
        dashed(&Dropped::new(stencil, "base-1"), &CORNERS, &[1, 1, 1, 1]);
        dashed(&Dropped::new(stencil, "base-blind-corner"), &CORNERS, &[1, 1, 1, 1]);
    }
}

#[test]
fn a_wall_end_shelf_is_a_dashed_half_round_on_its_attaching_side() {
    for stencil in ["cabinets", "cabinets-classic"] {
        let shelf = Dropped::new(stencil, "wall-end-shelf");
        assert_eq!(dashes_along(&shelf, (0.0, 0.0), (1.0, 0.0)), 4, "{stencil}: the side it hangs by");
        // The half round reaches the middle of the far side, and no line cuts it off there.
        shelf.through((0.5, 1.0));
        shelf.clear((0.0, 1.0));
        shelf.clear((1.0, 1.0));
        body_has_no_line(&shelf);
    }
}

#[test]
fn the_wall_peninsulas_are_dashed_and_open_at_the_middle_of_their_long_sides() {
    for master in ["wall-peninsula-1", "wall-peninsula-2"] {
        // Upright in Cabinets, level in the classic stencil: the long sides are the ones left open.
        let upright = Dropped::new("cabinets", master);
        dashed(&upright, &CORNERS, &[3, 4, 3, 4]);
        upright.clear((0.0, 0.5));
        upright.clear((1.0, 0.5));
        upright.through((0.5, 0.0));
        body_has_no_line(&upright);
        let level = Dropped::new("cabinets-classic", master);
        dashed(&level, &CORNERS, &[4, 3, 4, 3]);
        level.clear((0.5, 0.0));
        level.clear((0.5, 1.0));
        level.through((0.0, 0.5));
        body_has_no_line(&level);
    }
}

#[test]
fn flip_depth_and_flip_width_turn_the_dashed_cabinets() {
    for stencil in ["cabinets", "cabinets-classic"] {
        let mut shelf = Dropped::new(stencil, "wall-end-shelf");
        shelf.through((0.5, 1.0));
        turns(&mut shelf, "FlipDepth", "FlipY");
        let mut blind = Dropped::new(stencil, "wall-blind-corner-1");
        assert_eq!(dashes_along(&blind, (0.5, 0.0), (0.5, 1.0)), 5, "{stencil}");
        turns(&mut blind, "FlipWidth", "FlipX");
        turns(&mut blind, "FlipDepth", "FlipY");
    }
}

#[test]
fn peninsula_end_shelf_has_both_corners_of_its_open_end_rounded() {
    // The corners have the radius 0.11 of width plus height: the middle of each lies 0.29 of it from the two sides.
    for (stencil, x, y) in [("cabinets", 0.0483, 0.0966), ("cabinets-classic", 0.0967, 0.0483)] {
        let mut shelf = Dropped::new(stencil, "peninsula-end-shelf");
        for at in [(x, y), (x, 1.0 - y), (1.0, 0.0), (1.0, 1.0), (1.0, 0.5)] {
            shelf.through(at);
        }
        shelf.clear((0.0, 0.0));
        shelf.clear((0.0, 1.0));
        turns(&mut shelf, "FlipWidth", "FlipX");
    }
}
