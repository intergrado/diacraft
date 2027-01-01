//! The vectors on the places and the sizes of steps.

use diacraft_bpmn::Drawing;
use diacraft_bpmn::model::{Kind, Position, Trigger};
use diacraft_bpmn::notes::{class, xpdl_class};

use super::{
    Second, along, assert_at, assert_page, assert_path, assert_placed, assert_placed_with, assert_size, at, before_processes, end, near, on_border,
    start,
};
use crate::support::{flow, ids, kind, link, node, one_process, only, open, route, task};

/// The point of the page for this one of the file with a start, a task and an end.
fn on_page((x, y): (f64, f64)) -> (f64, f64) {
    ((x - 100.0) / 96.0 + 0.5, (236.0 - y) / 96.0 + 0.5)
}

fn header(per_millimeter: &str) -> String {
    format!(r#"<PackageHeader><LayoutInfo PixelsPerMillimeter="{per_millimeter}"/></PackageHeader>"#)
}

/// Holds for the three shapes, at their places.
fn assert_second(drawing: &Drawing) {
    assert_page(drawing, 4.083_333_3, 2.645_833_3);
    assert_at(drawing, "s", 0.6875, 1.729_166_7);
    assert_size(drawing, "s", 0.375, 0.375);
    assert_at(drawing, "t", 2.0625, 1.729_166_7);
    assert_size(drawing, "t", 1.041_666_7, 0.833_333_3);
    assert_at(drawing, "e", 3.395_833_3, 0.6875);
}

#[test]
fn v2_steps_and_flows_stand_where_the_file_puts_them() {
    let drawing = open(&Second::default().file());
    assert_second(&drawing);
    assert_path(&link(&drawing, "f1").path, &[(136.0, 118.0), (200.0, 118.0)].map(on_page));
    assert_path(&link(&drawing, "f2").path, &[(300.0, 118.0), (330.0, 118.0), (330.0, 218.0), (360.0, 218.0)].map(on_page));
    assert_placed(&drawing, &[]);
}

#[test]
fn v3_the_file_says_how_many_units_are_in_an_inch() {
    let file = Second::default().file();
    let drawing = open(&before_processes(&file, &header("2.8346457")));
    assert_size(&drawing, "t", 1.388_888_9, 1.111_111_1);
    assert!(near(only(&drawing).size.unwrap().0, 5.111_111_1));
    assert_placed_with(&drawing, "72: file", &[]);
}

#[test]
fn a_number_of_units_that_is_none_leaves_the_usual_one() {
    let file = Second::default().file();
    for number in ["0", "-3", "many", "inf", "NaN", "0.0001", "1e300"] {
        let drawing = open(&before_processes(&file, &header(number)));
        assert_second(&drawing);
        assert_placed_with(&drawing, "96: not usable", &[]);
    }
}

#[test]
fn v12_a_boundary_event_stands_where_the_file_puts_it_in_front_of_its_activity() {
    let event = at(&on_border("b", "t"), &["132,162,36,36"]);
    let activity = at(&task("t"), &["100,100,100,80"]);
    // Whichever of the two the file has first.
    for steps in [[activity.clone(), event.clone()], [event, activity]] {
        let drawing = open(&one_process(&steps.concat(), ""));
        assert_eq!(ids(&drawing), ["t", "b"]);
        assert_at(&drawing, "t", 1.020_833_3, 1.104_166_7);
        assert_at(&drawing, "b", 1.020_833_3, 0.6875);
        assert_eq!(*kind(&drawing, "b"), Kind::Event { position: Position::IntermediateNonInterrupting, trigger: Trigger::Timer });
        assert_eq!(node(&drawing, "b").attached, Some(0));
        assert_placed(&drawing, &[]);
    }
}

#[test]
fn boundary_events_without_a_place_stand_side_by_side_on_the_lower_edge() {
    let events: String = ["b", "c", "d"].map(|id| on_border(id, "t")).concat();
    let drawing = open(&one_process(&[at(&task("t"), &["100,100,100,80"]), events].concat(), ""));
    // The first reaches past the left edge of the activity, and the page with it.
    let (x, y) = (0.5 + 63.0 / 96.0, 0.5 + 0.3125 / 2.0);
    for (id, from_middle) in [("b", -0.5), ("c", 0.0), ("d", 0.5)] {
        assert_at(&drawing, id, x + from_middle, y);
        assert_size(&drawing, id, 0.3125, 0.3125);
    }
    assert_eq!(["b", "c", "d"].map(|id| node(&drawing, id).attached), [Some(0); 3]);
    assert_placed(&drawing, &[]);
}

#[test]
fn v19_the_places_of_the_program_that_gives_most_are_used() {
    let (s, t, e) = (r#"100,100,36,36 ToolId="A""#, r#"200,78,100,80 ToolId="A""#, r#"360,200,36,36 ToolId="A""#);
    let file = Second { s: vec![s], t: vec![r#"10,10,50,50 ToolId="B""#, t], e: vec![e], ..Second::default() }.file();
    let drawing = open(&file.replace("<ConnectorGraphicsInfo ", r#"<ConnectorGraphicsInfo ToolId="A" "#));
    assert_second(&drawing);
    assert_eq!(link(&drawing, "f2").path.len(), 4);
    assert_placed(&drawing, &[(xpdl_class::TOOLS_LEFT_OUT, 1, &["B"])]);
}

#[test]
fn of_two_programs_that_place_as_much_the_one_without_a_name_wins_then_the_first() {
    let (s, t, e) = (r#"100,100,36,36 ToolId="B""#, r#"200,78,100,80 ToolId="B""#, r#"360,200,36,36 ToolId="B""#);
    let other = r#"10,10,50,50 ToolId="A""#;
    let first = Second { s: vec![s, other], t: vec![t, other], e: vec![e, other], ..Second::default() };
    let drawing = open(&first.file());
    assert_second(&drawing);
    assert_placed(&drawing, &[(xpdl_class::TOOLS_LEFT_OUT, 1, &["A"])]);
    let usual = Second::default();
    let without = Second { s: vec![other, usual.s[0]], t: vec![other, usual.t[0]], e: vec![other, usual.e[0]], ..usual };
    let drawing = open(&without.file());
    assert_second(&drawing);
    assert_placed(&drawing, &[(xpdl_class::TOOLS_LEFT_OUT, 1, &["A"])]);
}

/// Steps of different heights whose numbers agree: three of them, or the five.
fn lined_up(count: usize) -> String {
    let steps = [
        at(&start("s"), &["50,100,36,36"]),
        at(&task("t"), &["150,100,100,80"]),
        at(&route("g", ""), &["260,100,42,42"]),
        at(&task("u"), &["360,100,100,80"]),
        at(&end("e"), &["460,100,36,36"]),
    ];
    let flows = [flow("f1", "s", "t"), flow("f2", "t", "g"), flow("f3", "g", "u"), flow("f4", "u", "e")];
    one_process(&steps[..count].concat(), &flows[..count - 1].concat())
}

#[test]
fn v20_points_that_are_the_middles_of_the_steps_are_read_so() {
    let drawing = open(&lined_up(5));
    assert_page(&drawing, 5.645_833_3, 1.833_333_3);
    for (id, x) in [("s", 0.6875), ("t", 1.729_166_7), ("g", 2.875), ("u", 3.916_666_7), ("e", 4.958_333_3)] {
        assert_at(&drawing, id, x, 0.916_666_7);
    }
    assert_placed(&drawing, &[(xpdl_class::PLACES_READ, 1, &["steps by their middle"])]);
}

#[test]
fn two_flows_are_not_enough_to_say_that_points_are_middles() {
    let drawing = open(&lined_up(3));
    assert_at(&drawing, "t", 2.0625, 0.5 + 40.0 / 96.0);
    assert_at(&drawing, "s", 0.6875, 1.145_833_3);
    assert_placed(&drawing, &[]);
}

#[test]
fn v25_a_step_without_a_place_stands_under_the_others() {
    let drawing = open(&Second { t: Vec::new(), f1: "", f2: "", ..Second::default() }.file());
    assert_size(&drawing, "t", 1.0, 0.75);
    assert_at(&drawing, "t", 1.0, 0.875);
    assert_at(&drawing, "s", 0.6875, 2.979_166_7);
    assert!(near(only(&drawing).size.unwrap().1, 3.666_666_7));
    assert_placed(&drawing, &[(xpdl_class::PLACE_MADE, 1, &["t"])]);
}

#[test]
fn the_eleventh_step_without_a_place_starts_a_row() {
    let loose: String = (0..12).map(|at| task(&format!("t{at}"))).collect();
    let drawing = open(&one_process(&[at(&start("s"), &["100,100,36,36"]), loose].concat(), ""));
    // Two rows of tasks 0.75 high, 0.5 under the event and under each other.
    for (id, x, y) in [("t0", 1.0, 2.125), ("t1", 2.5, 2.125), ("t9", 14.5, 2.125), ("t10", 1.0, 0.875), ("t11", 2.5, 0.875)] {
        assert_at(&drawing, id, x, y);
    }
    assert_page(&drawing, 15.5, 3.875);
    assert_placed(&drawing, &[(xpdl_class::PLACE_MADE, 12, &["t0", "t1", "t2", "t3", "t4"])]);
}

#[test]
fn a_boundary_event_goes_with_an_activity_that_has_no_place() {
    let steps = [at(&start("s"), &["100,100,36,36"]), on_border("b", "t"), task("t")].concat();
    let drawing = open(&one_process(&steps, ""));
    assert_at(&drawing, "t", 1.0, 0.5 + 0.3125 / 2.0 + 0.375);
    assert_at(&drawing, "b", 1.0, 0.5 + 0.3125 / 2.0);
    let activity = ids(&drawing).iter().position(|id| *id == "t");
    assert_eq!((activity.is_some(), node(&drawing, "b").attached), (true, activity));
    assert_placed(&drawing, &[(xpdl_class::PLACE_MADE, 1, &["t"])]);
}

#[test]
fn v28_what_the_file_hides_is_not_drawn() {
    let drawing = open(&Second { e: vec![r#"360,200,36,36 IsVisible="false""#], ..Second::default() }.file());
    assert_eq!(ids(&drawing), ["s", "t"]);
    let links: Vec<&str> = only(&drawing).links.iter().map(|link| link.label.id.as_ref()).collect();
    assert_eq!(links, ["f1"]);
    assert_placed(&drawing, &[(xpdl_class::NOT_SHOWN, 1, &["e"])]);
}

#[test]
fn a_step_without_a_size_has_the_usual_one_at_its_corner() {
    let drawing = open(&Second { t: vec!["200,78"], ..Second::default() }.file());
    assert_size(&drawing, "t", 1.0, 0.75);
    let (x, y) = on_page((248.0, 114.0));
    assert_at(&drawing, "t", x, y);
    assert_placed(&drawing, &[]);
}

#[test]
fn a_size_that_is_none_is_counted_and_the_usual_one_used() {
    for width in ["0", "-1", "wide", "NaN", "1e308"] {
        let place = format!(r#"200,78 Width="{width}" Height="80""#);
        let drawing = open(&Second { t: vec![place.as_str()], ..Second::default() }.file());
        assert_size(&drawing, "t", 1.0, 0.833_333_3);
        assert_placed(&drawing, &[(class::BOUNDS_INVALID, 1, &["t"])]);
    }
}

#[test]
fn a_flow_without_a_path_is_glued_to_its_steps() {
    let steps = [at(&start("s"), &["100,100,36,36"]), at(&task("t"), &["200,78,100,80"])].concat();
    let drawing = open(&one_process(&steps, &along(&flow("f", "s", "t"), "")));
    assert!(link(&drawing, "f").path.is_empty() && !node(&drawing, "t").is_expanded);
    assert_placed(&drawing, &[]);
}
