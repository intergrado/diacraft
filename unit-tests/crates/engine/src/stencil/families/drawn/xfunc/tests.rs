//! The sizes the Cross-Functional Flowchart's masters drop at, by the units of the page: the metric file's, and the US file's as read from drops into a US flowchart.

use serde_json::json;

use crate::stencil::flowchart::b01_tests::{blank, metric, number, run};

/// The `Width` and `Height` in inches of the shape a drop of `master` makes on a blank page of the given units.
fn dropped(master: &str, us: bool) -> (f64, f64) {
    let mut s = blank();
    if !us {
        metric(&mut s);
    }
    let answer = run(&mut s, "shape.drop", json!({"master": master, "page": 1, "x": 4.0, "y": 5.0}));
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    (number(&mut s, id, "Width"), number(&mut s, id, "Height"))
}

#[test]
fn the_lanes_and_the_hidden_parts_drop_at_the_size_of_the_pages_units() {
    let mut wrong = Vec::new();
    for (master, us_inches, metric_mm) in [
        ("xfunc.swimlane", (10.5, 1.25), (197.3, 30.0)),
        ("xfunc.swimlane-vertical", (1.5, 10.5), (45.0, 274.3)),
        ("xfunc.frame", (6.0, 4.0), (150.0, 100.0)),
        ("xfunc.lane-list", (5.0, 4.0), (125.0, 100.0)),
        ("xfunc.phase-list", (4.0, 5.0), (100.0, 150.0)),
    ] {
        for (us, want) in [(true, us_inches), (false, (metric_mm.0 / 25.4, metric_mm.1 / 25.4))] {
            let got = dropped(master, us);
            if (got.0 - want.0).abs() > 1e-9 || (got.1 - want.1).abs() > 1e-9 {
                wrong.push(format!("{master} us={us}: {got:?} expected {want:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
