//! A line's gradient is a fill's gradient on the stroke: radial, rectangular and along the path lie
//! over the box of the line's path, in all their colours. Every test builds its page in code and asserts pixels in paper
//! inches, red at the gradient's start and blue at its end.

use std::f64::consts::PI;

use diacraft_doc::{Document, RowKey};
use diacraft_render::{Parallel, SkipKind};
use diacraft_testkit::build::ShapeBuilder;

use crate::painting::fill::custom_patterns::{patterned_line, with_masters, zigzag_of};
use crate::support::*;

/// The square of most tests: its lower left corner and its side, in paper inches.
const SQUARE: (f64, f64, f64) = (4.0, 4.0, 2.0);

/// The layouts whose colours come in rings about an origin (1 to 7) and in nested rectangles (8 to 13).
const RADIAL: [u8; 7] = [1, 2, 3, 4, 5, 6, 7];
const STEPPED: [u8; 6] = [8, 9, 10, 11, 12, 13];

/// `sb` with a line gradient of the layout `dir`, red at 0 and blue at 1, its stops `trans` see-through.
pub(crate) fn gradient(sb: ShapeBuilder, dir: u8, trans: &str) -> ShapeBuilder {
    let stop = |sb: ShapeBuilder, ix: u32, colour: &str, at: &str| {
        sb.row_cell("LineGradient", None, RowKey::Ix(ix), "GradientStopColor", colour)
            .row_cell("LineGradient", None, RowKey::Ix(ix), "GradientStopPosition", at)
            .row_cell("LineGradient", None, RowKey::Ix(ix), "GradientStopColorTrans", trans)
    };
    let sb = sb.cell("LineGradientEnabled", "1").cell("LineGradientDir", &dir.to_string());
    stop(stop(sb, 0, "#FF0000", "0"), 1, "#0000FF", "1")
}

/// A 2 by 2 inch square at (4, 4) with no fill and a line 0.2 inch heavy.
fn square() -> ShapeBuilder {
    rect(1, 4.0, 4.0, 2.0, 2.0).cell("FillPattern", "0").cell("LineWeight", "0.2")
}

/// An open path from (4, 4), in the 2 by 2 inch box there, with no fill and a line 0.2 inch heavy.
fn open(rows: Vec<(&str, Vec<(&str, f64)>)>) -> ShapeBuilder {
    geom_flag(geometry_of(shape_at(1, 4.0, 4.0, 2.0, 2.0), rows), "NoFill", "1").cell("FillPattern", "0").cell("LineWeight", "0.2")
}

fn diagonal() -> ShapeBuilder {
    open(vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)]), ("LineTo", vec![("X", 2.0), ("Y", 2.0)])])
}

/// A 10 by 10 inch page of these shapes.
fn sheet(shapes: Vec<ShapeBuilder>) -> Document {
    let mut p = page(10.0, 10.0);
    for shape in shapes {
        p = p.shape(shape);
    }
    base().page(1, p).build()
}

/// The origin of a radial or rectangular layout as shares of the box from its lower left.
fn origin(dir: u8) -> (f64, f64) {
    match dir {
        1 | 8 => (1.0, 0.0),
        2 | 9 => (0.0, 0.0),
        4 => (0.5, 1.0),
        5 => (0.5, 0.0),
        6 | 11 => (1.0, 1.0),
        7 | 12 => (0.0, 1.0),
        _ => (0.5, 0.5),
    }
}

/// How far along the gradient the share (`u`, `v`) of the box lies: for a radial layout the distance from its origin over that to the farthest
/// corner, both in shares; for a rectangular one the greater share of the way to the far side, stepped in 24 rectangles.
fn t_of(dir: u8, u: f64, v: f64) -> f64 {
    let (ou, ov) = origin(dir);
    let (du, dv) = ((u - ou).abs(), (v - ov).abs());
    let (ru, rv) = (ou.max(1.0 - ou), ov.max(1.0 - ov));
    if dir <= 7 { (du.hypot(dv) / ru.hypot(rv)).min(1.0) } else { (((du / ru).max(dv / rv) * 24.0).ceil().clamp(1.0, 24.0) - 0.5) / 24.0 }
}

