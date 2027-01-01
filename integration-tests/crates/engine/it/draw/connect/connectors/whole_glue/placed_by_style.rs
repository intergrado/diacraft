//! What makes a line on two whole shapes take the sides of its routing style, and what does not: a line made, a style given to it or to its page, a reset and a move
//! place its ends anew, a drawing opened keeps them; a line's own style goes before the page's, a curve takes the sides of the right-angle line of its style, an end is on the outline
//! its shape draws, a page's scale carries the small gap and the middle leg along, a way past another shape begins from the new sides, and ends the table does not speak of are
//! placed by the rules they had. `sides_by_style.rs` holds the table itself.

use std::fmt::Write;

use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape, shape_with};
use serde_json::{Value, json};

use crate::draw::connect::connectors::connect_style::{distance_to, drawn};
use crate::draw::connect::connectors::connect_whole::reopened;
use crate::draw::shapes::edit::{doc, drop_shape, id_of, num, route};
use crate::draw::shapes::edit_foreign::{Dir, box_master};
use crate::support::stencil_box::stencil_box;
use crate::{check_session, run};

/// Two boxes of 1 by 0.6 in apart on both axes, the second below the first and to its right: the middles.
const ABOVE: P = (3.0, 8.0);
const BELOW: P = (5.0, 6.0);

/// The line between them of a flowchart that runs down: out of the bottom, across half of 0.375 in below it, into the top.
const DOWNWARD: [P; 4] = [(3.0, 7.7), (3.0, 7.5125), (5.0, 7.5125), (5.0, 6.3)];

/// The line of a right angle: out of the bottom, into the left side.
const ONE_BEND: [P; 3] = [(3.0, 7.7), (3.0, 6.0), (4.5, 6.0)];

type P = (f64, f64);

fn drawing() -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    s
}

/// A box of 1 by 0.6 in with no connection point whose middle is at `at`, or the ellipse that fills it.
fn tool(s: &mut Session, tool: &str, at: P) -> u32 {
    let corners = [[at.0 - 0.5, at.1 - 0.3], [at.0 + 0.5, at.1 + 0.3]];
    id_of(&run(s, "shape.draw", json!({"page": 1, "tool": tool, "points": corners})))
}

/// The stencil's `master` in the box of 1 by 0.6 in whose middle is at `at`, its connection points taken out.
fn bare(s: &mut Session, master: &str, at: P) -> u32 {
    let id = drop_shape(s, master, at.0, at.1);
    run(s, "shape.resize", json!({"id": id, "x": at.0 - 0.5, "y": at.1 - 0.3, "width": 1.0, "height": 0.6}));
    run(s, "sheet.delete_section", json!({"id": id, "section": "Connections"}));
    id
}

/// A connector from the whole of shape `a` to the whole of shape `b`.
fn joined(s: &mut Session, a: u32, b: u32) -> u32 {
    id_of(&run(s, "connector.add", json!({"page": 1, "from": {"id": a}, "to": {"id": b}})))
}

/// The two boxes and the connector between them, on a page whose routing cells are first set by `routing`.
fn pair(routing: &Value) -> (Session, [u32; 3]) {
    let mut s = drawing();
    if !routing.is_null() {
        run(&mut s, "page.set_routing", routing.clone());
    }
    let (a, b) = (tool(&mut s, "rectangle", ABOVE), tool(&mut s, "rectangle", BELOW));
    let c = joined(&mut s, a, b);
    (s, [a, b, c])
}

fn near(a: P, b: P) -> bool {
    (a.0 - b.0).abs() < 1.0e-6 && (a.1 - b.1).abs() < 1.0e-6
}

/// The begin and the end of connector `c`.
fn ends(s: &Session, c: u32) -> [P; 2] {
    let d = doc(s);
    [(num(d, c, "BeginX"), num(d, c, "BeginY")), (num(d, c, "EndX"), num(d, c, "EndY"))]
}

/// Asserts that connector `c` runs along `want`, corner by corner, its ends at the first and the last of them.
#[track_caller]
fn assert_runs(what: &str, s: &Session, c: u32, want: &[P]) {
    let (got, ends) = (route(doc(s), c), ends(s, c));
    assert!(got.len() == want.len() && got.iter().zip(want).all(|(a, b)| near(*a, *b)), "{what}: the line is {got:?}, want {want:?}");
    assert!(near(ends[0], want[0]) && near(ends[1], want[want.len() - 1]), "{what}: the ends are at {ends:?}");
    assert_eq!(check_session(s), Ok(()), "{what}");
}

