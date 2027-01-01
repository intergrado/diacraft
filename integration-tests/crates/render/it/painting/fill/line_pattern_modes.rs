//! The modes of a line pattern master on straight lines, at corners and on curves.
//! `PatternFlags` 1 is a line pattern: with 0 its copies are bent to the line, with 16 placed and turned, with 32 one is stretched over the line, and with 48 copies are placed on top of the line.
//! A line takes the whole count of copies nearest to its length, spread evenly over all of it, corners and all. 64 keeps the pattern's own size under the page's
//! scale; without it the pattern is as high as the line is thick. The pages are 4 by 4 inches, positions in paper inches.

use diacraft_doc::Document;
use diacraft_render::SkipKind;
use diacraft_testkit::build::{MasterBuilder, PageBuilder, ShapeBuilder};

use super::custom_patterns::{patterned_line, with_masters, with_shadow};
use crate::support::*;

const RED: (u8, u8, u8) = (255, 0, 0);
const BLUE: (u8, u8, u8) = (0, 0, 255);
const WHITE: (u8, u8, u8) = (255, 255, 255);

/// A master `name` whose page and shape are `len` by 0.2 drawing units, holding the shapes `shapes`.
fn master(name: &str, len: f64, shapes: Vec<ShapeBuilder>) -> MasterBuilder {
    let page = MasterBuilder::new()
        .name(name)
        .cell("PageWidth", &len.to_string())
        .cell("PageHeight", "0.2")
        .cell("PageScale", "1")
        .cell("DrawingScale", "1");
    shapes.into_iter().fold(page, MasterBuilder::shape)
}

/// A black stroke from `a` to `b` in a shape `id` whose box is `len` by 0.2.
fn stroke(id: u32, len: f64, a: (f64, f64), b: (f64, f64)) -> ShapeBuilder {
    let rows = vec![("MoveTo", vec![("X", a.0), ("Y", a.1)]), ("LineTo", vec![("X", b.0), ("Y", b.1)])];
    let shape = geometry_of(shape_at(id, 0.0, 0.0, len, 0.2), rows).cell("FillPattern", "0").cell("LinePattern", "1").cell("LineWeight", "0.02");
    geom_flag(shape, "NoFill", "1").cell("LineColor", "#000000").cell("LineCap", "1")
}

/// The pattern `Tick`: a tick across the middle of a piece of 0.4 by 0.2.
fn tick() -> MasterBuilder {
    master("Tick", 0.4, vec![stroke(5, 0.4, (0.2, 0.0), (0.2, 0.2))])
}

/// The pattern `Dash`: a level dash from 0.1 to 0.4 of a piece of 0.5 by 0.2, along its middle.
fn dash() -> MasterBuilder {
    master("Dash", 0.5, vec![stroke(5, 0.5, (0.1, 0.1), (0.4, 0.1))])
}

/// A square of the colour `fill`, 0.2 wide, from `x` of a piece 0.2 high, with no outline.
fn square(id: u32, x: f64, fill: &str) -> ShapeBuilder {
    rect(id, x, 0.0, 0.2, 0.2).cell("FillPattern", "1").cell("FillForegnd", fill).cell("LinePattern", "0")
}

/// The pattern `Hole`: a white square at the middle of a piece of 0.4 by 0.2, whose box a shape with nothing to draw gives.
fn hole() -> MasterBuilder {
    let piece = rect(4, 0.0, 0.0, 0.4, 0.2).cell("FillPattern", "0").cell("LinePattern", "0");
    master("Hole", 0.4, vec![piece, square(5, 0.1, "#FFFFFF")])
}

/// An open black line of 0.02 inch through `points`, drawn with the pattern `name`.
fn through(name: &str, points: &[(f64, f64)]) -> ShapeBuilder {
    let rows = points.iter().enumerate().map(|(i, (x, y))| (if i == 0 { "MoveTo" } else { "LineTo" }, vec![("X", *x), ("Y", *y)])).collect();
    with_pattern(geometry_of(shape_at(1, 0.0, 0.0, 4.0, 4.0), rows), name)
}

fn with_pattern(shape: ShapeBuilder, name: &str) -> ShapeBuilder {
    shape
        .cell("FillPattern", "0")
        .formula("LinePattern", &format!("USE(\"{name}\")"), "254")
        .cell("LineWeight", "0.02")
        .cell("LineColor", "#000000")
        .cell("LineCap", "1")
}

