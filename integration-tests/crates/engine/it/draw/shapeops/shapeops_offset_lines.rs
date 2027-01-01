//! Offset's copies of a straight line are lines with a begin and an end, in the direction of their
//! original. A copy of several segments keeps its box. Numbers are inches on a page of the default scale.

use diacraft_doc::{Cell, Value};
use serde_json::json;

use crate::draw::shapeops::shapeops::{Build, Pt, assert_near, at, doc, flag_of, ids, line, local, num, row_types, session_with, top};
use crate::draw::shapeops::shapeops_cases::text_of;
use crate::run;

fn ends(d: &diacraft_doc::Document, id: u32) -> (Pt, Pt) {
    let number = |name: &str| {
        let (formula, value) = local(d, id, name).unwrap_or_else(|| panic!("shape {id} has no {name}: it is not a line"));
        assert_eq!(formula, None, "shape {id}: {name} is a plain number");
        value.and_then(|v| v.parse::<f64>().ok()).unwrap_or_else(|| panic!("shape {id}: {name} holds no number"))
    };
    ((number("BeginX"), number("BeginY")), (number("EndX"), number("EndY")))
}

fn assert_ends(d: &diacraft_doc::Document, id: u32, begin: Pt, end: Pt) {
    let (got_begin, got_end) = ends(d, id);
    for (what, got, want) in [("begins", got_begin, begin), ("ends", got_end, end)] {
        assert!((got.0 - want.0).abs() < 1.0e-9 && (got.1 - want.1).abs() < 1.0e-9, "shape {id} {what}: got {got:?}, want {want:?}");
    }
}

#[test]
fn v21_a_line_gives_a_line_with_two_ends_on_each_side_and_stays() {
    let mut s = session_with(vec![line(1, (3.0, 3.0), (6.0, 6.0)).cell("LinePattern", Cell::constant(Value::from_text("2"))).text("A").build()]);
    let made = ids(&run(&mut s, "shape.offset", json!({"ids": [1], "distance": 2.0})), "ids");
    assert_eq!(made.len(), 2);
    let d = doc(&s);
    assert_eq!(top(d), [1, made[0], made[1]], "the original stays, the left copy first");
    assert_ends(d, made[0], (1.585_786_437_627, 4.414_213_562_373), (4.585_786_437_627, 7.414_213_562_373));
    assert_ends(d, made[1], (4.414_213_562_373, 1.585_786_437_627), (7.414_213_562_373, 4.585_786_437_627));
    for id in &made {
        assert_eq!(row_types(d, *id, 0), ["MoveTo", "LineTo"]);
        assert_near("Height", num(d, *id, "Height"), 0.0);
        assert_near("Angle", num(d, *id, "Angle"), std::f64::consts::FRAC_PI_4);
        assert_near("Width", num(d, *id, "Width"), 3.0 * std::f64::consts::SQRT_2);
        assert_near("FillPattern", num(d, *id, "FillPattern"), 0.0);
        assert_eq!(local(d, *id, "LinePattern").and_then(|(_, v)| v).as_deref(), Some("2"), "dashed, as the original");
        assert_eq!(flag_of(d, *id, 0, "NoFill"), 1.0);
        assert_eq!(text_of(d, *id), None);
        assert_eq!(d.shape(&at(d, *id)).unwrap().master, None);
    }
}

#[test]
fn a_line_drawn_from_right_to_left_gives_copies_that_run_from_right_to_left() {
    let mut s = session_with(vec![line(1, (4.0, 1.0), (0.0, 1.0)).build()]);
    let made = ids(&run(&mut s, "shape.offset", json!({"ids": [1], "distance": 0.5})), "ids");
    let d = doc(&s);
    // Left of the way it runs, which is below.
    assert_ends(d, made[0], (4.0, 0.5), (0.0, 0.5));
    assert_ends(d, made[1], (4.0, 1.5), (0.0, 1.5));
}

#[test]
fn a_copy_of_a_bent_path_keeps_its_box() {
    let bent = Build::new(1, 2.0, 2.0).pin(1.0, 1.0).section(&[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0)], false, true).build();
    let mut s = session_with(vec![bent]);
    let made = ids(&run(&mut s, "shape.offset", json!({"ids": [1], "distance": 0.25})), "ids");
    assert_eq!(made.len(), 2);
    let d = doc(&s);
    assert!(made.iter().all(|id| local(d, *id, "BeginX").is_none()), "several segments: a box");
}
