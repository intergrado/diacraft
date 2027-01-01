//! A stroke inside a line pattern or a line end keeps its own weight on paper, whatever the line's weight and the size of the piece; a stroke of 0 takes the line's
//! weight.

use diacraft_doc::Document;
use diacraft_render::{SkipKind, View};
use diacraft_testkit::build::{MasterBuilder, ShapeBuilder};

use crate::painting::fill::custom_patterns::{with_masters, with_shadow};
use crate::support::*;

/// 3 pt, 0.25 pt, 18 pt and 6 pt in inches.
const THICK: &str = "0.0416666666666667";
const THIN: &str = "0.00347222222222222";
const WIDE_LINE: &str = "0.25";
const NARROW_LINE: &str = "0.0833333333333333";

const PPI_FINE: f64 = 600.0;

/// A circle of diameter `d` centred at `(cx, cy)` of the master's page, with no fill and an outline `weight` thick.
fn ring(id: u32, cx: f64, cy: f64, d: f64, weight: &str) -> ShapeBuilder {
    let half = d / 2.0;
    let rows = vec![("Ellipse", vec![("X", half), ("Y", half), ("A", d), ("B", half), ("C", half), ("D", d)])];
    geometry_of(shape_at(id, cx - half, cy - half, d, d), rows)
        .cell("FillPattern", "0")
        .cell("LinePattern", "1")
        .cell("LineColor", "#000000")
        .cell("LineWeight", weight)
}

/// A master `Rings` of two loose circles on a page of 0.5 by 0.25 inch: one of 0.2 inch at the left with the outline `first`, one of 0.1 inch at the right with `second`.
fn rings(first: &str, second: &str) -> MasterBuilder {
    MasterBuilder::new()
        .name("Rings")
        .cell("PageWidth", "0.5")
        .cell("PageHeight", "0.25")
        .cell("PageScale", "1")
        .cell("DrawingScale", "1")
        .shape(ring(5, 0.125, 0.125, 0.2, first))
        .shape(ring(6, 0.375, 0.125, 0.1, second))
}

/// A level line of 6 inches from (1, 1), `weight` thick with flat ends.
fn level_line(weight: &str) -> ShapeBuilder {
    geometry_of(shape_at(1, 1.0, 1.0, 6.0, 0.0), vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)]), ("LineTo", vec![("X", 6.0), ("Y", 0.0)])])
        .cell("FillPattern", "0")
        .cell("LineWeight", weight)
        .cell("LineColor", "#000000")
        .cell("LineCap", "1")
}

/// The page with the line that wears `Rings` as its line pattern, by the `PatternFlags` `flags`.
fn patterned(weight: &str, flags: u32, master: MasterBuilder) -> Document {
    let line = level_line(weight).formula("LinePattern", "USE(\"Rings\")", "254");
    with_masters(page(8.0, 2.0).shape(line), vec![(master, flags)])
}

/// The page with the line that ends in `Rings`.
fn ended(weight: &str, master: MasterBuilder) -> Document {
    let line = level_line(weight).cell("LinePattern", "1").formula("EndArrow", "USE(\"Rings\")", "254").cell("EndArrowSize", "2");
    with_masters(page(8.0, 2.0).shape(line), vec![(master, 2)])
}

fn fine(doc: &Document) -> Pic {
    let mut renderer = untimed();
    let view = View::fit_page(doc, 1, PPI_FINE).expect("the page has a size");
    let r = renderer.render(doc, 1, &view);
    assert_eq!(r.count(SkipKind::CustomPattern) + r.count(SkipKind::LineEndApproximate), 0, "{:?}", r.skipped);
    Pic { r, ppi: PPI_FINE, page_h: f64::from(view.height) / PPI_FINE }
}

/// A circle of radius `r` centred at `(x, y)` whose outline is dark on the circle and white inside it, a little past its stroke.
#[track_caller]
fn is_ring(pic: &Pic, (x, y): (f64, f64), r: f64, inside: f64, what: &str) {
    assert!(pic.is_dark(x + r, y), "{what}: the stroke at the right of ({x}, {y}): {:?}", pic.at(x + r, y));
    assert!(pic.is_dark(x, y + r), "{what}: the stroke at the top of ({x}, {y}): {:?}", pic.at(x, y + r));
    assert!(pic.is_white(x, y), "{what}: white in the middle of ({x}, {y}): {:?}", pic.at(x, y));
    assert!(pic.is_white(x + inside, y), "{what}: white inside at {inside} from ({x}, {y}): {:?}", pic.at(x + inside, y));
}

/// The circles of the fifth copy on a line of 18 pt: the piece is 0.5 inch long, and as large as the master draws it.
#[test]
fn a_stroke_of_a_line_pattern_keeps_its_weight_on_a_line_of_18_pt() {
    let pic = fine(&patterned(WIDE_LINE, 17, rings(THICK, THIN)));
    is_ring(&pic, (3.125, 1.0), 0.1, 0.07, "the thick circle");
    assert!(pic.is_dark(3.125 + 0.115, 1.0), "the thick circle is 3 pt wide: {:?}", pic.at(3.24, 1.0));
    assert!(pic.is_white(3.125 + 0.13, 1.0), "and no wider: {:?}", pic.at(3.255, 1.0));
    is_ring(&pic, (3.375, 1.0), 0.05, 0.04, "the thin circle");
    assert!(pic.is_white(3.375 + 0.06, 1.0), "the thin circle is 0.25 pt wide: {:?}", pic.at(3.435, 1.0));
}