fn doc_of(line: ShapeBuilder, pattern: MasterBuilder, flags: u32) -> Document {
    with_masters(page(4.0, 4.0).shape(line), vec![(pattern, flags)])
}

/// The picture of `line` drawn with `pattern`, which is drawn and not left out.
#[track_caller]
fn drawn(line: ShapeBuilder, pattern: MasterBuilder, flags: u32) -> Pic {
    let pic = draw(&doc_of(line, pattern, flags));
    assert_eq!(pic.r.count(SkipKind::CustomPattern), 0, "{:?}", pic.r.skipped);
    pic
}

#[track_caller]
fn dark(pic: &Pic, places: &[(f64, f64)]) {
    for (x, y) in places {
        assert!(pic.is_dark(*x, *y), "ink at ({x}, {y}): {:?}", pic.at(*x, *y));
    }
}

#[track_caller]
fn clear(pic: &Pic, places: &[(f64, f64)]) {
    for (x, y) in places {
        assert!(pic.is_white(*x, *y), "no ink at ({x}, {y}): {:?}", pic.at(*x, *y));
    }
}

#[test]
fn a_pattern_on_top_of_the_line_leaves_it_solid_and_spreads_its_copies_over_it() {
    // 2.9 inches over 0.4 is 7.25: seven copies, one every 0.4143, each in the middle of its share.
    let pic = drawn(through("Tick", &[(0.5, 2.0), (3.4, 2.0)]), tick(), 113);
    let share = 2.9 / 7.0;
    for i in 0..7 {
        let x = 0.5 + share * (f64::from(i) + 0.5);
        dark(&pic, &[(x, 2.08), (x, 1.92), (x + share / 2.0 - 0.02, 2.0)]);
        clear(&pic, &[(x + share / 2.0, 2.08), (x - share / 2.0, 1.92)]);
    }
    dark(&pic, &[(0.52, 2.0), (3.38, 2.0)]);
}

#[test]
fn the_copies_do_not_begin_again_at_a_corner_and_the_line_on_top_of_which_they_lie_runs_through_it() {
    // Legs of 1.7 and 1.1 inches take seven copies of 0.4 between them: the fifth has its middle 0.1 into the second leg.
    let pic = drawn(through("Tick", &[(0.5, 3.0), (2.2, 3.0), (2.2, 1.9)]), tick(), 113);
    for along in [0.2, 0.6, 1.0, 1.4] {
        dark(&pic, &[(0.5 + along, 3.08), (0.5 + along, 2.92)]);
    }
    for along in [0.1, 0.5, 0.9] {
        dark(&pic, &[(2.28, 3.0 - along), (2.12, 3.0 - along)]);
    }
    dark(&pic, &[(2.2, 3.0), (2.1, 3.0), (2.2, 2.8)]);
    clear(&pic, &[(2.1, 3.08), (2.28, 3.05), (2.28, 2.7)]);
}

#[test]
fn a_leg_shorter_than_a_copy_has_the_one_whose_middle_is_on_it() {
    // Legs of 0.9, 0.3 and 1.2 inches: the third of six copies has its middle 0.1 into the short leg.
    let pic = drawn(through("Tick", &[(0.5, 3.0), (1.4, 3.0), (1.4, 2.7), (2.6, 2.7)]), tick(), 113);
    dark(&pic, &[(0.7, 3.08), (1.1, 3.08), (1.32, 2.9), (1.48, 2.9), (1.6, 2.78), (2.0, 2.78), (2.4, 2.78), (1.4, 2.8)]);
    clear(&pic, &[(1.32, 2.8), (1.48, 2.82)]);
}

#[test]
fn a_line_of_less_than_half_a_copy_has_its_own_look_alone() {
    let pic = drawn(through("Tick", &[(1.0, 2.0), (1.18, 2.0)]), tick(), 113);
    dark(&pic, &[(1.02, 2.0), (1.09, 2.0), (1.16, 2.0)]);
    clear(&pic, &[(1.09, 2.08), (1.09, 1.92)]);
}

#[test]
fn a_copy_that_is_not_bent_lies_on_the_leg_its_middle_is_on_and_may_stand_out_past_the_corner() {
    // Legs of 1.2 and 1.3 inches: the third of five copies has its middle 0.05 into the second leg, and its dash of 0.3 runs from 0.1 before the corner to 0.2 after it.
    for (flags, weight, pattern) in [(81, 0.02, dash()), (17, 0.02, dash_of(0.02)), (17, 0.06, dash_of(0.06))] {
        let line = through("Dash", &[(0.5, 3.0), (1.7, 3.0), (1.7, 1.7)]).cell("LineWeight", &weight.to_string());
        let pic = drawn(line, pattern, flags);
        dark(&pic, &[(1.2, 3.0), (1.7, 3.08), (1.7, 3.0), (1.7, 2.82), (1.7, 2.5)]);
        clear(&pic, &[(1.5, 3.0), (1.6, 3.0), (1.6, 2.9), (1.7, 2.75)]);
    }
}

