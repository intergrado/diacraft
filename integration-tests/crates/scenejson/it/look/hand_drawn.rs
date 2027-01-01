//! A scene drawn by hand opens with the cells of a sketched shape, its hatches as fill patterns.
use crate::support::*;
use diacraft_scenejson::{Limits, Read, read};
use serde_json::{Value, json};

/// The six cells of a sketched shape, `SketchLineChange` and `SketchSeed` last.
const SKETCH: [&str; 6] = ["SketchEnabled", "SketchAmount", "SketchFillChange", "SketchLineWeight", "SketchLineChange", "SketchSeed"];
const LOOP: [[i32; 2]; 4] = [[0, 0], [50, 0], [50, 40], [0, 0]];
const OPEN: [[i32; 2]; 3] = [[0, 0], [40, 10], [80, 0]];

fn opened(elements: &[Value]) -> Read {
    read(&encoded(elements), &Limits::default()).unwrap()
}

/// A rectangle 96 by 48 px with `fields` over its own.
fn with(fields: Value) -> Value {
    let mut e = rect("a", 0., 0., 96., 48.);
    for (key, value) in fields.as_object().unwrap() {
        e[key] = value.clone();
    }
    e
}

fn counted(r: &Read, class: &str) -> u64 {
    r.report.notes.get(&format!("scenejson_{class}")).map_or(0, |n| n.count)
}

/// The number shape 1 holds in `name`, or `None` for no such cell.
fn held(r: &Read, name: &str) -> Option<f64> {
    r.doc.pages.get(0).unwrap().shapes.get(0).unwrap().sheet.cells.get(name)?.value.as_ref()?.number()
}

fn text_of(r: &Read, name: &str) -> String {
    r.doc.pages.get(0).unwrap().shapes.get(0).unwrap().sheet.cells.get(name).unwrap().value.as_ref().unwrap().text().to_owned()
}

/// The six sketch cells of shape 1, in the order of [`SKETCH`].
fn sketch_cells(r: &Read) -> [Option<f64>; 6] {
    SKETCH.map(|name| held(r, name))
}

#[test]
fn v24_a_rectangle_opens_sketched_as_hand_drawn_and_a_clean_one_does_not() {
    // Seed 70000 leaves 4464 over 65,536.
    let r = opened(&[with(json!({"seed": 70000}))]);
    assert_eq!(sketch_cells(&r), [Some(1.), Some(8.), Some(0.2), Some(0.), Some(0.1), Some(4464.)], "a missing roughness is 1");
    assert!(r.report.notes.is_empty(), "{:?}", r.report.notes);
    for roughness in [json!(0.5), json!(1)] {
        let r = opened(&[with(json!({"seed": 70000, "roughness": roughness}))]);
        assert_eq!(sketch_cells(&r), [Some(1.), Some(8.), Some(0.2), Some(0.), Some(0.1), Some(4464.)], "{roughness}");
    }
    for roughness in [json!(1.5), json!(2), json!(3), json!(10)] {
        let r = opened(&[with(json!({"seed": 70000, "roughness": roughness}))]);
        assert_eq!(sketch_cells(&r), [Some(1.), Some(8.), Some(0.2), Some(0.), Some(0.175), Some(4464.)], "{roughness}");
        assert!(r.report.notes.is_empty(), "{:?}", r.report.notes);
    }
    let r = opened(&[with(json!({"seed": 70000, "roughness": 0}))]);
    assert_eq!(sketch_cells(&r), [None; 6]);
    assert!(r.report.notes.is_empty(), "{:?}", r.report.notes);
}

#[test]
fn every_kind_the_editor_draws_by_hand_opens_sketched() {
    for (kind, points) in [("rectangle", &[][..]), ("diamond", &[]), ("ellipse", &[]), ("iframe", &[]), ("embeddable", &[]), ("stickynote", &[])]
        .into_iter()
        .chain([("line", &OPEN[..]), ("line", &LOOP), ("arrow", &OPEN)])
    {
        let r = opened(&[with(json!({"type": kind, "points": points, "roughness": 1}))]);
        assert_eq!(held(&r, "SketchEnabled"), Some(1.), "{kind} {points:?}");
    }
}

