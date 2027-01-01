//! A line whose line jumps are gaps has its arrowheads at its ends alone (`BeginArrow`, `EndArrow`): the pieces a gap leaves are one line.
//!
//! The pictures of PNG, SVG, PDF, EMF, the window and the copy for other programs are all made by the same frame, so what a target is told here
//! is what each of them draws. Number 4 is a solid triangle: its first point is its tip, and the other two are its back.

use std::sync::Arc;

use diacraft_doc::Document;
use diacraft_render::{Paint, Pixmap, Renderer, Target, TextRun};
use diacraft_testkit::build::ShapeBuilder;
use kurbo::{Affine, BezPath, PathEl, Point, Stroke, Vec2};

use crate::support::*;

const ONE_GAP: &[(&str, f64, f64)] = &[("MoveTo", 0.0, 0.0), ("LineTo", 1.46, 0.0), ("MoveTo", 1.54, 0.0), ("LineTo", 3.0, 0.0)];

/// The heads of a level line from x 0.5 to 3.5 at height 2: the begin's back runs right, the end's back runs left.
const LEVEL_HEADS: &[Head] = &[((0.5, 2.0), (1.0, 0.0)), ((3.5, 2.0), (-1.0, 0.0))];

/// What a target was told of the black paths: each one filled and each one stroked.
struct Marks {
    filled: Vec<BezPath>,
    stroked: Vec<(BezPath, Vec<f64>)>,
}

/// Where a head is expected: its tip and the direction from the tip back to the middle of its back, on the page.
type Head = ((f64, f64), (f64, f64));

impl Target for Marks {
    fn to_px(&self) -> Affine {
        // Paper inches to pixels, y down, on a page of 4 by 4 inches.
        Affine::new([100.0, 0.0, 0.0, -100.0, 0.0, 400.0])
    }
    fn size(&self) -> (f64, f64) {
        (400.0, 400.0)
    }
    fn fill(&mut self, path: &BezPath, paint: &Paint, _: bool) {
        if *paint == Paint::Solid(diacraft_color::Rgba::BLACK) {
            self.filled.push(path.clone());
        }
    }
    fn fill_with_paint_transform(&mut self, path: &BezPath, paint: &Paint, even_odd: bool, _: Affine) {
        self.fill(path, paint, even_odd);
    }
    fn stroke_with_paint_transform(&mut self, path: &BezPath, stroke: &Stroke, _: &Paint, _: Affine) {
        self.stroked.push((path.clone(), stroke.dash_pattern.to_vec()));
    }
    fn blurred<F: FnOnce(&mut Self)>(&mut self, _: f64, draw: F) {
        draw(self);
    }
    fn push_clip(&mut self, _: &BezPath) {}
    fn pop_clip(&mut self) {}
    fn image(&mut self, _: &Arc<Pixmap>, _: Affine) {}
    fn mark(&self) -> usize {
        0
    }
    fn rewind(&mut self, _: usize) {}
    fn wants_text(&self) -> bool {
        false
    }
    fn text_run(&mut self, _: &TextRun<'_>) -> bool {
        false
    }
}

fn marks(doc: &Document) -> Marks {
    let mut target = Marks { filled: Vec::new(), stroked: Vec::new() };
    let skipped = Renderer::new().draw_onto(doc, 1, &mut target);
    assert!(skipped.is_empty(), "{skipped:?}");
    target
}

/// The heads of the frame: the tip of each filled triangle and the direction from it back to the middle of its back.
fn heads(marks: &Marks) -> Vec<(Point, Vec2)> {
    let mut out = Vec::new();
    for path in &marks.filled {
        for ring in path.elements().chunk_by(|_, next| !matches!(next, PathEl::MoveTo(_))) {
            let [PathEl::MoveTo(tip), PathEl::LineTo(a), PathEl::LineTo(b), ..] = *ring else { continue };
            let back = Point::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0) - tip;
            out.push((tip, back / back.hypot()));
        }
    }
    out.sort_by(|p, q| p.0.x.total_cmp(&q.0.x).then(p.0.y.total_cmp(&q.0.y)));
    out
}

fn head_is_at(head: (Point, Vec2), tip: (f64, f64), back: (f64, f64)) -> bool {
    (head.0 - Point::new(tip.0, tip.1)).hypot() < 1.0e-6 && (head.1 - Vec2::new(back.0, back.1)).hypot() < 1.0e-6
}

fn assert_heads(marks: &Marks, expected: &[Head]) {
    let found = heads(marks);
    assert_eq!(found.len(), expected.len(), "heads at {found:?}");
    for (head, (tip, back)) in found.iter().zip(expected) {
        assert!(head_is_at(*head, *tip, *back), "expected a head at {tip:?} back along {back:?}, found {found:?}");
    }
}

