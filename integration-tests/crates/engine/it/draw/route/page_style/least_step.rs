//! **The least step of a line that turns, on a page with a color scheme**: 0.176 inch on paper out of an end, and two thirds of it for what the line asks for past its
//! turn. A page with none goes by its space between shapes alone. Places are in millimeters on paper, and up is more.

use diacraft_engine::Session;
use serde_json::{Value, json};

use super::flow_turns::{assert_none, point};
use super::turns::{BOTTOM, LEFT, RIGHT, TOP};
use crate::draw::shapes::edit::{doc, id_of};
use crate::run;
use crate::support::odg_build::Dir;
use crate::support::stencil_box::stencil_box;

const MM: f64 = 1.0 / 25.4;
/// The least step, and two thirds of it.
const STEP: f64 = 0.176 * 25.4;
const LEG: f64 = STEP / 1.5;
/// The middle of the first box, and the size of most.
const FIRST: P = (50.0, 150.0);
const SIZE: P = (25.0, 15.0);

type P = (f64, f64);

/// A new metric drawing whose page has the usual spaces of one, 7.5, 5 and 2.5 mm, routes by `style` and has the color scheme `scheme`.
fn metric(style: u32, scheme: u32) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "metric"}));
    run(&mut s, "page.auto_size", json!({"on": false}));
    spaced(&mut s, (7.5, 7.5), 2.5);
    set_page(&mut s, "RouteStyle", style);
    set_page(&mut s, "ColorSchemeIndex", scheme);
    s
}

fn set_page(s: &mut Session, cell: &str, number: u32) {
    run(s, "sheet.set_cell", json!({"page": 1, "cell": cell, "formula": number.to_string()}));
}

/// Gives the page `between` between its shapes across and up, and `node` from a connector to a shape.
fn spaced(s: &mut Session, between: P, node: f64) {
    let pair = |(x, y): P| json!({"x": x * MM, "y": y * MM});
    let spaces = json!({"between_shapes": pair(between), "shape_size": pair((5.0, 5.0)), "connector_to_shape": pair((node, node)), "split": false});
    run(s, "page.set_routing", spaces);
}

/// Two boxes of `size` with a point at the middle of each side, the second `by` from the first.
fn boxes(s: &mut Session, size: P, by: P) -> [u32; 2] {
    [FIRST, (FIRST.0 + by.0, FIRST.1 + by.1)].map(|at| {
        let corner = |sign: f64| [(at.0 + sign * size.0 / 2.0) * MM, (at.1 + sign * size.1 / 2.0) * MM];
        stencil_box(s, [corner(-1.0), corner(1.0)])
    })
}

fn path(s: &mut Session, line: u32) -> Vec<P> {
    let points: Vec<P> = serde_json::from_value(run(s, "connector.path", json!({"id": line}))["points"].clone()).unwrap();
    points.into_iter().map(|(x, y)| (x / MM, y / MM)).collect()
}

/// The line between two new boxes, from point to point or, with no `points`, from whole to whole.
fn line(s: &mut Session, size: P, by: P, points: Option<(u32, u32)>) -> Vec<P> {
    let [a, b] = boxes(s, size, by);
    let (from, to): (Value, Value) = points.map_or((json!({"id": a}), json!({"id": b})), |(p, q)| (point(a, p), point(b, q)));
    let line = id_of(&run(s, "connector.add", json!({"page": 1, "from": from, "to": to})));
    path(s, line)
}

/// What is wrong with the path `got` that is to be `want`.
fn off(what: &str, got: &[P], want: &[P]) -> Option<String> {
    let same = got.len() == want.len() && got.iter().zip(want).all(|(a, b)| (a.0 - b.0).abs() < 1.0e-4 && (a.1 - b.1).abs() < 1.0e-4);
    (!same).then(|| format!("{what}: the line is {got:?}, want {want:?}"))
}

/// What `check` finds on a page of each of the two right-angle styles, with a color scheme and with none.
fn on_each_page(mut check: impl FnMut(&mut Session, bool, &str) -> Option<String>) -> Vec<Option<String>> {
    let pages = [(0, 59), (0, 0), (1, 59), (1, 0)];
    pages.map(|(style, scheme)| check(&mut metric(style, scheme), scheme != 0, &format!("style {style}, scheme {scheme}"))).into()
}