#[test]
fn a_slanted_bend_is_a_corner_and_the_copies_after_it_are_turned_with_their_leg() {
    // A leg of 0.8 inch level, then one of 0.8 inch up at 45 degrees: two whole pieces each.
    let leg = 0.8 * std::f64::consts::FRAC_1_SQRT_2;
    let pic = drawn(through("Tick", &[(0.5, 1.0), (1.3, 1.0), (1.3 + leg, 1.0 + leg)]), tick(), 113);
    dark(&pic, &[(0.7, 1.08), (1.1, 1.08)]);
    for along in [0.2, 0.6] {
        let (x, y, off) = (along * std::f64::consts::FRAC_1_SQRT_2, along * std::f64::consts::FRAC_1_SQRT_2, 0.08 * std::f64::consts::FRAC_1_SQRT_2);
        dark(&pic, &[(1.3 + x - off, 1.0 + y + off), (1.3 + x + off, 1.0 + y - off)]);
    }
}

/// A half circle of radius 1 about (2, 1), from (1, 1) over the top to (3, 1).
fn half_circle(name: &str) -> ShapeBuilder {
    let rows = vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)]), ("ArcTo", vec![("X", 2.0), ("Y", 0.0), ("A", -1.0)])];
    with_pattern(geometry_of(shape_at(1, 1.0, 1.0, 2.0, 1.0), rows), name)
}

/// The place `r` from (2, 1), `along` inches along the half circle.
fn on_half_circle(along: f64, r: f64) -> (f64, f64) {
    (2.0 - r * along.cos(), 1.0 + r * along.sin())
}

#[test]
fn copies_on_top_of_a_curve_are_turned_to_it() {
    // Half a circle of radius 1 is 3.1416 inches, 7.85 pieces of 0.4: eight copies.
    let pic = drawn(half_circle("Tick"), tick(), 113);
    let share = std::f64::consts::PI / 8.0;
    for i in 0..8 {
        let along = share * (f64::from(i) + 0.5);
        dark(&pic, &[on_half_circle(along, 1.07), on_half_circle(along, 0.93), on_half_circle(along + 0.15, 1.0)]);
        clear(&pic, &[on_half_circle(along + 0.17, 1.07), on_half_circle(along + 0.17, 0.93)]);
    }
}

#[test]
fn a_closed_line_has_the_copies_of_a_pattern_on_top_of_it_on_each_of_its_sides() {
    let pic = drawn(with_pattern(rect(1, 1.0, 1.0, 1.2, 1.2), "Tick"), tick(), 113);
    for along in [1.2, 1.6, 2.0] {
        dark(&pic, &[(along, 1.08), (along, 0.92), (along, 2.12), (along, 2.28), (0.92, along), (1.08, along), (2.12, along), (2.28, along)]);
    }
    dark(&pic, &[(1.0, 1.0), (2.2, 2.2), (1.4, 1.0)]);
    clear(&pic, &[(1.4, 1.08), (1.4, 0.92)]);
}

#[test]
fn the_copies_begin_again_after_a_gap_in_the_line() {
    // Two pieces of line of 1.2 inches with a gap of 0.2 between them, as a jump over another line leaves.
    let rows = vec![
        ("MoveTo", vec![("X", 0.5), ("Y", 2.0)]),
        ("LineTo", vec![("X", 1.7), ("Y", 2.0)]),
        ("MoveTo", vec![("X", 1.9), ("Y", 2.0)]),
        ("LineTo", vec![("X", 3.1), ("Y", 2.0)]),
    ];
    let pic = drawn(with_pattern(geometry_of(shape_at(1, 0.0, 0.0, 4.0, 4.0), rows), "Tick"), tick(), 113);
    for x in [0.7, 1.1, 1.5, 2.1, 2.5, 2.9] {
        dark(&pic, &[(x, 2.08), (x, 1.92)]);
    }
    clear(&pic, &[(1.8, 2.0), (1.8, 2.08)]);
}