#[test]
fn the_lines_to_two_shapes_below_one_enter_them_at_their_tops_and_part() {
    let mut s = drawing();
    run(&mut s, "page.set_routing", json!({"style": "flowchart", "direction": "top_to_bottom"}));
    let parent = tool(&mut s, "rectangle", (4.0, 8.0));
    let children = [(3.0, 6.0), (5.0, 6.0)].map(|at| tool(&mut s, "rectangle", at));
    let lines = children.map(|child| joined(&mut s, parent, child));
    for (line, x) in lines.into_iter().zip([3.0, 5.0]) {
        assert_runs("a child's line", &s, line, &[(4.0, 7.7), (4.0, 7.5125), (x, 7.5125), (x, 6.3)]);
    }
}

#[test]
fn a_style_given_to_a_line_puts_its_ends_on_the_sides_of_that_style() {
    let (mut s, [_, _, c]) = pair(&json!(null));
    assert_runs("made on a page with no style", &s, c, &ONE_BEND);
    for (style, direction, want) in [
        ("flowchart", Some("top_to_bottom"), DOWNWARD.to_vec()),
        ("org_chart", Some("bottom_to_top"), vec![(3.0, 7.7), (3.0, 6.4875), (5.0, 6.4875), (5.0, 6.3)]),
        ("tree", Some("left_to_right"), vec![(3.5, 8.0), (4.5, 6.0)]),
        ("simple", Some("top_to_bottom"), vec![(3.0, 7.7), (3.0, 7.0), (5.0, 7.0), (5.0, 6.3)]),
        ("simple", Some("level_first"), vec![(3.5, 8.0), (5.0, 8.0), (5.0, 6.3)]),
        ("straight", None, vec![(3.3, 7.7), (4.7, 6.3)]),
        ("right_angle", None, ONE_BEND.to_vec()),
    ] {
        let mut call = json!({"ids": [c], "style": style});
        if let Some(direction) = direction {
            call["direction"] = json!(direction);
        }
        run(&mut s, "connector.style", call);
        assert_runs(&format!("{style} {direction:?}"), &s, c, &want);
    }
}

#[test]
fn a_style_given_to_the_page_puts_the_ends_of_its_lines_on_the_sides_of_that_style() {
    let (mut s, [_, _, c]) = pair(&json!(null));
    run(&mut s, "page.set_routing", json!({"style": "flowchart", "direction": "top_to_bottom"}));
    assert_runs("a flowchart's page", &s, c, &DOWNWARD);
    // The Connectors menu with nothing selected: a line between the two middles, cut at the two boxes.
    run(&mut s, "connector.style", json!({"style": "straight"}));
    assert_runs("the menu's Straight", &s, c, &[(3.3, 7.7), (4.7, 6.3)]);
    run(&mut s, "connector.style", json!({"style": "right_angle"}));
    assert_runs("the menu's Right Angle", &s, c, &ONE_BEND);
}

#[test]
fn a_lines_own_style_goes_before_the_pages_and_a_number_that_is_no_style_is_a_right_angle() {
    let (mut s, [_, b, c]) = pair(&json!({"style": "flowchart", "direction": "top_to_bottom"}));
    assert_runs("the page's", &s, c, &DOWNWARD);
    run(&mut s, "connector.style", json!({"ids": [c], "style": "right_angle"}));
    assert_runs("its own", &s, c, &ONE_BEND);
    for code in ["23", "-1", "4.5"] {
        run(&mut s, "sheet.set_cell", json!({"id": c, "cell": "ShapeRouteStyle", "formula": code}));
        run(&mut s, "shape.move", json!({"page": 1, "ids": [b], "dx": 0.5, "dy": 0.0}));
        run(&mut s, "shape.move", json!({"page": 1, "ids": [b], "dx": -0.5, "dy": 0.0}));
        assert_runs(code, &s, c, &ONE_BEND);
    }
}

// ---- a style changed afterwards ----