#[test]
fn a_text_a_picture_a_stroke_and_a_frame_hold_no_sketch_cell() {
    for (kind, fields) in [
        ("text", json!({"text": "Words"})),
        ("image", json!({})),
        ("freedraw", json!({"points": OPEN})),
        ("freedraw", json!({"points": LOOP, "backgroundColor": "#a5d8ff"})),
        ("frame", json!({"name": "Plan"})),
        ("magicframe", json!({})),
    ] {
        let mut e = with(fields);
        e["type"] = json!(kind);
        e["roughness"] = json!(2);
        let r = opened(&[e]);
        assert_eq!(sketch_cells(&r), [None; 6], "{kind}");
        assert_eq!(counted(&r, "sketch_approximated"), 0, "{kind}");
    }
}

#[test]
fn v30_the_three_hatches_open_as_fill_patterns_over_a_clear_ground() {
    // The zigzag alone is near and not exact.
    for (style, pattern, near) in [("hachure", 2., 0), ("cross-hatch", 4., 0), ("zigzag", 2., 1)] {
        let r = opened(&[with(json!({"backgroundColor": "#a5d8ff", "fillStyle": style, "roughness": 0, "opacity": 50}))]);
        assert_eq!(held(&r, "FillPattern"), Some(pattern), "{style}");
        assert_eq!(text_of(&r, "FillForegnd"), "#A5D8FF", "{style}");
        assert_eq!(held(&r, "FillForegndTrans"), Some(0.5), "{style}");
        assert_eq!(text_of(&r, "FillBkgnd"), "#FFFFFF", "{style}");
        assert_eq!(held(&r, "FillBkgndTrans"), Some(1.), "{style}");
        assert_eq!(counted(&r, "fill_approximated"), near, "{style}");
    }
    // A solid fill says nothing of a ground.
    let r = opened(&[with(json!({"backgroundColor": "#a5d8ff", "roughness": 0}))]);
    assert_eq!((held(&r, "FillPattern"), held(&r, "FillBkgndTrans")), (Some(1.), None));
    // A closed line with a fill is filled, and so hatched.
    let r = opened(&[with(json!({"type": "line", "points": LOOP, "backgroundColor": "#a5d8ff", "fillStyle": "cross-hatch"}))]);
    assert_eq!(held(&r, "FillPattern"), Some(4.));
}

#[test]
fn a_pattern_with_nothing_to_fill_is_no_pattern_and_no_note() {
    let nothing = [json!("transparent"), json!("#a5d8ff00"), json!(""), Value::Null];
    for style in ["hachure", "cross-hatch", "zigzag"] {
        for background in nothing.iter().map(Some).chain([None]) {
            let mut e = with(json!({"fillStyle": style, "roughness": 0}));
            if let Some(colour) = background {
                e["backgroundColor"] = colour.clone();
            }
            let r = opened(&[e]);
            assert_eq!(held(&r, "FillPattern"), Some(0.), "{style} {background:?}");
            assert_eq!(held(&r, "FillBkgndTrans"), None, "{style} {background:?}");
            assert_eq!(counted(&r, "fill_approximated"), 0, "{style} {background:?}");
        }
    }
    // The same with a colour is patterned.
    let r = opened(&[with(json!({"fillStyle": "zigzag", "backgroundColor": "#a5d8ff"}))]);
    assert_eq!((held(&r, "FillPattern"), counted(&r, "fill_approximated")), (Some(2.), 1));
}