#[test]
fn a_bent_copy_is_cut_at_a_square_corner_and_each_leg_keeps_half_the_pieces_height_from_it() {
    // The third piece runs from 1.0 to 1.5 along, its dash from 1.1 to 1.4, and the corner is at 1.25.
    for flags in [65, 1] {
        for weight in [0.02, 0.06] {
            // An unscaled pattern is brought to the same length by a piece as high as the line is thick.
            let line = through("Dash", &[(0.5, 3.0), (1.75, 3.0), (1.75, 1.75)]).cell("LineWeight", &weight.to_string());
            let pattern = if flags == 65 { dash() } else { dash_of(weight) };
            let gap = if flags == 65 { 0.1 } else { weight / 2.0 };
            let pic = drawn(line, pattern, flags);
            dark(&pic, &[(1.62, 3.0), (1.73 - gap, 3.0), (1.75, 2.98 - gap), (1.75, 2.87), (1.35, 3.0), (1.75, 2.5)]);
            clear(&pic, &[(1.55, 3.0), (1.75, 2.8), (1.65, 2.9)]);
            if flags == 65 {
                clear(&pic, &[(1.67, 3.0), (1.75, 3.0), (1.75, 2.92)]);
            }
        }
    }
}

/// The pattern `Dash` in a piece of its own length whose box is `high`.
fn dash_of(high: f64) -> MasterBuilder {
    let rows = vec![("MoveTo", vec![("X", 0.1), ("Y", high / 2.0)]), ("LineTo", vec![("X", 0.4), ("Y", high / 2.0)])];
    let shape = geometry_of(shape_at(5, 0.0, 0.0, 0.5, high), rows).cell("FillPattern", "0").cell("LinePattern", "1").cell("LineWeight", "0");
    master("Dash", 0.5, vec![geom_flag(shape, "NoFill", "1").cell("LineColor", "#000000").cell("LineCap", "1")])
}

#[test]
fn what_lies_beside_a_bent_copy_ends_square_at_a_corner_and_goes_on_beside_the_next_leg() {
    // A companion line 0.08 below the line, in a piece 0.2 high: it ends 0.1 before the corner and begins 0.1 after it, on the inside of the turn as on the outside.
    let beside = || master("Beside", 0.5, vec![stroke(5, 0.5, (0.0, 0.02), (0.5, 0.02))]);
    let pic = drawn(through("Beside", &[(0.5, 3.0), (1.75, 3.0), (1.75, 1.75)]), beside(), 65);
    dark(&pic, &[(1.0, 2.92), (1.62, 2.92), (1.67, 2.87), (1.67, 2.0)]);
    clear(&pic, &[(1.7, 2.92), (1.75, 2.92), (1.67, 2.96)]);
    let pic = drawn(through("Beside", &[(0.5, 1.0), (1.75, 1.0), (1.75, 2.25)]), beside(), 65);
    dark(&pic, &[(1.0, 0.92), (1.62, 0.92), (1.83, 1.13), (1.83, 2.0)]);
    clear(&pic, &[(1.7, 0.92), (1.83, 0.92), (1.83, 1.05), (1.75, 1.0)]);
}

#[test]
fn a_bent_copy_follows_a_curve() {
    let pic = drawn(half_circle("Dash"), dash(), 65);
    // Six copies, each a sixth of the line: every dash lies on the circle from its first end, a fifth of the copy along, to its last.
    let share = std::f64::consts::PI / 6.0;
    for piece in 0..6 {
        for part in [0.25, 0.4, 0.6, 0.75] {
            dark(&pic, &[on_half_circle((f64::from(piece) + part) * share, 1.0)]);
        }
        clear(&pic, &[on_half_circle((f64::from(piece) + 0.08) * share, 1.0)]);
    }
}