#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a channel, rounded and held to 0 to 255")]
fn channel(value: f64) -> u8 {
    value.round().clamp(0.0, 255.0) as u8
}

/// The colour the rule gives at (`x`, `y`) of a gradient over `of`, red to blue.
fn rule(dir: u8, of: (f64, f64, f64), x: f64, y: f64) -> (u8, u8, u8) {
    let t = t_of(dir, (x - of.0) / of.2, (y - of.1) / of.2);
    (channel(255.0 * (1.0 - t)), 0, channel(255.0 * t))
}

/// Asserts that every pixel of `area` that is wholly covered (no white shows) has the rule's colour, and says how many there were.
fn follows(pic: &Pic, dir: u8, of: (f64, f64, f64), area: (f64, f64, f64, f64), keep: impl Fn(f64, f64) -> bool) -> usize {
    // A band of a rectangular layout is a step of 10 or 11 in a channel, and a pixel on its edge holds both.
    let tol = if dir <= 7 { 8 } else { 14 };
    let mut checked = 0;
    let mut y = area.1 + 0.005;
    while y < area.3 {
        let mut x = area.0 + 0.005;
        while x < area.2 {
            if keep(x, y) && pic.at(x, y)[1] < 8 {
                assert!(
                    pic.is(x, y, rule(dir, of, x, y), tol),
                    "layout {dir} at ({x:.3}, {y:.3}): {:?}, not {:?}",
                    pic.at(x, y),
                    rule(dir, of, x, y)
                );
                checked += 1;
            }
            x += 0.01;
        }
        y += 0.01;
    }
    checked
}

#[test]
fn a_radial_line_gradient_lies_over_the_shapes_own_box() {
    // From the centre (3): the middle of the bottom side is at t = 0.5 / 0.707, and the corner is at 1.
    let pic = draw(&sheet(vec![gradient(square(), 3, "0")]));
    let side = rule(3, SQUARE, 5.005, 4.005);
    assert!(pic.is(5.005, 4.005, side, 6), "the middle of a side: {:?}, not {side:?}", pic.at(5.005, 4.005));
    assert!(pic.is(4.005, 4.005, (1, 0, 254), 8), "a corner: {:?}", pic.at(4.005, 4.005));
}

#[test]
fn every_radial_and_rectangular_layout_lays_its_colours_over_the_box() {
    let probes = [(4.605, 4.005), (5.395, 5.995), (4.005, 4.605), (5.995, 5.395), (5.605, 4.005), (4.395, 5.995)];
    for dir in RADIAL.into_iter().chain(STEPPED) {
        let pic = draw(&sheet(vec![gradient(square(), dir, "0")]));
        for (x, y) in probes {
            let want = rule(dir, SQUARE, x, y);
            assert!(pic.is(x, y, want, 8), "layout {dir} at ({x}, {y}): {:?}, not {want:?}", pic.at(x, y));
        }
        assert_eq!(pic.r.count(SkipKind::GradientApproximate), usize::from(dir >= 8), "layout {dir}: {:?}", pic.r.skipped);
    }
}

#[test]
fn a_dashed_line_keeps_the_rules_colours_in_its_dashes_and_nothing_in_its_gaps() {
    for dir in [2, 9] {
        let pic = draw(&sheet(vec![gradient(square().cell("LinePattern", "2").cell("LineCap", "1"), dir, "0")]));
        let checked = follows(&pic, dir, SQUARE, (4.0, 3.95, 6.0, 4.05), |_, _| true);
        assert!(checked > 100, "layout {dir}: {checked} pixels of dashes");
        let mut x = 4.005;
        let mut gaps = 0;
        while x < 6.0 {
            gaps += usize::from(pic.is_white(x, 4.005));
            x += 0.01;
        }
        assert!(gaps > 10, "layout {dir}: {gaps} pixels of gaps along the bottom side");
    }
}