/// The line between the two boxes by each of four styles, as one made on a page of the style runs.
fn by_code() -> [(u32, Vec<P>); 4] {
    [
        (2, vec![(3.5, 7.7), (4.5, 6.3)]),
        (5, DOWNWARD.to_vec()),
        (6, vec![(3.5, 8.0), (3.6875, 8.0), (3.6875, 6.0), (4.5, 6.0)]),
        (16, vec![(3.3, 7.7), (4.7, 6.3)]),
    ]
}

/// The cell `name` of shape `id`, or of the page where that is 0, typed.
fn typed(s: &mut Session, id: u32, name: &str, code: u32) {
    let of = if id == 0 { json!({"page": 1}) } else { json!({"id": id}) };
    let mut call = json!({"cell": name, "formula": code.to_string()});
    call.as_object_mut().unwrap().extend(of.as_object().unwrap().clone());
    run(s, "sheet.set_cell", call);
}

/// A drawing of two pairs of boxes, the second 5 in below the first, and the line of each pair: the second line has a style of its own, the right angle that its page has too.
fn two_lines() -> (Session, [u32; 2], [u32; 2]) {
    let (mut s, [_, b, line]) = pair(&json!(null));
    let lower = [ABOVE, BELOW].map(|(x, y)| tool(&mut s, "rectangle", (x, y - 5.0)));
    let own = joined(&mut s, lower[0], lower[1]);
    typed(&mut s, own, "ShapeRouteStyle", 1);
    (s, [line, own], [b, lower[1]])
}

/// The one bend of the second line.
fn lower_bend() -> [P; 3] {
    ONE_BEND.map(|(x, y)| (x, y - 5.0))
}

/// Asserts that `line` runs along `want`, and as well after its second box `moved` has been away and back.
#[track_caller]
fn assert_runs_and_comes_back(what: &str, s: &mut Session, line: u32, moved: u32, want: &[P]) {
    assert_runs(what, s, line, want);
    for (dx, dy) in [(0.7, 0.4), (-0.7, -0.4)] {
        run(s, "shape.move", json!({"page": 1, "ids": [moved], "dx": dx, "dy": dy}));
    }
    assert_runs(&format!("{what}, after a move away and back"), s, line, want);
}

#[test]
fn a_line_whose_own_style_changes_takes_the_sides_of_the_new_style_at_once_by_a_command_and_by_the_cell() {
    let command = [("straight", None), ("flowchart", Some("top_to_bottom")), ("flowchart", Some("left_to_right")), ("centre_to_centre", None)];
    for ((code, want), (word, direction)) in by_code().into_iter().zip(command) {
        // Made on a page of the style, which is what a line comes to whatever way it takes.
        let (mut s, [a, b, _]) = pair(&json!(null));
        typed(&mut s, 0, "RouteStyle", code);
        let new = joined(&mut s, a, b);
        assert_runs(&format!("style {code}, made so"), &s, new, &want);
        for way in ["a cell", "two cells", "the Behavior dialog", "the command"] {
            let (mut s, [line, own], [b, _]) = two_lines();
            let before = doc(&s).clone();
            match way {
                "a cell" => typed(&mut s, line, "ShapeRouteStyle", code),
                "two cells" => {
                    let writes = json!([
                        {"id": line, "cell": "LineColor", "formula": "RGB(200,0,0)"},
                        {"id": line, "cell": "ShapeRouteStyle", "formula": format!("{code}+0")},
                    ]);
                    run(&mut s, "sheet.set_cells", json!({"writes": writes}));
                }
                "the Behavior dialog" => {
                    let mut call = json!({"ids": [line], "route_style": word});
                    if let Some(direction) = direction {
                        call["direction"] = json!(direction);
                    }
                    run(&mut s, "shape.set_behavior", call);
                }
                // The word of the menu's Straight is the style between the two centres.
                _ if word == "straight" => continue,
                _ => {
                    let mut call = json!({"ids": [line], "style": word});
                    if let Some(direction) = direction {
                        call["direction"] = json!(direction);
                    }
                    run(&mut s, "connector.style", call);
                }
            }
            let what = format!("style {code} by {way}");
            assert_runs(&what, &s, line, &want);
            assert_runs(&format!("{what}, the other line"), &s, own, &lower_bend());
            run(&mut s, "edit.undo", json!({}));
            assert!(*doc(&s) == before, "{what}: one undo brings the drawing back whole");
            run(&mut s, "edit.redo", json!({}));
            assert_runs_and_comes_back(&what, &mut s, line, b, &want);
            // And back to the right angle.
            typed(&mut s, line, "ShapeRouteStyle", 1);
            assert_runs(&format!("{what}, and back"), &s, line, &ONE_BEND);
        }
    }
}

