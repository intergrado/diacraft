//! Where the label of an arrow stands after the open and after a recalculation: where the file puts it.
use crate::support::*;
use diacraft_scenejson::{Limits, read};
use serde_json::{Value, json};

/// The paths: straight ones, one with two bends, and ones whose first or last point is saved twice, as a click that ends an arrow saves it, or nearly so.
const LEVEL: &[(f64, f64)] = &[(0., 0.), (200., 0.)];
const UPRIGHT: &[(f64, f64)] = &[(0., 0.), (0., -200.)];
const SLANTED: &[(f64, f64)] = &[(0., 0.), (160., 90.)];
const LEFTWARD: &[(f64, f64)] = &[(0., 0.), (-200., 0.)];
const BENDS: &[(f64, f64)] = &[(0., 0.), (90., 0.), (90., -70.), (240., -40.)];
const BENDS_DOUBLED: &[(f64, f64)] = &[(0., 0.), (100., -30.), (137., 91.), (137., 91.)];
const LEFT_DOUBLED: &[(f64, f64)] = &[(0., 0.), (-90., 40.), (-133., -57.), (-133., -57.)];
const BENDS_SLIVER: &[(f64, f64)] = &[(0., 0.), (100., -30.), (137., 91.), (137.000_000_000_01, 91.)];
const DOUBLED_FIRST: &[(f64, f64)] = &[(0., 0.), (0., 0.), (100., -30.), (137., 91.)];
const SLIVER_FIRST: &[(f64, f64)] = &[(0., 0.), (0.000_000_000_01, 0.), (100., -30.), (137., 91.)];

/// The shapes of one arrow and its label: the arrow's `points` are relative to its `x`, `y`, the label's middle too.
#[derive(Clone, Copy)]
struct Case {
    name: &'static str,
    points: &'static [(f64, f64)],
    middle: (f64, f64),
    share: Option<f64>,
    rounded: bool,
}

const fn case(name: &'static str, points: &'static [(f64, f64)], middle: (f64, f64)) -> Case {
    Case { name, points, middle, share: None, rounded: false }
}

/// The place beside the leg that ends the path, `past` beyond its end and `left` of the way of travel, in the file's frame (y down).
fn past_end(points: &[(f64, f64)], past: f64, left: f64) -> (f64, f64) {
    let (end, from) = last_leg(points);
    let (dx, dy) = (end.0 - from.0, end.1 - from.1);
    let len = dx.hypot(dy);
    let (ux, uy) = (dx / len, dy / len);
    (end.0 + ux * past + uy * left, end.1 + uy * past - ux * left)
}

/// The end of the path and the nearest earlier point that is not one with it.
fn last_leg(points: &[(f64, f64)]) -> ((f64, f64), (f64, f64)) {
    let end = *points.last().unwrap();
    let from = *points.iter().rev().find(|p| (p.0 - end.0).hypot(p.1 - end.1) > 0.01).unwrap();
    (end, from)
}

/// The place beside the leg that starts the path, `past` before its start and `left` of the way of travel.
fn before_start(points: &[(f64, f64)], past: f64, left: f64) -> (f64, f64) {
    let start = points[0];
    let next = *points.iter().find(|p| (p.0 - start.0).hypot(p.1 - start.1) > 0.01).unwrap();
    let (dx, dy) = (next.0 - start.0, next.1 - start.1);
    let len = dx.hypot(dy);
    let (ux, uy) = (dx / len, dy / len);
    (start.0 - ux * past + uy * left, start.1 - uy * past - ux * left)
}

