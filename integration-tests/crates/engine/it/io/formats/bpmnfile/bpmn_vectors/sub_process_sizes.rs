//! An expanded sub-process keeps the size its file gives it when a step of it is drawn past its side, and one that holds its steps grows as needed (`docs/commands/containers.md`). A
//! model says nothing of it, so the open gives the first the Automatic Resize None.

use super::*;

/// Two sub-processes, `S` with a step `B` drawn half outside and `T` with its step inside.
const MODEL: &str = r#"<bpmn:subProcess id="S"><bpmn:task id="A"/><bpmn:task id="B"/></bpmn:subProcess><bpmn:subProcess id="T"><bpmn:task id="C"/></bpmn:subProcess>"#;

/// The places in units of the file, 96 to the inch.
const PLACES: [(&str, [f64; 4]); 5] = [
    ("S", [96.0, 96.0, 288.0, 192.0]),
    ("A", [144.0, 144.0, 96.0, 72.0]),
    ("B", [316.8, 144.0, 96.0, 72.0]),
    ("T", [480.0, 96.0, 288.0, 192.0]),
    ("C", [576.0, 144.0, 96.0, 72.0]),
];

fn opened() -> Opened {
    let shapes: String = PLACES
        .iter()
        .map(|(of, bounds)| if matches!(*of, "S" | "T") { shape_with(of, *bounds, r#"isExpanded="true""#) } else { shape(of, *bounds) })
        .collect();
    open(&defs(&format!(r#"<bpmn:process id="p">{MODEL}</bpmn:process>{}"#, diagram(&shapes))))
}

/// The Automatic Resize of the sub-process `of`, as the menu marks it.
fn resize(o: &mut Opened, of: &str) -> Value {
    let id = o.of(of);
    run(&mut o.s, "container.info", json!({"ids": [id]}))["containers"][0]["resize"].clone()
}

fn assert_size(what: &str, o: &Opened, of: &str, [w, h]: [f64; 2]) {
    let [width, height] = o.nums(of, ["Width", "Height"]);
    assert!((width - w).abs() < 1.0e-6 && (height - h).abs() < 1.0e-6, "{what}: {of} is {width} by {height}, want {w} by {h}");
}

#[test]
fn a_sub_process_that_a_step_stands_out_of_keeps_its_size() {
    let mut o = opened();
    assert_eq!([resize(&mut o, "S"), resize(&mut o, "T")], ["none", "expand"]);
    let steps = ["S", "A", "B", "T", "C"].map(|of| o.of(of));
    for (what, params) in [
        ("a move of all", json!({"ids": steps, "dx": 0.01, "dy": 0.0})),
        ("a move of the step outside", json!({"ids": [steps[2]], "dx": 0.05, "dy": 0.0})),
        ("a move of the step inside", json!({"ids": [steps[1]], "dx": 0.01, "dy": 0.0})),
    ] {
        run(&mut o.s, "shape.move", params);
        assert_size(what, &o, "S", [3.0, 2.0]);
        assert_size(what, &o, "T", [3.0, 2.0]);
    }
    // The other one grows for its step: its right side goes to 8.15 in, and the sub-process begins at 5.01.
    run(&mut o.s, "shape.move", json!({"ids": [steps[4]], "dx": 1.14, "dy": 0.0}));
    let [width, _] = o.nums("T", ["Width", "Height"]);
    assert!(width > 3.1, "it holds the step and the margin: {width}");
    assert_size("the other one grew", &o, "S", [3.0, 2.0]);
}