#[test]
fn a_compound_line_keeps_the_rules_colours_in_every_band() {
    for dir in [3, 10] {
        let pic = draw(&sheet(vec![gradient(square().cell("CompoundType", "1"), dir, "0")]));
        let checked = follows(&pic, dir, SQUARE, (4.3, 3.9, 5.7, 4.1), |_, _| true);
        assert!(checked > 200, "layout {dir}: {checked} pixels of bands");
        let mut runs = 0;
        let (mut y, mut inked) = (3.855, false);
        while y < 4.145 {
            let ink = pic.at(5.005, y)[1] < 8;
            runs += usize::from(ink && !inked);
            inked = ink;
            y += 0.01;
        }
        assert_eq!(runs, 2, "layout {dir}: two bands across the bottom side");
    }
}

#[test]
fn the_marks_at_both_ends_take_the_lines_gradient() {
    // A solid mark (13) at each end of a diagonal: off the shaft's own width, what is inked is a mark.
    let line = diagonal().cell("BeginArrow", "13").cell("EndArrow", "13");
    for dir in [2, 9] {
        let pic = draw(&sheet(vec![gradient(line.clone(), dir, "0")]));
        let beside = |x: f64, y: f64| ((y - 4.0) - (x - 4.0)).abs() / 2.0_f64.sqrt() > 0.115;
        let near_begin = follows(&pic, dir, SQUARE, (3.6, 3.6, 4.8, 4.8), beside);
        let near_end = follows(&pic, dir, SQUARE, (5.2, 5.2, 6.4, 6.4), beside);
        assert!(near_begin > 20 && near_end > 20, "layout {dir}: {near_begin} and {near_end} pixels of marks");
    }
}

#[test]
fn a_curved_connector_runs_through_the_colours_from_its_begin_to_its_end() {
    let line = open(vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)]), ("ArcTo", vec![("X", 2.0), ("Y", 2.0), ("A", 0.4)])]);
    for dir in [2, 9] {
        let pic = draw(&sheet(vec![gradient(line.clone(), dir, "0")]));
        let (begin, end) = (pic.at(4.005, 4.005), pic.at(5.995, 5.995));
        assert!(begin[0] > 195 && begin[2] < 60, "layout {dir}: the begin is near red: {begin:?}");
        assert!(end[2] > 195 && end[0] < 60, "layout {dir}: the end is near blue: {end:?}");
    }
}

#[test]
fn a_line_in_a_turned_group_lays_the_gradient_over_its_box_on_the_page() {
    let group = |dir| {
        shape_at(10, 5.0, 5.0, 2.0, 2.0).group().cell("LocPinX", "1").cell("LocPinY", "1").cell("Angle", &(PI / 2.0).to_string()).child(gradient(
            rect(11, 0.0, 0.0, 2.0, 2.0).cell("FillPattern", "0").cell("LineWeight", "0.2"),
            dir,
            "0",
        ))
    };
    for dir in [2, 9] {
        let pic = draw(&sheet(vec![group(dir)]));
        for (x, y) in [(4.005, 4.605), (4.605, 4.005), (5.995, 5.395), (5.395, 5.995)] {
            let want = rule(dir, SQUARE, x, y);
            assert!(pic.is(x, y, want, 14), "layout {dir} at ({x}, {y}): {:?}, not {want:?}", pic.at(x, y));
        }
    }
}

#[test]
fn a_sketched_line_keeps_the_rules_colours() {
    let sketched = square()
        .cell("SketchEnabled", "1")
        .cell("SketchAmount", "4")
        .cell("SketchLineChange", "0.1")
        .cell("SketchFillChange", "0.1")
        .cell("SketchLineWeight", "0");
    for dir in [3, 10] {
        let pic = draw(&sheet(vec![gradient(sketched.clone(), dir, "0")]));
        // The box is that of the wobbled path, a little away from the true one: the middles of the sides hold the colours of its rule.
        for (x, y) in [(4.605, 4.005), (5.395, 5.995), (4.005, 4.605)] {
            let want = rule(dir, SQUARE, x, y);
            assert!(pic.is(x, y, want, 30), "layout {dir} at ({x}, {y}): {:?}, not {want:?}", pic.at(x, y));
        }
    }
}

