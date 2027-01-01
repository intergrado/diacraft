//! **Tightly Enclose keeps the stalls it closes on**: a strip that is closed holds as many whole stalls as before, and closing it
//! again changes nothing.

use serde_json::json;

use super::{drawing, drop, in_row, number, run, scale};
use crate::Session;

/// How far a width may be from the run of the stalls, in inches of the drawing.
const NEAR: f64 = 1.0e-6;

/// A parking strip on a page of `units`, its stalls at `angle`, stretched to `width`.
fn stretched(units: &str, angle: &str, width: &str) -> (Session, u32) {
    let mut s = drawing(units, "parking-roads");
    scale(&mut s, 200.0);
    let strip = drop(&mut s, "parking-roads", "parking-roads.parking-strip-1");
    run(&mut s, "shapedata.set", json!({"id": strip, "page": 1, "values": [{"row": "SAng", "value": angle}]}));
    run(&mut s, "sheet.set_cell", json!({"id": strip, "page": 1, "cell": "Width", "formula": width}));
    (s, strip)
}

/// Closes the strip twice: each time it holds `stalls` stalls and is as long as they are, `long` inches.
fn closes_on(s: &mut Session, strip: u32, stalls: f64, long: f64) {
    let count = |s: &Session| in_row(s, strip, "User", "StallCount", "Value");
    assert_eq!(count(s), stalls, "the stretched strip");
    for time in ["once", "twice"] {
        run(s, "shape.run_action", json!({"id": strip, "page": 1, "row": "TightlyEnclose"}));
        let width = number(s, strip, "Width");
        assert!((width - long).abs() < NEAR, "closed {time}: {width} in and not {long}");
        assert_eq!(count(s), stalls, "closed {time}, {width} in");
    }
}

/// The run of `stalls` stalls of `width` by `length` at `angle` degrees.
fn long(stalls: f64, width: f64, length: f64, angle: f64) -> f64 {
    let lean = angle.to_radians();
    stalls * width / lean.sin() + length * lean.cos()
}

#[test]
fn a_metric_strip_of_three_stalls_at_60_degrees_keeps_them() {
    let (mut s, strip) = stretched("metric", "60 deg", "11200 mm");
    closes_on(&mut s, strip, 3.0, long(3.0, 2500.0, 5000.0, 60.0) / 25.4);
}

#[test]
fn a_us_strip_of_four_stalls_at_70_degrees_keeps_them() {
    let (mut s, strip) = stretched("us", "70 deg", "40 ft");
    closes_on(&mut s, strip, 4.0, long(4.0, 96.0, 192.0, 70.0));
}