/// The middle leg of a line from the right side of the first box to the left side of one of its size, `right` and `up` from it.
fn from_side_to_side(right: f64, up: f64, turn: f64) -> [P; 4] {
    let x = 62.5 + turn;
    [(62.5, 150.0), (x, 150.0), (x, 150.0 + up), (37.5 + right, 150.0 + up)]
}

// ---- where a line turns ----

#[test]
fn a_line_between_two_points_turns_the_least_step_out_of_the_first() {
    let mut wrong = Vec::new();
    for lower in [2.0, 5.0, 10.0, 30.0] {
        wrong.extend(on_each_page(|s, has_scheme, page| {
            let want = from_side_to_side(50.0, -lower, if has_scheme { STEP } else { 3.75 });
            off(&format!("{lower} lower, {page}"), &line(s, SIZE, (50.0, -lower), Some((RIGHT, LEFT))), &want)
        }));
    }
    wrong.extend(on_each_page(|s, has_scheme, page| {
        let y = 142.5 - if has_scheme { STEP } else { 3.75 };
        off(&format!("downward, {page}"), &line(s, SIZE, (10.0, -50.0), Some((BOTTOM, TOP))), &[(50.0, 142.5), (50.0, y), (60.0, y), (60.0, 107.5)])
    }));
    // Each axis goes by its own cell: 5 mm across is too little, and 15 mm up and down does not help it.
    wrong.extend(on_each_page(|s, has_scheme, page| {
        spaced(s, (5.0, 15.0), 2.5);
        let want = from_side_to_side(50.0, -10.0, if has_scheme { STEP } else { 2.5 });
        off(&format!("5 mm across, {page}"), &line(s, SIZE, (50.0, -10.0), Some((RIGHT, LEFT))), &want)
    }));
    // Out of two sides that look the same way, and round.
    wrong.extend(on_each_page(|s, has_scheme, page| {
        let x = 62.5 + if has_scheme { STEP } else { 3.75 };
        off(&format!("round, {page}"), &line(s, SIZE, (0.0, -50.0), Some((RIGHT, RIGHT))), &[(62.5, 150.0), (x, 150.0), (x, 100.0), (62.5, 100.0)])
    }));
    assert_none(wrong);
}

#[test]
fn a_page_with_more_than_the_least_step_goes_by_its_own_space_and_one_drawn_to_a_scale_by_paper() {
    let mut wrong = Vec::new();
    for scheme in [59, 0] {
        let mut s = metric(0, scheme);
        spaced(&mut s, (9.525, 9.525), 3.175);
        let got = line(&mut s, SIZE, (50.0, -10.0), Some((RIGHT, LEFT)));
        wrong.push(off(&format!("0.375 in between shapes, scheme {scheme}"), &got, &from_side_to_side(50.0, -10.0, 4.7625)));
        let mut s = metric(0, scheme);
        run(&mut s, "page.scale", json!({"preset": "metric_1_50"}));
        let got = line(&mut s, SIZE, (50.0, -10.0), Some((RIGHT, LEFT)));
        wrong.push(off(&format!("at 1 to 50, scheme {scheme}"), &got, &from_side_to_side(50.0, -10.0, if scheme == 0 { 3.75 } else { STEP })));
    }
    assert_none(wrong);
}

#[test]
fn the_numbers_of_a_color_scheme_are_those_of_a_line_between_two_free_places() {
    assert_none([(60, STEP), (61, 3.75), (1000, 3.75), (1001, STEP)].map(|(code, turn)| {
        let got = line(&mut metric(0, code), SIZE, (50.0, -10.0), Some((RIGHT, LEFT)));
        off(&format!("scheme {code}"), &got, &from_side_to_side(50.0, -10.0, turn))
    }));
}

/// Where the step and what the line asks for past it do not fit between the two boxes, both are halved together until they do.
#[test]
fn between_boxes_near_each_other_the_step_is_halved() {
    let mut wrong = Vec::new();
    for (gap, with, without) in [
        (10.0, STEP, 3.75),
        (7.0, STEP / 2.0, 3.75),
        (6.0, STEP / 2.0, 1.875),
        (4.0, STEP / 2.0, 1.875),
        (3.0, STEP / 4.0, 0.9375),
        (2.0, STEP / 4.0, 0.9375),
        (1.0, STEP / 8.0, 0.46875),
    ] {
        wrong.extend(on_each_page(|s, has_scheme, page| {
            let want = from_side_to_side(25.0 + gap, -3.0, if has_scheme { with } else { without });
            off(&format!("{gap} apart, {page}"), &line(s, SIZE, (25.0 + gap, -3.0), Some((RIGHT, LEFT))), &want)
        }));
    }
    assert_none(wrong);
}