#[test]
fn a_half_see_through_line_is_laid_once_at_every_point() {
    let over_white = |c: (u8, u8, u8)| {
        let half = |v: u8| channel(0.5 * f64::from(v) + 127.5);
        (half(c.0), half(c.1), half(c.2))
    };
    for dir in [3, 10] {
        let pic = draw(&sheet(vec![gradient(square(), dir, "0.5")]));
        // The outer and the inner half of the bottom side.
        for (x, y) in [(5.005, 3.945), (5.005, 4.055), (4.605, 3.945), (4.605, 4.055)] {
            let want = over_white(rule(dir, SQUARE, x, y));
            assert!(pic.is(x, y, want, 10), "layout {dir} at ({x}, {y}): {:?}, not {want:?}", pic.at(x, y));
        }
    }
}

#[test]
fn a_level_line_keeps_the_first_colour_and_a_turned_one_too() {
    let line = |id, x: f64, y: f64| {
        let path =
            geometry_of(shape_at(id, x, y, 2.0, 0.0), vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)]), ("LineTo", vec![("X", 2.0), ("Y", 0.0)])]);
        geom_flag(path, "NoFill", "1").cell("FillPattern", "0").cell("LineWeight", "0.2")
    };
    // Turned half a turn about its pin, a line's box has a height of rounding noise and no more. So near the foot of the page the sum of the
    // pin and that noise is not the pin again.
    let turned = line(2, 9.0, 0.5).cell("Angle", &PI.to_string());
    for dir in [2, 3, 9, 10] {
        let pic = draw(&sheet(vec![gradient(line(1, 3.0, 5.0), dir, "0"), gradient(turned.clone(), dir, "0")]));
        for (x, y) in [(3.105, 5.005), (4.005, 5.005), (4.895, 5.005), (7.105, 0.505), (8.005, 0.505), (8.895, 0.505)] {
            assert!(pic.is_red(x, y), "layout {dir} at ({x}, {y}): {:?}", pic.at(x, y));
        }
    }
}

#[test]
fn a_custom_line_pattern_takes_the_lines_gradient() {
    let line = patterned_line("Zigzag", (1.5, 1.5), (3.5, 3.5)).cell("LineWeight", "0.08");
    let of = (1.5, 1.5, 2.0);
    for dir in [2, 9] {
        let pic = draw(&with_masters(page(4.0, 4.0).shape(gradient(line.clone(), dir, "0")), vec![(zigzag_of(0.5, "0.08"), 81)]));
        assert_eq!(pic.r.count(SkipKind::CustomPattern), 0, "{:?}", pic.r.skipped);
        let near_begin = follows(&pic, dir, of, (1.4, 1.4, 2.2, 2.2), |_, _| true);
        let near_end = follows(&pic, dir, of, (2.8, 2.8, 3.6, 3.6), |_, _| true);
        assert!(near_begin > 20 && near_end > 20, "layout {dir}: {near_begin} and {near_end} pixels of copies");
    }
}

#[test]
fn one_thread_and_eight_draw_the_same_line_gradients() {
    let doc = sheet(vec![
        gradient(square(), 3, "0"),
        gradient(rect(2, 1.0, 1.0, 2.0, 2.0).cell("FillPattern", "0").cell("LineWeight", "0.2").cell("LinePattern", "2"), 10, "0.5"),
        gradient(rect(3, 7.0, 1.0, 2.0, 2.0).cell("FillPattern", "0").cell("LineWeight", "0.2"), 9, "0"),
        gradient(diagonal().cell("BeginArrow", "13").cell("EndArrow", "13"), 12, "0"),
    ]);
    let drawn = |threads| {
        let mut renderer = untimed();
        renderer.set_parallel(Parallel::eager(threads));
        draw_with(&mut renderer, &doc).r.rgba_premul
    };
    assert_eq!(drawn(1), drawn(8));
}
