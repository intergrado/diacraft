//! The fuzz target `scene_write` of `crates/engine/fuzz` run here: its law (`fuzz/src/scene.rs`, which `external_fuzzed` includes) held to drawings made from random bytes.

use std::collections::HashSet;
use std::panic::{AssertUnwindSafe, catch_unwind};

use diacraft_render::Renderer;
use serde_json::json;

use crate::io::clipboard::external_fuzzed::law::scene::{as_box, is_loose, scene_write};

/// Inputs of the target whose scene holds a closed `line` round the corners of its own box, part of a shape whose box is larger: the reader opens that line as a shape of its own box, which
/// is written as a `rectangle`. The drawing is the same.
const BOXED_LINES: [&[u8]; 2] = [
    b"\xa3\x7f\xa3-\x7f-\x7f\xa1\x7f\xac\xf7\xa3\x7f\xa3\x80\x80\x80\x80\x80\x80*\x80\x10\xff\xff\xff\xff\xff\xff&\xff\x80\x80\
    \x94\x94\x94\x94\x80\x80\x80\x80\x80\x01\0\0D\x80\xf7\xa3\xa3\xf7 \xa3",
    b"inde\xa3\x7f\xa3-\x7f\xa3\x80\x80\x80\x80\x80*\x80\x80\x80\x80\x94\x94\x94\x94\x80\x80\x80\x80\x94\x80\x80\x80\x80\x94\
    \x94\x94\x94\x80\x80\x80\x80\x94\x94\x94\x94\x80\x80\x80\x80c\x80\x04",
];

/// An input of the target whose connector has no line ends and is glued to an ellipse that draws nothing: the scene holds an `arrow` for the glue, the reader opens no
/// ellipse, and the connector alone is written as a `line`.
const GLUED_TO_NOTHING: &[u8] = b"\x8b\x8b\x8b\x8b\x8b\x8b\x8b\xf8\xff\xff\xff\x8b\x8b\x8b\x8b\x8b\x8b\xd0\0\x8b\x8b\x8b\x8b\x8b\x8b\x8b\xfe\x0a\xff\xff\xff\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\
    \0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x02\x0a\xff\xff\xff\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0SpTL\x01\0\0\0i\0\0\xf7\0\0\xff\xff\xff\xff\xff\xff\xff\xff\x1d\x1d\x1d\x1d\x1d\x1d\
    \x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\
    \x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\x1d\xff\xff\xff\xff\xff\xff\xff\xff\xff\x17\xff\0\0\xf7\0\0\xff\xff\xff\xff\
    \xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\0\0\0\0\0\0\0\x0e\0\0\0\0\0\0\0\0\0\0\x86\0\0\0\0\0\0\0\0\x96\
    \x96\x96\x96\x96\x96\x96\x96\x96\x96\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\
    \xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\
    \x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\
    \x96\x96\x96\x96\x96\x96\x96\xfe\x0a\xff\xff\xff\0\0\0\0\0\0\0\0\0\xb7\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\
    \x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x93\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x8b\0\x8b\x8b\0\0\09\0\0\0\0\0\0\0\0\0\0\0\0\xb7\0\0\0\0\0\
    \0\0\0\0\0\0\0\0\0\0\0\0\0\0\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x96\x93\0\0\0\0\0\0\
    \0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x8b\0\x8b\x8b\0\0\09\0\0\0\0\0\0\0\0\0\0\0\0\x01\0\0\0\0\0\0\0\0SpTL\x01\0\0\0i\x0b\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\xf7\0\0\xff\
    \xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\x17\xff\0\0\xf7\0\0\xff\xff\xff\xff\xff\xff\0\0:\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\0\0\0\0\
    \xff\xff\x0e\xff\0";

#[test]
fn a_closed_line_round_its_own_box_is_written_again_as_a_rectangle() {
    let mut renderer = Renderer::with_shared_fonts(diacraft_engine::measure::use_bundled_fonts());
    for input in BOXED_LINES {
        scene_write(&mut renderer, input);
    }
}