#[test]
fn a_hostile_roughness_is_read_as_one_and_counted() {
    for roughness in [json!(-1), json!(1e300), json!("x"), json!([]), json!({}), json!(true), json!(11)] {
        let r = opened(&[with(json!({"roughness": roughness}))]);
        assert_eq!(held(&r, "SketchLineChange"), Some(0.1), "{roughness}");
        assert_eq!(counted(&r, "style_defaulted"), 1, "{roughness}");
        assert_eq!(counted(&r, "sketch_approximated"), 0, "{roughness}");
    }
}

#[test]
fn a_seed_gives_its_remainder_and_one_that_is_no_whole_number_is_one() {
    for (seed, want) in [
        (json!(1), 1.),
        (json!(0), 0.),
        (json!(65535), 65535.),
        (json!(65536), 0.),
        (json!(-5), 65531.),
        (json!(-65536), 0.),
        (json!(1.5), 1.),
        (json!(1_099_511_627_776_u64), 0.),
        (json!(1_099_511_627_783_u64), 7.),
        (json!(1e300), 0.),
        (json!(-1e300), 0.),
        (json!("7"), 1.),
        (json!(null), 1.),
    ] {
        let r = opened(&[with(json!({"seed": seed}))]);
        assert_eq!(held(&r, "SketchSeed"), Some(want), "{seed}");
        assert!(held(&r, "SketchSeed").unwrap().is_sign_positive(), "{seed}");
    }
    assert_eq!(held(&opened(&[with(json!({}))]), "SketchSeed"), Some(1.), "a missing seed");
}

/// A line of `segments` pieces, each 10 px long, turning a corner at each.
fn teeth(segments: usize) -> Vec<[usize; 2]> {
    (0..=segments).map(|at| [at * 6, (at % 2) * 8]).collect()
}

#[test]
fn a_line_with_more_points_than_a_sketch_moves_is_counted() {
    // A sketch moves 2,800 points of a shape at most: 10 a segment on its outline, as many again on its fill.
    for (segments, noted) in [(280, 0), (281, 1)] {
        let r = opened(&[with(json!({"type": "line", "points": teeth(segments)}))]);
        assert_eq!(counted(&r, "sketch_approximated"), noted, "{segments}");
        assert_eq!(held(&r, "SketchEnabled"), Some(1.), "the cells are written either way");
    }
    // Back to its start and filled: the outline and the fill outline count.
    for (segments, noted) in [(139, 0), (140, 1)] {
        let mut points = teeth(segments);
        points.push([0, 0]);
        let r = opened(&[with(json!({"type": "line", "points": points, "backgroundColor": "#a5d8ff"}))]);
        assert_eq!(counted(&r, "sketch_approximated"), noted, "{segments}");
    }
    // No piece is too short to count: pieces under a twentieth of an inch take their points as any other.
    let short: Vec<[f64; 2]> = (0..1_000).map(|at| [f64::from(at) * 2., f64::from(at % 2)]).collect();
    let r = opened(&[with(json!({"type": "line", "points": short}))]);
    assert_eq!(counted(&r, "sketch_approximated"), 1);
    // A piece of no length takes no points: a line with each of its points written twice counts as with each once.
    let twice: Vec<[usize; 2]> = teeth(280).into_iter().flat_map(|point| [point, point]).collect();
    let r = opened(&[with(json!({"type": "line", "points": twice}))]);
    assert_eq!(counted(&r, "sketch_approximated"), 0);
    // A clean line is drawn whole however many its points are.
    let r = opened(&[with(json!({"type": "line", "points": teeth(500), "roughness": 0}))]);
    assert_eq!(counted(&r, "sketch_approximated"), 0);
}

#[test]
fn a_text_a_picture_and_a_rectangle_without_a_width_are_counted_together() {
    let mut text = with(json!({"type": "text", "text": "Words", "width": 0}));
    text["id"] = json!("t");
    let mut picture = with(json!({"type": "image", "width": 0}));
    picture["id"] = json!("p");
    let mut flat = with(json!({"width": 0}));
    flat["id"] = json!("r");
    let r = opened(&[text, picture, flat]);
    assert_eq!(counted(&r, "degenerate_shape"), 3);
}