#[test]
fn the_lines_that_follow_the_page_take_the_sides_of_its_new_style_at_once_and_one_with_its_own_style_stays() {
    let command = [("straight", None), ("flowchart", Some("top_to_bottom")), ("flowchart", Some("left_to_right")), ("centre_to_centre", None)];
    for ((code, want), (word, direction)) in by_code().into_iter().zip(command) {
        for way in ["the cell", "Page Setup", "the command"] {
            let (mut s, [line, own], [b, _]) = two_lines();
            let before = doc(&s).clone();
            let mut call = json!({"style": word});
            if let Some(direction) = direction {
                call["direction"] = json!(direction);
            }
            match way {
                "the cell" => typed(&mut s, 0, "RouteStyle", code),
                "Page Setup" => {
                    let said = run(&mut s, "page.set_routing", call);
                    assert_eq!(said["routed"], json!(1), "{said}");
                }
                // The word of the menu's Straight is the style between the two centres.
                _ if word == "straight" => continue,
                _ => {
                    let said = run(&mut s, "connector.style", call);
                    assert_eq!(said["styled"], json!(1), "{said}");
                }
            }
            let what = format!("the page's style {code} by {way}");
            assert_runs(&what, &s, line, &want);
            assert_runs(&format!("{what}, the line of its own style"), &s, own, &lower_bend());
            run(&mut s, "edit.undo", json!({}));
            assert!(*doc(&s) == before, "{what}: one undo brings the drawing back whole");
            run(&mut s, "edit.redo", json!({}));
            assert_runs_and_comes_back(&what, &mut s, line, b, &want);
        }
    }
}

#[test]
fn a_cell_that_says_the_style_a_line_has_already_moves_no_line() {
    // A line of a file along a path of its own, of the right angle that its page has too.
    let held = [(4.0, 8.0), (7.0, 8.0), (7.0, 5.5)];
    let (mut s, _dir) = file(0, &held);
    typed(&mut s, 3, "ShapeRouteStyle", 1);
    assert_runs("its own right angle", &s, 3, &held);
    typed(&mut s, 0, "RouteStyle", 1);
    assert_runs("its page's right angle", &s, 3, &held);
    typed(&mut s, 0, "RouteStyle", 5);
    assert_runs("a page of another style than its own", &s, 3, &held);
    typed(&mut s, 3, "ShapeRouteStyle", 0);
    assert_runs("the page's flowchart", &s, 3, &[(3.0, 7.5), (3.0, 7.3125), (7.0, 7.3125), (7.0, 5.5)]);
}

#[test]
fn a_path_placed_by_hand_or_held_and_an_end_on_a_point_stay_where_a_cell_changes_the_style() {
    for code in [1, 2, 3] {
        let (mut s, [_, _, line]) = pair(&json!(null));
        typed(&mut s, line, "ConFixedCode", code);
        for (id, cell) in [(line, "ShapeRouteStyle"), (0, "RouteStyle")] {
            typed(&mut s, id, cell, 5);
            assert_runs(&format!("ConFixedCode {code}, {cell}"), &s, line, &ONE_BEND);
        }
    }
    // One end on the point at the left side of the second box, the other on the whole of the first: that one takes the side of the flow.
    let (mut s, [a, _, _]) = pair(&json!(null));
    let boxed = stencil_box(&mut s, [[4.5, 2.7], [5.5, 3.3]]);
    let point = {
        let line = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"id": a}, "to": {"id": boxed, "x": 4.5, "y": 3.0}})));
        assert!(near(ends(&s, line)[1], (4.5, 3.0)), "{:?}", ends(&s, line));
        line
    };
    for code in [6, 5, 1] {
        typed(&mut s, point, "ShapeRouteStyle", code);
        let at_once = route(doc(&s), point);
        assert!(near(ends(&s, point)[1], (4.5, 3.0)), "style {code}: {:?}", ends(&s, point));
        for dx in [0.7, -0.7] {
            run(&mut s, "shape.move", json!({"page": 1, "ids": [a], "dx": dx, "dy": 0.0}));
        }
        let after = route(doc(&s), point);
        assert!(
            at_once.len() == after.len() && at_once.iter().zip(&after).all(|(a, b)| near(*a, *b)),
            "style {code}: {at_once:?}, after a move {after:?}"
        );
    }
}