/// On a line of 6 pt the piece is a third as large, and the strokes are as wide as on the line of 18 pt.
#[test]
fn a_stroke_of_a_line_pattern_keeps_its_weight_on_a_line_of_6_pt() {
    let pic = fine(&patterned(NARROW_LINE, 17, rings(THICK, THIN)));
    // The copy in the middle of the line: its middle is at 4.0833, its circles a twenty-fourth of an inch to either side.
    let (left, right) = (4.0 + 1.0 / 24.0, 4.125);
    is_ring(&pic, (left, 1.0), 1.0 / 30.0, 0.007, "the thick circle");
    assert!(pic.is_dark(left + 1.0 / 30.0 + 0.015, 1.0), "3 pt wide still: {:?}", pic.at(left + 0.048, 1.0));
    is_ring(&pic, (right, 1.0), 1.0 / 60.0, 0.008, "the thin circle");
}

/// A pattern scaled with the page (64) on a page at 1 to 1 has its own size, and the same strokes.
#[test]
fn a_scaled_pattern_keeps_the_weights_too() {
    let pic = fine(&patterned(NARROW_LINE, 17 | 64, rings(THICK, THIN)));
    is_ring(&pic, (3.125, 1.0), 0.1, 0.07, "the thick circle");
    is_ring(&pic, (3.375, 1.0), 0.05, 0.04, "the thin circle");
}

#[test]
fn a_stroke_of_no_weight_takes_the_weight_of_the_line() {
    let pic = fine(&patterned(WIDE_LINE, 17, rings("0", "0")));
    // A stroke of 18 pt reaches 0.125 inch to either side of its circle: well inside the large one, and well past the small one.
    assert!(pic.is_dark(3.125, 1.07), "0.07 from the middle of the large circle: {:?}", pic.at(3.125, 1.07));
    assert!(pic.is_dark(3.375, 1.1), "0.1 from the middle of the small one: {:?}", pic.at(3.375, 1.1));
}

/// The end of a line of 18 pt: the middle of the master's page stands at the end of the line, 7 inches, and the circles are 0.125 inch to either side.
#[test]
fn a_stroke_of_a_line_end_keeps_its_weight_on_lines_of_18_and_6_pt() {
    let pic = fine(&ended(WIDE_LINE, rings(THICK, THIN)));
    is_ring(&pic, (6.875, 1.0), 0.1, 0.07, "18 pt, the thick circle");
    is_ring(&pic, (7.125, 1.0), 0.05, 0.04, "18 pt, the thin circle");
    let pic = fine(&ended(NARROW_LINE, rings(THICK, THIN)));
    let (left, right) = (7.0 - 1.0 / 24.0, 7.0 + 1.0 / 24.0);
    is_ring(&pic, (left, 1.0), 1.0 / 30.0, 0.007, "6 pt, the thick circle");
    is_ring(&pic, (right, 1.0), 1.0 / 60.0, 0.008, "6 pt, the thin circle");
}

#[test]
fn a_stroke_of_no_weight_in_a_line_end_takes_the_weight_of_the_line() {
    let pic = fine(&ended(WIDE_LINE, rings("0", "0")));
    assert!(pic.is_dark(6.875, 1.07) && pic.is_dark(7.125, 1.1), "strokes of 18 pt: {:?} {:?}", pic.at(6.875, 1.07), pic.at(7.125, 1.1));
}

/// The shadow is cast by the strokes as they are drawn: a shadow 0.8 inch down is rings again.
#[test]
fn the_shadow_of_a_pattern_has_the_strokes_own_weights() {
    let line = level_line(WIDE_LINE).formula("LinePattern", "USE(\"Rings\")", "254");
    let doc = with_masters(page(8.0, 2.0).shape(with_shadow(line, "0")), vec![(rings(THICK, THIN), 17)]);
    let pic = fine(&doc);
    is_ring(&pic, (3.125, 0.2), 0.1, 0.07, "the shadow of the thick circle");
}

/// Some ink within a pixel of `(x, y)`: a hairline may lie between two pixels.
fn inked(pic: &Pic, (x, y): (f64, f64)) -> bool {
    let step = 1.0 / PPI_FINE;
    [-1.0, 0.0, 1.0].into_iter().any(|by| pic.at(x + by * step, y)[0] < 200)
}

/// A circle of radius `r` centred at `(x, y)` whose outline is a hairline: ink on the circle, and white four pixels to either side of it.
#[track_caller]
fn is_hairline_ring(pic: &Pic, (x, y): (f64, f64), r: f64, what: &str) {
    assert!(pic.is_white(x, y), "{what}: white in the middle of ({x}, {y}): {:?}", pic.at(x, y));
    assert!(inked(pic, (x + r, y)), "{what}: the stroke at the right of ({x}, {y}): {:?}", pic.at(x + r, y));
    let off = 4.0 / PPI_FINE;
    assert!(pic.is_white(x + r - off, y) && pic.is_white(x + r + off, y), "{what}: no wider than a hairline at ({x}, {y})");
}

#[test]
fn a_stroke_of_no_weight_in_a_scaled_pattern_is_a_hairline() {
    let pic = fine(&patterned(WIDE_LINE, 17 | 64, rings("0", "0")));
    is_hairline_ring(&pic, (3.125, 1.0), 0.1, "the large circle");
    is_hairline_ring(&pic, (3.375, 1.0), 0.05, "the small circle");
}

/// A scaled line end (`&H400`) keeps the master's size under the page's scale.
#[test]
fn a_stroke_of_no_weight_in_a_scaled_line_end_is_a_hairline() {
    let line = level_line(WIDE_LINE).cell("LinePattern", "1").formula("EndArrow", "USE(\"Rings\")", "254").cell("EndArrowSize", "2");
    let doc = with_masters(page(8.0, 2.0).shape(line), vec![(rings("0", "0"), 2 | 1024)]);
    let pic = fine(&doc);
    is_hairline_ring(&pic, (7.125, 1.0), 0.05, "the small circle past the end of the line");
}