#[test]
fn an_unscaled_pattern_is_as_high_as_the_line_is_thick() {
    // The dash's piece is 0.5 by 0.2: a repeat is 2.5 times the line's thickness, 0.1 and 0.2 inch here, and 3 inches hold 30 and 15. The dash has
    // no weight, so that in a pattern that is not scaled it is as thick as the line.
    for flags in [1, 17] {
        for (weight, dashes) in [(0.04, 30), (0.08, 15)] {
            let pic = drawn(through("Dash", &[(0.5, 2.0), (3.5, 2.0)]).cell("LineWeight", &weight.to_string()), dash_of(0.2), flags);
            assert_eq!(pic.dark_runs_along_x(2.0, 0.4, 3.6).len(), dashes, "flags {flags}, {weight} inch");
        }
    }
    // One stretched copy is as long as the line and as high as it is thick: a dash from 0.6 to 2.4 of its 3 inches.
    for weight in [0.04, 0.08] {
        let pic = drawn(through("Dash", &[(0.5, 2.0), (3.5, 2.0)]).cell("LineWeight", &weight.to_string()), dash_of(0.2), 33);
        dark(&pic, &[(1.15, 2.0), (2.85, 2.0)]);
        clear(&pic, &[(1.05, 2.0), (2.95, 2.0)]);
        let (_, y0, _, y1) = pic.ink_box().unwrap();
        assert!((y1 - y0 - weight).abs() < 0.021, "{weight} inch: {y0} to {y1}");
    }
    // On top of the line: a white square as high as the line, twice its thickness apart: 37 of 0.08 in 2.95 inches, and 18 of 0.16.
    for (weight, holes) in [(0.04, 37), (0.08, 18)] {
        let pic = drawn(through("Hole", &[(0.5, 2.0), (3.45, 2.0)]).cell("LineWeight", &weight.to_string()), hole(), 49);
        assert_eq!(pic.dark_runs_along_x(2.0, 0.4, 3.6).len(), holes + 1, "{weight} inch");
    }
}

#[test]
fn a_scaled_pattern_keeps_its_size_on_a_thin_line_and_a_thick_one() {
    for (flags, dashes) in [(65, 6), (81, 6), (97, 1)] {
        for weight in [0.02, 0.08] {
            let pic = drawn(through("Dash", &[(0.5, 2.0), (3.5, 2.0)]).cell("LineWeight", &weight.to_string()), dash(), flags);
            assert_eq!(pic.dark_runs_along_x(2.0, 0.4, 3.6).len(), dashes, "flags {flags}, {weight} inch");
        }
    }
    for weight in [0.02, 0.08] {
        let pic = drawn(through("Hole", &[(0.5, 2.0), (3.45, 2.0)]).cell("LineWeight", &weight.to_string()), hole(), 113);
        assert_eq!(pic.dark_runs_along_x(2.0, 0.4, 3.6).len(), 8, "seven holes, {weight} inch");
    }
}

#[test]
fn the_piece_is_the_box_of_the_masters_shapes_whatever_the_size_of_its_page() {
    // The dash's piece of 0.5 by 0.2 stands at (4, 5) on a letter page, as masters of other programs do.
    let at = |flags: u32| {
        let rows = vec![("MoveTo", vec![("X", 0.1), ("Y", 0.1)]), ("LineTo", vec![("X", 0.4), ("Y", 0.1)])];
        let shape = geometry_of(shape_at(5, 4.0, 5.0, 0.5, 0.2), rows).cell("FillPattern", "0").cell("LinePattern", "1").cell("LineWeight", "0.04");
        let shape = geom_flag(shape, "NoFill", "1").cell("LineColor", "#000000").cell("LineCap", "1");
        let paper =
            MasterBuilder::new().name("Dash").cell("PageWidth", "8.5").cell("PageHeight", "11").cell("PageScale", "1").cell("DrawingScale", "1");
        drawn(through("Dash", &[(0.5, 2.0), (3.5, 2.0)]).cell("LineWeight", "0.04"), paper.shape(shape), flags)
    };
    assert_eq!(at(17).dark_runs_along_x(2.0, 0.4, 3.6).len(), 30);
    assert_eq!(at(81).dark_runs_along_x(2.0, 0.4, 3.6).len(), 6);
    let stretched = at(33);
    dark(&stretched, &[(1.15, 2.0), (2.85, 2.0)]);
    clear(&stretched, &[(1.05, 2.0), (2.95, 2.0)]);
}

#[test]
fn black_takes_the_lines_colour_and_every_other_colour_stays() {
    // A piece of 1 by 0.2 with a black, a white and a blue square, on a red line.
    let coloured = || master("Colours", 1.0, vec![square(5, 0.0, "#000000"), square(6, 0.4, "#FFFFFF"), square(7, 0.8, "#0000FF")]);
    let line = through("Colours", &[(0.5, 2.0), (2.5, 2.0)]).cell("LineColor", "#FF0000");
    let pic = drawn(line.clone(), coloured(), 113);
    for (x, colour) in [(0.6, RED), (1.0, WHITE), (1.4, BLUE), (1.6, RED), (2.0, WHITE), (2.4, BLUE)] {
        assert!(pic.is(x, 2.08, colour, 12) && pic.is(x, 2.0, colour, 12), "at {x}: {:?} and {:?}", pic.at(x, 2.08), pic.at(x, 2.0));
    }
    assert!(pic.is(0.8, 2.0, RED, 12), "the line between them: {:?}", pic.at(0.8, 2.0));
    // The line's transparency is laid over them all.
    let pic = drawn(line.cell("LineColorTrans", "0.5"), coloured(), 65);
    for (x, colour) in [(0.6, (255, 127, 127)), (1.4, (127, 127, 255))] {
        assert!(pic.is(x, 2.08, colour, 14), "at {x}: {:?}", pic.at(x, 2.08));
    }
}