#[test]
fn a_curve_takes_the_sides_of_the_right_angle_line_of_its_style() {
    let (mut s, [_, _, c]) = pair(&json!({"style": "flowchart", "direction": "top_to_bottom", "appearance": "curved"}));
    let curve = drawn(doc(&s), c);
    assert!(near(curve[0], DOWNWARD[0]) && near(curve[curve.len() - 1], DOWNWARD[3]), "{:?} .. {:?}", curve[0], curve[curve.len() - 1]);
    // It is drawn through the corners of that line: half of its length is here.
    assert!(distance_to(&curve, (4.3846, 7.4818)) < 0.01, "{curve:?}");
    // The menu's Curved is of the right-angle style.
    run(&mut s, "connector.style", json!({"ids": [c], "style": "curved"}));
    let [begin, end] = ends(&s, c);
    assert!(near(begin, ONE_BEND[0]) && near(end, ONE_BEND[2]), "{begin:?} .. {end:?}");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn ends_stand_on_the_outline_a_shape_draws_on_the_side_of_the_style() {
    // An ellipse and a diamond draw the middles of their sides; from there on the line is the box's.
    for master in ["ellipse", "diamond"] {
        let mut s = drawing();
        run(&mut s, "page.set_routing", json!({"style": "flowchart", "direction": "top_to_bottom"}));
        let [a, b] = [ABOVE, BELOW].map(|at| if master == "ellipse" { tool(&mut s, master, at) } else { bare(&mut s, master, at) });
        let c = joined(&mut s, a, b);
        assert_runs(master, &s, c, &DOWNWARD);
        // A straight line goes along the way to the corner of the box, and a line between the centres along the way to the other one, each as far as the outline.
        run(&mut s, "connector.style", json!({"ids": [c], "style": "straight"}));
        run(&mut s, "sheet.set_cell", json!({"id": c, "cell": "ShapeRouteStyle", "formula": "2"}));
        run(&mut s, "connector.reset", json!({"ids": [c]}));
        let share = if master == "ellipse" { std::f64::consts::FRAC_1_SQRT_2 } else { 0.5 };
        let (dx, dy) = (0.5 * share, 0.3 * share);
        assert_runs("to the corners", &s, c, &[(3.0 + dx, 8.0 - dy), (5.0 - dx, 6.0 + dy)]);
        run(&mut s, "connector.style", json!({"ids": [c], "style": "centre_to_centre"}));
        // Along (1, -1) from the centre: (t/0.5)^2 + (t/0.3)^2 = 1 on the ellipse, t/0.5 + t/0.3 = 1 on the diamond.
        let t = if master == "ellipse" { (0.25_f64 * 0.09 / 0.34).sqrt() } else { 0.15 / 0.8 };
        assert_runs("between the centres", &s, c, &[(3.0 + t, 8.0 - t), (5.0 - t, 6.0 + t)]);
    }
}

#[test]
fn an_end_on_the_slope_of_a_triangle_goes_as_far_as_the_line_it_draws() {
    let mut s = drawing();
    run(&mut s, "page.set_routing", json!({"style": "simple", "direction": "left_to_right"}));
    let (a, b) = (tool(&mut s, "rectangle", ABOVE), bare(&mut s, "triangle", BELOW));
    let c = joined(&mut s, a, b);
    // Half way up, the slope is a quarter of the width inside the box; the middle leg is half way between the two ends.
    assert_runs("a triangle", &s, c, &[(3.5, 8.0), (4.125, 8.0), (4.125, 6.0), (4.75, 6.0)]);
}

#[test]
fn the_small_gap_and_the_middle_leg_go_with_the_scale_of_the_page() {
    // On paper: 0.2 in apart down the page is a small gap, 0.3 in is none, 1.4 in leaves room for the middle leg at half the space between shapes.
    for (gap, bends) in [(0.2, true), (0.3, false), (1.4, false)] {
        let lines = [1.0, 50.0].map(|scale| {
            let mut s = drawing();
            if scale > 1.0 {
                run(&mut s, "page.scale", json!({"paper": 1, "drawing": scale, "paper_unit": "in", "drawing_unit": "in"}));
            }
            run(&mut s, "page.set_routing", json!({"style": "flowchart", "direction": "top_to_bottom", "between_shapes": {"x": 0.375, "y": 0.375}}));
            // The commands take lengths on paper, and the route is read in the page's drawing units.
            let [a, b] = [ABOVE, (5.0, 7.4 - gap)].map(|(x, y)| stencil_box(&mut s, [[x - 0.5, y - 0.3], [x + 0.5, y + 0.3]]));
            let c = joined(&mut s, a, b);
            route(doc(&s), c).into_iter().map(|p| (p.0 / scale, p.1 / scale)).collect::<Vec<P>>()
        });
        assert_eq!(lines[0].len(), if bends { 3 } else { 4 }, "{gap} in apart: {:?}", lines[0]);
        assert!(lines[0].len() == lines[1].len() && lines[0].iter().zip(&lines[1]).all(|(a, b)| near(*a, *b)), "{gap} in apart: {lines:?}");
    }
}

#[test]
fn a_way_past_another_shape_begins_from_the_sides_of_the_style_and_the_line_comes_back_to_them() {
    let (mut s, [_, b, c]) = pair(&json!({"style": "flowchart", "direction": "top_to_bottom", "split": false}));
    let routed_again = |s: &mut Session| {
        for dx in [0.5, -0.5] {
            run(s, "shape.move", json!({"page": 1, "ids": [b], "dx": dx, "dy": 0.0}));
        }
    };
    // A box that lines go round, across the upright leg into the top of the second one and narrower than it.
    let wall = stencil_box(&mut s, [[4.8, 6.75], [5.2, 7.15]]);
    run(&mut s, "shape.set_behavior", json!({"ids": [wall], "placement": "route_around"}));
    routed_again(&mut s);
    let line = route(doc(&s), c);
    let enters = line.windows(2).any(|leg| {
        let (lo, hi) = ((leg[0].0.min(leg[1].0), leg[0].1.min(leg[1].1)), (leg[0].0.max(leg[1].0), leg[0].1.max(leg[1].1)));
        hi.0 > 4.8 + 1.0e-6 && lo.0 < 5.2 - 1.0e-6 && hi.1 > 6.75 + 1.0e-6 && lo.1 < 7.15 - 1.0e-6
    });
    assert!(!enters && near(line[0], DOWNWARD[0]), "{line:?}");
    run(&mut s, "shape.move", json!({"page": 1, "ids": [wall], "dx": 3.0, "dy": 0.0}));
    routed_again(&mut s);
    assert_runs("the shape taken away", &s, c, &DOWNWARD);
}

/// Connector 3 of style `style` as a file holds it: glued to the whole of shapes 1 and 2, along `line`.
fn held(style: u32, line: &[P]) -> (String, String) {
    let (from, to) = (line[0], line[line.len() - 1]);
    let (mut cells, mut rows) = (String::new(), String::new());
    for (target, at, x, y, part, own, other) in
        [(1, from, "BeginX", "BeginY", 9, "BegTrigger", "EndTrigger"), (2, to, "EndX", "EndY", 12, "EndTrigger", "BegTrigger")]
    {
        let formula = format!("_WALKGLUE({own},{other},WalkPreference)");
        write!(cells, r#"<Cell N="{own}" V="2" F="_XFTRIGGER(Sheet.{target}!EventXFMod)"/>"#).unwrap();
        write!(cells, r#"<Cell N="{x}" V="{}" F="{formula}"/><Cell N="{y}" V="{}" F="{formula}"/>"#, at.0, at.1).unwrap();
        write!(rows, r#"<Connect FromSheet="3" FromCell="{x}" FromPart="{part}" ToSheet="{target}" ToCell="PinX" ToPart="3"/>"#).unwrap();
    }
    let (w, h) = (to.0 - from.0, to.1 - from.1);
    write!(
        cells,
        r#"<Cell N="PinX" V="{}" F="GUARD((BeginX+EndX)*0.5)"/><Cell N="PinY" V="{}" F="GUARD((BeginY+EndY)*0.5)"/><Cell N="Width" V="{w}" F="GUARD(EndX-BeginX)"/>
<Cell N="Height" V="{h}" F="GUARD(EndY-BeginY)"/><Cell N="LocPinX" V="{}" F="GUARD(Width*0.5)"/><Cell N="LocPinY" V="{}" F="GUARD(Height*0.5)"/><Cell N="Angle" V="0"/>
<Cell N="ObjType" V="2"/><Cell N="ShapeRouteStyle" V="{style}"/><Cell N="ConLineRouteExt" V="1"/><Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/>"#,
        (from.0 + to.0) / 2.0,
        (from.1 + to.1) / 2.0,
        w / 2.0,
        h / 2.0
    )
    .unwrap();
    for (ix, p) in (1..).zip(line) {
        let kind = if ix == 1 { "MoveTo" } else { "LineTo" };
        write!(cells, r#"<Row T="{kind}" IX="{ix}"><Cell N="X" V="{}"/><Cell N="Y" V="{}"/></Row>"#, p.0 - from.0, p.1 - from.1).unwrap();
    }
    (shape(3, &format!("{cells}</Section>")), rows)
}

/// A file of two boxes of 2 by 1 in at (3, 8) and (7, 5), a third far from them, and connector 3 of `style` along `line`: opened.
fn file(style: u32, line: &[P]) -> (Session, Dir) {
    let boxes: String = [(1, 3.0, 8.0), (2, 7.0, 5.0), (4, 3.0, 2.0)]
        .iter()
        .map(|(id, x, y)| shape_with(*id, r#" Master="7""#, &format!(r#"<Cell N="PinX" V="{x}"/><Cell N="PinY" V="{y}"/>"#)))
        .collect();
    let (wire, connects) = held(style, line);
    let page = PageSpec::new(1, "Page-1")
        .sheet(r#"<Cell N="PageWidth" V="12"/><Cell N="PageHeight" V="12"/>"#)
        .shapes(&format!("{boxes}{wire}"))
        .connects(&connects);
    let dir = Dir::new();
    let path = dir.path("held.vsdx");
    std::fs::write(&path, VsdxBuilder::new().master(MasterSpec::new(7, "Box").shapes(&box_master())).page(page).build()).unwrap();
    (reopened(&path), dir)
}

#[test]
fn a_drawing_opened_keeps_the_ends_and_the_line_it_holds_until_one_of_the_two_shapes_moves() {
    // The line a right angle takes, held by a connector of each family: the places are saved ones, and none is the style's own.
    let held = [(3.0, 7.5), (3.0, 5.0), (6.0, 5.0)];
    for (style, want) in [
        (5, vec![(3.5, 7.5), (3.5, 7.3125), (7.0, 7.3125), (7.0, 5.5)]),
        (3, vec![(3.5, 7.5), (3.5, 5.6875), (7.0, 5.6875), (7.0, 5.5)]),
        (8, vec![(4.5, 8.0), (6.0, 5.0)]),
        (18, vec![(4.5, 8.0), (5.25, 8.0), (5.25, 5.0), (6.0, 5.0)]),
        (2, vec![(4.5, 7.5), (6.0, 5.5)]),
    ] {
        let (mut s, dir) = file(style, &held);
        assert_runs(&format!("style {style}, opened"), &s, 3, &held);
        run(&mut s, "shape.move", json!({"page": 1, "ids": [4], "dx": 1.0, "dy": 0.0}));
        assert_runs(&format!("style {style}, another shape moved"), &s, 3, &held);
        let path = dir.path("again.vsdx");
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut s = reopened(&path);
        assert_runs(&format!("style {style}, saved and opened"), &s, 3, &held);
        run(&mut s, "shape.move", json!({"page": 1, "ids": [1], "dx": 0.5, "dy": 0.0}));
        assert_runs(&format!("style {style}, a shape of its moved"), &s, 3, &want);
    }
}

#[test]
fn a_reset_puts_the_ends_of_a_held_line_on_the_sides_of_its_style() {
    let (mut s, _dir) = file(5, &[(3.0, 7.5), (3.0, 5.0), (6.0, 5.0)]);
    run(&mut s, "connector.reset", json!({"ids": [3]}));
    assert_runs("reset", &s, 3, &[(3.0, 7.5), (3.0, 7.3125), (7.0, 7.3125), (7.0, 5.5)]);
}

#[test]
fn a_layout_leaves_each_line_on_the_sides_of_its_style() {
    let mut s = drawing();
    run(&mut s, "page.set_routing", json!({"style": "flowchart", "direction": "top_to_bottom"}));
    let shapes = [(2.0, 4.0), (6.0, 9.0), (3.0, 7.0), (7.0, 2.0)].map(|at| tool(&mut s, "rectangle", at));
    let lines = [(0, 1), (0, 2), (1, 3)].map(|(a, b)| (a, b, joined(&mut s, shapes[a], shapes[b])));
    run(&mut s, "page.relayout", json!({"style": "flowchart", "direction": "top_to_bottom"}));
    for (a, b, line) in lines {
        let [a, b] = [a, b].map(|at| (num(doc(&s), shapes[at], "PinX"), num(doc(&s), shapes[at], "PinY")));
        let [begin, end] = ends(&s, line);
        assert!(near(begin, (a.0, a.1 - 0.3)) && near(end, (b.0, b.1 + 0.3)), "from {a:?} to {b:?}: {begin:?} .. {end:?}");
    }
}

#[test]
fn ends_the_table_does_not_speak_of_are_placed_alike_by_every_right_angle_style() {
    // Boxes that overlap, a turned box, an end on a point and a line from a shape to itself.
    let ends_by = |style: &Value| -> Vec<[P; 2]> {
        let mut s = drawing();
        run(&mut s, "page.set_routing", style.clone());
        let boxed = |s: &mut Session, (x, y): P| stencil_box(s, [[x - 0.5, y - 0.3], [x + 0.5, y + 0.3]]);
        let (a, over) = (boxed(&mut s, (2.0, 9.0)), boxed(&mut s, (2.6, 9.4)));
        let (turned, far) = (boxed(&mut s, (2.0, 6.0)), boxed(&mut s, (6.0, 4.0)));
        run(&mut s, "sheet.set_cell", json!({"id": turned, "cell": "Angle", "formula": "30 deg"}));
        let mut lines = vec![joined(&mut s, a, over), joined(&mut s, turned, far), joined(&mut s, a, a)];
        lines.push(id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"id": far, "point": 0}, "to": {"id": a}}))));
        lines.into_iter().map(|line| ends(&s, line)).collect()
    };
    let want = ends_by(&json!({"style": "right_angle"}));
    for style in ["org_chart", "flowchart", "tree", "simple"] {
        for direction in ["top_to_bottom", "right_to_left"] {
            let got = ends_by(&json!({"style": style, "direction": direction}));
            assert!(got.iter().flatten().zip(want.iter().flatten()).all(|(a, b)| near(*a, *b)), "{style} {direction}: {got:?}, right angle {want:?}");
        }
    }
}

#[test]
fn a_line_from_a_free_place_enters_a_shape_by_the_side_its_style_takes() {
    // The place is above the box and beyond its right side: a right angle and every flow to the left enter by the right side, a flow downward by the top.
    for (style, direction, end) in [
        ("right_angle", None, (6.5, 4.0)),
        ("org_chart", Some("top_to_bottom"), (6.0, 4.3)),
        ("org_chart", Some("right_to_left"), (6.5, 4.0)),
        ("flowchart", Some("top_to_bottom"), (6.0, 4.3)),
        ("flowchart", Some("right_to_left"), (6.5, 4.0)),
        ("tree", Some("top_to_bottom"), (6.0, 4.3)),
        ("tree", Some("right_to_left"), (6.5, 4.0)),
        ("simple", Some("top_to_bottom"), (6.0, 4.3)),
        ("simple", Some("right_to_left"), (6.5, 4.0)),
    ] {
        let mut s = drawing();
        let mut routing = json!({"style": style});
        if let Some(direction) = direction {
            routing["direction"] = json!(direction);
        }
        run(&mut s, "page.set_routing", routing);
        let shape = stencil_box(&mut s, [[5.5, 3.7], [6.5, 4.3]]);
        let line = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"x": 7.0, "y": 9.0}, "to": {"id": shape}})));
        let got = ends(&s, line);
        assert!(near(got[0], (7.0, 9.0)) && near(got[1], end), "{style} {direction:?}: {got:?}, not to {end:?}");
        assert_eq!(check_session(&s), Ok(()));
    }
}