/// The points at which the pieces of the stroked shaft start (`MoveTo`) and the last point of all of them: what of the line is drawn.
fn shaft(marks: &Marks) -> (Vec<(f64, f64)>, (f64, f64)) {
    let (path, _) = marks.stroked.first().expect("a shaft");
    let mut starts = Vec::new();
    let mut last = (0.0, 0.0);
    for el in path.elements() {
        match *el {
            PathEl::MoveTo(p) => {
                starts.push((p.x, p.y));
                last = (p.x, p.y);
            }
            PathEl::LineTo(p) | PathEl::QuadTo(_, p) | PathEl::CurveTo(_, _, p) => last = (p.x, p.y),
            PathEl::ClosePath => {}
        }
    }
    (starts, last)
}

fn near(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < 1.0e-6 && (a.1 - b.1).abs() < 1.0e-6
}

/// The rows of a route: `M x y` starts a piece, `L x y` goes on, in the shape's own frame (inches).
fn route(rows: &[(&'static str, f64, f64)]) -> Vec<(&'static str, Vec<(&'static str, f64)>)> {
    rows.iter().map(|(kind, x, y)| (*kind, vec![("X", *x), ("Y", *y)])).collect()
}

/// A connector from (0.5, 2) on the page, its ends 3 inches apart along x unless `rows` say otherwise, a head of number 4 at both ends.
fn connector(rows: &[(&'static str, f64, f64)]) -> ShapeBuilder {
    geometry_of(shape_at(1, 0.5, 2.0, 3.0, 0.0), route(rows))
        .cell("BeginX", "0.5")
        .cell("BeginY", "2")
        .cell("EndX", "3.5")
        .cell("EndY", "2")
        .cell("FillPattern", "0")
        .cell("LineColor", "#000000")
        .cell("LineWeight", "0.02")
        .cell("BeginArrow", "4")
        .cell("EndArrow", "4")
}

/// The connector with the line jumps of the style `Gap`.
fn gapped(rows: &[(&'static str, f64, f64)]) -> ShapeBuilder {
    connector(rows).cell("ConLineJumpStyle", "2")
}

#[test]
fn a_line_with_one_gap_has_a_head_at_its_begin_and_at_its_end_alone() {
    let marks = marks(&one_page(vec![gapped(ONE_GAP)]));
    assert_heads(&marks, LEVEL_HEADS);
}

#[test]
fn a_line_with_three_gaps_has_a_head_at_its_begin_and_at_its_end_alone() {
    let rows = [
        ("MoveTo", 0.0, 0.0),
        ("LineTo", 0.71, 0.0),
        ("MoveTo", 0.79, 0.0),
        ("LineTo", 1.46, 0.0),
        ("MoveTo", 1.54, 0.0),
        ("LineTo", 2.21, 0.0),
        ("MoveTo", 2.29, 0.0),
        ("LineTo", 3.0, 0.0),
    ];
    let marks = marks(&one_page(vec![gapped(&rows)]));
    assert_heads(&marks, LEVEL_HEADS);
    // The gaps stay gaps: the shaft is drawn in its four pieces, from the back of one head to the back of the other.
    let (starts, _) = shaft(&marks);
    assert_eq!(starts.len(), 4, "{starts:?}");
}

#[test]
fn the_jump_style_of_the_page_makes_the_gap_of_a_line_that_says_none() {
    let page = page(4.0, 4.0).cell("LineJumpStyle", "2").shape(connector(ONE_GAP));
    let marks = marks(&base().page(1, page).build());
    assert_heads(&marks, LEVEL_HEADS);
}

#[test]
fn a_line_with_a_rounded_corner_and_a_gap_has_heads_at_its_ends_with_the_direction_it_has_there() {
    // Right 2 inches with a gap, then up 1 inch: the begin's back runs right, the end's back runs down.
    let rows = [("MoveTo", 0.0, 0.0), ("LineTo", 0.96, 0.0), ("MoveTo", 1.04, 0.0), ("LineTo", 2.0, 0.0), ("LineTo", 2.0, 1.0)];
    let marks = marks(&one_page(vec![gapped(&rows).cell("Rounding", "0.2")]));
    assert_heads(&marks, &[((0.5, 2.0), (1.0, 0.0)), ((2.5, 3.0), (0.0, -1.0))]);
}

#[test]
fn a_dashed_line_with_a_gap_has_two_heads_and_its_dashes_begin_anew_after_the_gap() {
    let marks = marks(&one_page(vec![gapped(ONE_GAP).cell("LinePattern", "2")]));
    assert_heads(&marks, LEVEL_HEADS);
    let (_, dashes) = marks.stroked.first().expect("a shaft");
    assert!(!dashes.is_empty(), "the shaft is dashed");
    // The shaft has both its pieces: a dash pattern begins anew at the start of each.
    let (starts, _) = shaft(&marks);
    assert_eq!(starts.len(), 2, "{starts:?}");
}

#[test]
fn a_piece_after_a_gap_that_is_shorter_than_the_head_leaves_one_head_at_the_end() {
    // Number 4 at this weight is 0.11 inch long, and its shaft stops 0.09075 behind the tip, at x = 3.40925. The last piece is 0.03 inch.
    let rows = [("MoveTo", 0.0, 0.0), ("LineTo", 2.92, 0.0), ("MoveTo", 2.97, 0.0), ("LineTo", 3.0, 0.0)];
    let marks = marks(&one_page(vec![gapped(&rows)]));
    assert_heads(&marks, LEVEL_HEADS);
    // The cut runs back over the gap into the piece before it: nothing of the shaft is drawn under the head.
    let (starts, last) = shaft(&marks);
    assert_eq!(starts.len(), 1, "{starts:?}");
    assert!(near(last, (3.40925, 2.0)), "the shaft ends under the head where its number stops it, not at {last:?}");
}

#[test]
fn a_gap_that_lies_under_the_head_at_the_begin_is_no_end_of_the_line() {
    // The shaft starts 0.09075 behind the tip, inside the gap from 0.05 to 0.13 from the begin: the pieces after it are all that is drawn.
    let rows = [("MoveTo", 0.0, 0.0), ("LineTo", 0.05, 0.0), ("MoveTo", 0.13, 0.0), ("LineTo", 3.0, 0.0)];
    let marks = marks(&one_page(vec![gapped(&rows)]));
    assert_heads(&marks, LEVEL_HEADS);
    let (starts, _) = shaft(&marks);
    assert_eq!(starts.len(), 1, "{starts:?}");
    assert!(near(starts[0], (0.63, 2.0)), "the shaft starts after the gap, not at {starts:?}");
}

#[test]
fn a_gap_at_the_very_begin_of_a_line_leaves_the_head_on_the_begin() {
    let rows = [("MoveTo", 0.0, 0.0), ("LineTo", 0.0, 0.0), ("MoveTo", 0.08, 0.0), ("LineTo", 3.0, 0.0)];
    let marks = marks(&one_page(vec![gapped(&rows)]));
    assert_heads(&marks, LEVEL_HEADS);
}

#[test]
fn a_closed_line_with_a_gap_has_no_heads() {
    // A ring from (0, 0) back to (0, 0), its gap on the last side.
    let rows = [
        ("MoveTo", 0.0, 0.0),
        ("LineTo", 2.0, 0.0),
        ("LineTo", 2.0, 1.0),
        ("LineTo", 0.0, 1.0),
        ("LineTo", 0.0, 0.54),
        ("MoveTo", 0.0, 0.46),
        ("LineTo", 0.0, 0.0),
    ];
    let marks = marks(&one_page(vec![gapped(&rows).cell("EndX", "0.5")]));
    assert_heads(&marks, &[]);
}

// What a person drew of their own keeps its heads on each piece, as it did.

#[test]
fn two_pieces_that_do_not_go_on_from_each_other_keep_their_own_heads() {
    // Two level pieces, one above the other: no gap of a jump.
    let rows = [("MoveTo", 0.0, 0.0), ("LineTo", 1.0, 0.0), ("MoveTo", 2.0, 0.5), ("LineTo", 3.0, 0.5)];
    let marks = marks(&one_page(vec![gapped(&rows)]));
    assert_eq!(heads(&marks).len(), 4);
}

#[test]
fn two_pieces_that_turn_at_their_gap_keep_their_own_heads() {
    // The second piece starts ahead of the first and then goes up: no gap of a jump.
    let rows = [("MoveTo", 0.0, 0.0), ("LineTo", 1.0, 0.0), ("MoveTo", 1.2, 0.0), ("LineTo", 1.2, 1.0)];
    let marks = marks(&one_page(vec![gapped(&rows)]));
    assert_eq!(heads(&marks).len(), 4);
}

#[test]
fn a_piece_that_goes_back_over_the_way_keeps_its_own_heads() {
    let rows = [("MoveTo", 0.0, 0.0), ("LineTo", 2.0, 0.0), ("MoveTo", 1.5, 0.0), ("LineTo", 3.0, 0.0)];
    let marks = marks(&one_page(vec![gapped(&rows)]));
    assert_eq!(heads(&marks).len(), 4);
}

#[test]
fn a_line_whose_jump_style_is_no_gap_keeps_the_heads_of_each_piece() {
    // The arc style (the default) lifts no pen, so two pieces in a row were made by a person.
    let marks = marks(&one_page(vec![connector(ONE_GAP).cell("ConLineJumpStyle", "1")]));
    assert_eq!(heads(&marks).len(), 4);
}

#[test]
fn a_shape_that_is_no_line_keeps_the_heads_of_each_piece_whatever_the_page_says() {
    // No BeginX: a shape of two dashes drawn by hand is no connector and takes no jump.
    let shape = geometry_of(shape_at(1, 0.5, 2.0, 3.0, 0.0), route(ONE_GAP))
        .cell("FillPattern", "0")
        .cell("LineColor", "#000000")
        .cell("LineWeight", "0.02")
        .cell("BeginArrow", "4")
        .cell("EndArrow", "4");
    let page = page(4.0, 4.0).cell("LineJumpStyle", "2").shape(shape);
    let marks = marks(&base().page(1, page).build());
    assert_eq!(heads(&marks).len(), 4);
}