/// A gap as long as the step and what the line asks for past it together has no room for the two, whatever a rounding does to the sum: they are halved there as in a shorter gap.
#[test]
fn a_gap_of_just_the_two_lengths_together_is_too_short_for_them() {
    let mut wrong = Vec::new();
    let a_little = 0.001;
    let sum = 7.5 + 2.5;
    let with_scheme = 7.5 + LEG;
    for (gap, with, without) in [
        (with_scheme + a_little, 7.5, 7.5),
        (with_scheme, 3.75, 7.5),
        (sum + a_little, 3.75, 7.5),
        (sum, 3.75, 3.75),
        (sum - a_little, 3.75, 3.75),
        (with_scheme / 2.0, 1.875, 3.75),
        (sum / 2.0 + a_little, 1.875, 3.75),
        (sum / 2.0, 1.875, 1.875),
    ] {
        for (across, down) in [(3.0, 7.0), (0.3, 0.7), (1.0 / 3.0, 11.1)] {
            wrong.extend(on_each_page(|s, has_scheme, page| {
                spaced(s, (15.0, 15.0), 2.5);
                let turn = if has_scheme { with } else { without };
                let level = from_side_to_side(25.0 + gap, -down, turn);
                let (from, to) = (142.5, 142.5 - gap);
                let upright = [(50.0, from), (50.0, from - turn), (50.0 + across, from - turn), (50.0 + across, to)];
                let level = off(&format!("{gap} apart, {page}"), &line(s, SIZE, (25.0 + gap, -down), Some((RIGHT, LEFT))), &level);
                let upright = off(&format!("{gap} under, {page}"), &line(s, SIZE, (across, -15.0 - gap), Some((BOTTOM, TOP))), &upright);
                level.or(upright)
            }));
        }
    }
    assert_none(wrong);
}

/// A connector of an `.odg` drawing keeps the quarter inch of LibreOffice.
#[test]
fn a_line_of_an_odg_drawing_goes_out_by_a_quarter_inch_whatever_the_scheme() {
    let dir = Dir::new();
    let file = dir.path("line.odg");
    let mut s = metric(0, 59);
    let [a, b] = boxes(&mut s, SIZE, (0.0, -50.0));
    let line = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": point(a, RIGHT), "to": point(b, RIGHT)})));
    run(&mut s, "file.save_as", json!({"path": file}));
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": file}));
    let page = doc(&s).pages.get(0).unwrap().id;
    assert!(
        run(&mut s, "sheet.cell", json!({"page": page, "cell": "ColorSchemeIndex"}))["value"].as_f64() == Some(59.0),
        "the file keeps the scheme"
    );
    run(&mut s, "shape.move", json!({"ids": [b], "dx": 0.0, "dy": -10.0 * MM}));
    assert_none([off("moved", &path(&mut s, line), &[(62.5, 150.0), (68.85, 150.0), (68.85, 90.0), (62.5, 90.0)])]);
}

// ---- which sides a line between two whole shapes joins ----

/// The way with one corner is taken from where its last leg is as long as the page asks for, which is more on a page with a color scheme.
#[test]
fn two_shapes_a_little_off_level_are_joined_from_side_to_side_on_a_page_with_a_scheme_and_by_one_corner_on_another() {
    let mut wrong = Vec::new();
    for right in [35.0, 50.0, 80.0] {
        wrong.extend(on_each_page(|s, has_scheme, page| {
            let got = line(s, SIZE, (right, -10.0), None);
            let sides = from_side_to_side(right, -10.0, STEP);
            let bend = [(62.5, 150.0), (50.0 + right, 150.0), (50.0 + right, 147.5)];
            off(&format!("{right} to the right, {page}"), &got, if has_scheme { &sides } else { &bend })
        }));
    }
    for lower in [2.0, 5.0] {
        wrong.extend(on_each_page(|s, has_scheme, page| {
            let want = from_side_to_side(50.0, -lower, if has_scheme { STEP } else { 3.75 });
            off(&format!("{lower} lower, {page}"), &line(s, SIZE, (50.0, -lower), None), &want)
        }));
    }
    wrong.extend(on_each_page(|s, _, page| {
        off(&format!("30 lower, {page}"), &line(s, SIZE, (50.0, -30.0), None), &[(50.0, 142.5), (50.0, 120.0), (87.5, 120.0)])
    }));
    assert_none(wrong);
}