/// The scene of the case: the label first, then the arrow.
fn scene(c: &Case) -> Vec<u8> {
    let (ox, oy) = (400., 400.);
    let xs: Vec<f64> = c.points.iter().map(|p| p.0).collect();
    let ys: Vec<f64> = c.points.iter().map(|p| p.1).collect();
    let span = |v: &[f64]| v.iter().copied().fold(f64::NEG_INFINITY, f64::max) - v.iter().copied().fold(f64::INFINITY, f64::min);
    let mut arrow = rect("owner", ox, oy, span(&xs), span(&ys));
    arrow["type"] = json!("arrow");
    arrow["points"] = Value::Array(c.points.iter().map(|p| json!([p.0, p.1])).collect());
    if c.rounded {
        arrow["roundness"] = json!({"type": 2});
    }
    let mut label = rect("label", ox + c.middle.0 - 20., oy + c.middle.1 - 12., 40., 24.);
    label["type"] = json!("text");
    label["text"] = json!("label");
    label["containerId"] = json!("owner");
    if let Some(share) = c.share {
        label["labelPosition"] = json!(share);
    }
    encoded(&[label, arrow])
}

/// How far the middle of the label is from where the file puts it, in inches, at the open and after a recalculation. The arrow's begin is its first point.
fn off(c: &Case) -> (f64, f64) {
    let mut r = read(&scene(c), &Limits::default()).unwrap();
    let want = |r: &diacraft_scenejson::Read| {
        let (bx, by) = (number(&r.doc, 2, "BeginX"), number(&r.doc, 2, "BeginY"));
        let first = c.points[0];
        (bx + (c.middle.0 - first.0) / 96., by - (c.middle.1 - first.1) / 96.)
    };
    let gap = |r: &diacraft_scenejson::Read| {
        let (x, y) = want(r);
        (number(&r.doc, 1, "PinX") - x).hypot(number(&r.doc, 1, "PinY") - y)
    };
    let opened = gap(&r);
    let commit = diacraft_calc::commit(&mut r.doc, &Default::default(), Default::default());
    assert_eq!(commit.skipped, 0, "{}", c.name);
    (opened, gap(&r))
}

fn check(cases: &[Case]) {
    let mut wrong = Vec::new();
    for c in cases {
        let (opened, again) = off(c);
        if opened > 0.01 || again > 0.01 {
            wrong.push(format!("{}: {opened:.3} in at the open, {again:.3} in after a recalculation", c.name));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Each path with its label past the end, before the start and beside the middle, with and without `labelPosition`.
fn placed(name: &'static str, points: &'static [(f64, f64)], rounded: bool) -> Vec<Case> {
    let beside = {
        let (end, from) = last_leg(points);
        ((end.0 + from.0) * 0.5 + 9., (end.1 + from.1) * 0.5 - 17.)
    };
    let places = [past_end(points, 40., 12.), past_end(points, 25., -30.), before_start(points, 30., 14.), beside];
    let shares = [None, Some(1.), Some(0.), Some(0.5)];
    let mut cases = Vec::new();
    for middle in places {
        for share in shares {
            cases.push(Case { rounded, share, ..case(name, points, middle) });
        }
    }
    cases
}

#[test]
fn a_label_stands_where_the_file_puts_it_beside_a_straight_arrow() {
    check(
        &[placed("level", LEVEL, false), placed("upright", UPRIGHT, false), placed("slanted", SLANTED, false), placed("leftward", LEFTWARD, false)]
            .concat(),
    );
}

#[test]
fn a_label_stands_where_the_file_puts_it_beside_an_arrow_with_bends_and_a_rounded_one() {
    check(&[placed("bends", BENDS, false), placed("rounded", BENDS, true)].concat());
}

#[test]
fn a_label_stands_where_the_file_puts_it_when_the_last_point_is_saved_twice() {
    check(
        &[
            placed("doubled end", BENDS_DOUBLED, false),
            placed("doubled end, leftward", LEFT_DOUBLED, false),
            placed("sliver at the end", BENDS_SLIVER, false),
        ]
        .concat(),
    );
}

#[test]
fn a_label_stands_where_the_file_puts_it_when_the_first_point_is_saved_twice() {
    check(&[placed("doubled start", DOUBLED_FIRST, false), placed("sliver at the start", SLIVER_FIRST, false)].concat());
}