/// What the law takes for the same drawing, and no more: each corner of the box once, gone round in order.
#[test]
fn the_law_takes_a_line_for_a_box_only_where_it_goes_round_that_box() {
    let line =
        |points: serde_json::Value| json!({ "type": "line", "x": 10.0, "y": 20.0, "points": points, "startArrowhead": null, "endArrowhead": null });
    let rectangle = as_box(&line(json!([[0, 0], [-4, 0], [-4, -2], [0, -2], [0, 0]])), "rectangle").unwrap();
    assert_eq!((rectangle["type"].as_str(), rectangle["x"].as_f64(), rectangle["y"].as_f64()), (Some("rectangle"), Some(6.0), Some(18.0)));
    let diamond = as_box(&line(json!([[2, 0], [4, 1], [2, 2], [0, 1], [2, 0]])), "diamond").unwrap();
    assert_eq!((diamond["type"].as_str(), diamond["x"].as_f64(), diamond["y"].as_f64()), (Some("diamond"), Some(10.0), Some(20.0)));
    for (kind, points) in [
        ("rectangle", json!([[0, 0], [4, 0], [4, 2], [0, 2]])),
        ("rectangle", json!([[0, 0], [4, 2], [4, 0], [0, 2], [0, 0]])),
        ("rectangle", json!([[0, 0], [4, 0], [4, 2], [1, 2], [0, 0]])),
        ("rectangle", json!([[0, 0], [4, 0], [4, 0], [0, 0], [0, 0]])),
        ("diamond", json!([[0, 0], [4, 0], [4, 2], [0, 2], [0, 0]])),
        ("ellipse", json!([[0, 0], [4, 0], [4, 2], [0, 2], [0, 0]])),
    ] {
        assert_eq!(as_box(&line(points.clone()), kind), None, "{kind}: {points}");
    }
}

#[test]
fn a_connector_glued_to_what_draws_nothing_is_written_again_as_a_line() {
    let mut renderer = Renderer::with_shared_fonts(diacraft_engine::measure::use_bundled_fonts());
    scene_write(&mut renderer, GLUED_TO_NOTHING);
}

/// Only an arrow without line ends, held by none of the elements that are drawn.
#[test]
fn the_law_takes_an_arrow_for_a_line_only_where_nothing_holds_it() {
    let arrow = |kind: &str, start: serde_json::Value, end: serde_json::Value| json!({ "type": kind, "startArrowhead": start, "endArrowhead": null, "startBinding": null, "endBinding": end });
    let (none, glued) = (serde_json::Value::Null, json!({ "elementId": "box" }));
    let (nobody, held) = (HashSet::new(), HashSet::from(["box".to_owned()]));
    assert!(is_loose(&arrow("arrow", none.clone(), glued.clone()), &nobody));
    assert!(is_loose(&arrow("arrow", none.clone(), none.clone()), &held));
    assert!(!is_loose(&arrow("arrow", none.clone(), glued.clone()), &held));
    assert!(!is_loose(&arrow("arrow", json!("triangle"), glued), &nobody));
    assert!(!is_loose(&arrow("line", none.clone(), none), &nobody));
}

#[test]
#[expect(clippy::cast_possible_truncation, reason = "a byte is the low bits of the generator's state")]
fn the_law_holds_for_drawings_made_from_bytes() {
    let mut renderer = Renderer::with_shared_fonts(diacraft_engine::measure::use_bundled_fonts());
    scene_write(&mut renderer, b"");
    let mut broken = Vec::new();
    let mut state = 0x2545_F491_4F6C_DD1D_u64;
    for round in 0..400_usize {
        let mut input = Vec::new();
        for _ in 0..16 + round {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            input.push((state >> 32) as u8);
        }
        // Every input is tried, so that one run names each that breaks the law: the test's output holds its words.
        if catch_unwind(AssertUnwindSafe(|| scene_write(&mut renderer, &input))).is_err() {
            broken.push(round);
        }
    }
    assert!(broken.is_empty(), "the law does not hold for {} drawings: {broken:?}", broken.len());
}