/// The last leg from which the way into the top opens, for two boxes 25 by 30 mm, the second 50 mm to the right.
#[test]
fn the_way_with_one_corner_opens_at_the_connector_to_shape_and_no_earlier_than_two_thirds_of_the_least_step() {
    let mut wrong = Vec::new();
    for (what, between, node, with, without) in [
        ("as it is", 7.5, 2.5, LEG, 2.5),
        ("1 mm to a shape", 7.5, 1.0, LEG, 1.0),
        ("4 mm to a shape", 7.5, 4.0, LEG, 2.5),
        ("6 mm to a shape", 7.5, 6.0, LEG, 2.5),
        ("3 mm between shapes", 3.0, 2.5, LEG, 1.0),
        ("15 mm between shapes", 15.0, 2.5, LEG, 2.5),
        ("30 mm between shapes", 30.0, 2.5, LEG, 2.5),
        ("4 mm to a shape and 15 mm between", 15.0, 4.0, 4.0, 4.0),
    ] {
        wrong.extend(on_each_page(|s, has_scheme, page| {
            spaced(s, (between, between), node);
            let limit = if has_scheme { with } else { without };
            let corners = [limit - 0.002, limit + 0.002].map(|leg| line(s, (25.0, 30.0), (50.0, -15.0 - leg), None).len());
            (corners != [4, 3]).then(|| format!("{what}, {page}: {corners:?} points just under a last leg of {limit} and just over it"))
        }));
    }
    assert_none(wrong);
}

/// The mirror images of the pair, which are ours: with a color scheme no way with one corner whose last leg is shorter than two thirds of the least step, and from there on what a page without one has.
#[test]
fn above_to_the_left_and_over_each_other_the_way_with_one_corner_opens_later_too() {
    let mut wrong = Vec::new();
    let beside = |leg: f64| 15.0 / 2.0 + leg;
    let over = |leg: f64| 25.0 / 2.0 + leg;
    for (what, by) in [
        ("above", &(|leg| (50.0, beside(leg))) as &dyn Fn(f64) -> P),
        ("to the left, below", &|leg| (-50.0, -beside(leg))),
        ("to the left, above", &|leg| (-50.0, beside(leg))),
        ("over it, to the right", &|leg| (over(leg), 50.0)),
        ("over it, to the left", &|leg| (-over(leg), 50.0)),
        ("under it, to the right", &|leg| (over(leg), -50.0)),
        ("under it, to the left", &|leg| (-over(leg), -50.0)),
    ] {
        for style in [0, 1] {
            let [with, without] = [59, 0].map(|scheme| line(&mut metric(style, scheme), SIZE, by(3.1), None));
            // A pair that a page without one joins from side to side turns by the least step, and is joined so too.
            let same = if without.len() == 3 { off("", &with, &without).is_none() } else { with.len() == without.len() };
            wrong.push((!same).then(|| format!("{what}, a leg of 3.1, style {style}: {with:?}, and without a scheme {without:?}")));
            let short = line(&mut metric(style, 59), SIZE, by(2.6), None);
            wrong.push((short.len() == 3).then(|| format!("{what}, a leg of 2.6, style {style}: {short:?}")));
        }
    }
    assert_none(wrong);
}

/// On a US page Connector to shape is more than two thirds of the least step, and a page at a scale has the same places on paper.
#[test]
fn a_us_page_has_one_limit_with_a_scheme_and_without_and_a_scale_moves_none() {
    let mut wrong = Vec::new();
    let inch = 25.4;
    for scheme in [59, 0] {
        for (lower, points) in [(0.49, 4), (0.5, 3)] {
            let mut s = metric(0, scheme);
            spaced(&mut s, (0.375 * inch, 0.375 * inch), 0.125 * inch);
            let got = line(&mut s, (inch, 0.75 * inch), (3.0 * inch, -lower * inch), None);
            wrong.push((got.len() != points).then(|| format!("US lengths, scheme {scheme}, {lower} in lower: {got:?}")));
        }
        for lower in [2.0, 10.0, 11.0, 30.0] {
            let plain = line(&mut metric(0, scheme), SIZE, (50.0, -lower), None);
            let mut s = metric(0, scheme);
            run(&mut s, "page.scale", json!({"preset": "metric_1_50"}));
            wrong.push(off(&format!("at 1 to 50, scheme {scheme}, {lower} lower"), &line(&mut s, SIZE, (50.0, -lower), None), &plain));
        }
    }
    assert_none(wrong);
}