#[test]
fn a_turned_line_and_a_scaled_page_take_the_copies_with_them() {
    // A line of 2.8 inches turned upright about its beginning, (2, 0.6): the ticks lie across it.
    let level = patterned_line("Tick", (2.0, 0.6), (4.8, 0.6));
    let pic = drawn(level.cell("Angle", "1.5707963267948966"), tick(), 113);
    for i in 0..7 {
        dark(&pic, &[(2.08, 0.8 + 0.4 * f64::from(i)), (1.92, 0.8 + 0.4 * f64::from(i))]);
    }
    // At 1:2 the line of 5.6 units takes 14 copies of 0.4, which are 0.2 inch on paper: the first tick is 0.1 along, and reaches 0.05 to each side.
    let paper = PageBuilder::new().cell("PageWidth", "8").cell("PageHeight", "8").cell("PageScale", "1").cell("DrawingScale", "2");
    let halved = draw(&with_masters(paper.shape(patterned_line("Tick", (1.2, 4.0), (6.8, 4.0))), vec![(tick(), 113)]));
    assert_eq!(halved.r.count(SkipKind::CustomPattern), 0, "{:?}", halved.r.skipped);
    for i in 0..14 {
        dark(&halved, &[(0.7 + 0.2 * f64::from(i), 2.035)]);
        clear(&halved, &[(0.7 + 0.2 * f64::from(i), 2.08), (0.8 + 0.2 * f64::from(i), 2.035)]);
    }
}

#[test]
fn the_shadow_of_a_line_under_its_pattern_is_the_line_and_its_copies() {
    for (name, pattern, flags) in [("Tick", tick(), 113), ("Dash", dash(), 65)] {
        let line = with_shadow(through(name, &[(0.5, 3.0), (1.75, 3.0), (1.75, 2.4)]), "0");
        let pic = drawn(line, pattern, flags);
        assert_eq!(pic.r.count(SkipKind::ShadowApproximate), 0, "{:?}", pic.r.skipped);
        // The shadow lies 0.8 below the line, clear of it.
        for (px, py) in (40..190u32).flat_map(|px| (230..315u32).map(move |py| (px, py))) {
            let (x, y) = ((f64::from(px) + 0.5) / PPI, (f64::from(py) + 0.5) / PPI);
            let (line, shadow) = (pic.at(x, y)[0], pic.at(x, y - 0.8)[0]);
            assert!(line.abs_diff(shadow) <= 24, "{name} at ({x}, {y}): the line is {line} and its shadow {shadow}");
        }
    }
}

#[test]
fn a_piece_that_the_line_makes_larger_than_any_page_is_not_laid_and_the_line_is_solid() {
    // A box a millionth of an inch high in a pattern that is not scaled: a line of 0.02 inch would make its curve twenty thousand times as large, and more than that in the second.
    for high in [1.0e-6, 1.0e-12] {
        let rows = vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)]), ("ArcTo", vec![("X", 0.5), ("Y", 0.0), ("A", 1.0e3)])];
        let shape = geometry_of(shape_at(5, 0.0, 0.0, 0.5, high), rows).cell("FillPattern", "0").cell("LinePattern", "1").cell("LineWeight", "0");
        let pattern = || master("Huge", 0.5, vec![geom_flag(shape.clone(), "NoFill", "1").cell("LineColor", "#000000")]);
        for flags in [1, 17, 33] {
            let pic = draw(&doc_of(through("Huge", &[(0.5, 2.0), (3.5, 2.0)]), pattern(), flags));
            assert_eq!(pic.r.count(SkipKind::CustomPattern), 1, "{high}, {flags}: {:?}", pic.r.skipped);
            dark(&pic, &[(1.0, 2.0), (2.0, 2.0), (3.0, 2.0)]);
        }
    }
}
