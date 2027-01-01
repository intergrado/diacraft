use diacraft_engine::draw::pen::Tool as PenTool;
use diacraft_engine::snap::{Axis, Target as SnapTarget};

use super::{DIRECTIONS, GuideLine, Pull, guide_line, held, keep_guide_marks, meet, pull};
use crate::edit::drags::snapping::Mark;

/// Twelve screen points at 100%, in inches.
const REACH: f64 = 12.0 / 96.0;

/// Twenty-four screen points at 100%, in inches: how far a meeting place may lie from the pointer.
const MEETING: f64 = 24.0 / 96.0;

/// Whether `got` pulls onto `degrees` and ends at `end`, to a millionth of an inch.
fn is(got: Option<Pull>, degrees: u16, end: (f64, f64)) -> bool {
    got.is_some_and(|got| got.degrees == degrees && (got.end.0 - end.0).abs() < 1.0e-9 && (got.end.1 - end.1).abs() < 1.0e-9)
}

#[test]
fn a_line_pulls_to_the_nearest_of_eight_directions() {
    let tool = PenTool::Line;
    let got = pull(tool, (1.0, 1.0), (3.0, 1.1), REACH);
    assert!(is(got, 0, (3.0, 1.0)), "{tool:?}: {got:?}");
    let got = pull(tool, (1.0, 1.0), (0.95, -1.0), REACH);
    assert!(is(got, 270, (1.0, -1.0)), "{tool:?}: {got:?}");
    let got = pull(tool, (1.0, 1.0), (0.0, 2.1), REACH);
    assert!(is(got, 135, (-0.05, 2.05)), "{tool:?}: {got:?}");
}

#[test]
fn an_arc_pulls_to_no_direction_beside_any_of_the_eight() {
    let start = (1.0, 1.0);
    for (degrees, x, y) in DIRECTIONS {
        let length = (x * x + y * y).sqrt();
        let (ux, uy) = (x / length, y / length);
        for pixels in [5.0, 10.0, 20.0] {
            let off = pixels / 96.0;
            let pointer = (start.0 + ux * 1.5 - uy * off, start.1 + uy * 1.5 + ux * off);
            assert_eq!(pull(PenTool::Arc, start, pointer, REACH), None, "{pixels} pixels beside {degrees} degrees");
        }
    }
}

#[test]
fn a_rectangle_and_an_ellipse_pull_to_the_diagonals_only() {
    for tool in [PenTool::Rectangle, PenTool::Ellipse] {
        assert_eq!(pull(tool, (1.0, 1.0), (3.0, 1.05), REACH), None, "{tool:?}: a level drag is not a square");
        let got = pull(tool, (1.0, 1.0), (3.1, 3.0), REACH);
        assert!(is(got, 45, (3.05, 3.05)), "{tool:?}: {got:?}");
        let got = pull(tool, (1.0, 1.0), (-1.0, -1.1), REACH).unwrap();
        assert_eq!(got.degrees, 225);
        assert_eq!(got.end.0 - 1.0, got.end.1 - 1.0, "{tool:?}: the two sides are one number");
    }
}

#[test]
fn a_stroke_is_not_pulled() {
    for tool in [PenTool::Freeform, PenTool::Pencil] {
        assert_eq!(pull(tool, (0.0, 0.0), (1.0, 0.0), REACH), None, "{tool:?}");
    }
}

#[test]
fn the_reach_is_square_to_the_direction_and_no_line_has_no_length() {
    let line = PenTool::Line;
    assert!(pull(line, (0.0, 0.0), (5.0, 0.12), REACH).is_some(), "a long line just inside");
    assert_eq!(pull(line, (0.0, 0.0), (5.0, 0.13), REACH), None, "and just outside, however small the angle");
    assert_eq!(pull(line, (0.0, 0.0), (0.0, 0.0), REACH), None, "at the start there is no direction");
    let short = pull(line, (0.0, 0.0), (0.05, 0.03), REACH);
    assert!(is(short, 45, (0.04, 0.04)), "{short:?}");
    assert_eq!(pull(line, (0.0, 0.0), (4.0e-7, 0.0), REACH), None, "a length that rounds to none");
    assert_eq!(pull(line, (0.0, 0.0), (f64::NAN, 1.0), REACH), None);
}

/// The upright guide at `x`, and a guide whose normal is at `degrees`.
fn upright(x: f64) -> GuideLine {
    GuideLine { normal: (1.0, 0.0), at: x }
}

fn slanted(degrees: f64, at: f64) -> GuideLine {
    let radians = degrees.to_radians();
    GuideLine { normal: (radians.cos(), radians.sin()), at }
}

/// The pull of `pointer` from `start` with `guide` holding the end too: the pull, and where it and the guide meet.
fn met(tool: PenTool, start: (f64, f64), pointer: (f64, f64), guide: GuideLine) -> Option<Pull> {
    pull(tool, start, pointer, REACH).and_then(|found| meet(found, start, pointer, guide, MEETING))
}

#[test]
fn the_end_is_where_the_direction_meets_the_guide() {
    let got = met(PenTool::Line, (1.0, 1.0), (3.03, 1.1), upright(3.0));
    assert!(is(got, 0, (3.0, 1.0)), "{got:?}");
    let got = met(PenTool::Line, (1.0, 1.0), (3.03, 3.1), upright(3.0));
    assert!(is(got, 45, (3.0, 3.0)), "{got:?}");
    // A guide at 45 degrees, x + y = 4: the level direction meets it at (3, 1).
    let got = met(PenTool::Line, (1.0, 1.0), (3.03, 1.05), slanted(45.0, 4.0 / 2.0_f64.sqrt()));
    assert!(is(got, 0, (3.0, 1.0)), "{got:?}");
}

#[test]
fn a_square_meets_the_guide_with_both_sides_the_same_number() {
    let got = met(PenTool::Rectangle, (1.0, 1.0), (2.03, 2.1), upright(2.0)).unwrap();
    assert!(is(Some(got), 45, (2.0, 2.0)), "{got:?}");
    let back = met(PenTool::Ellipse, (1.0, 1.0), (-0.03, -0.1), upright(0.0)).unwrap();
    assert_eq!(back.end.0 - 1.0, back.end.1 - 1.0, "{back:?}");
}

#[test]
fn a_meeting_place_far_from_the_pointer_or_behind_the_start_does_not_count() {
    let line = PenTool::Line;
    // 23 pixels and 25 pixels from the pointer along the level.
    assert!(met(line, (0.0, 0.0), (2.0, 0.0), upright(2.0 + 23.0 / 96.0)).is_some());
    assert_eq!(met(line, (0.0, 0.0), (2.0, 0.0), upright(2.0 + 25.0 / 96.0)), None);
    assert_eq!(met(line, (0.0, 0.0), (2.0, 0.01), GuideLine { normal: (0.0, 1.0), at: 0.05 }), None, "a guide along the direction");
    assert_eq!(met(line, (0.0, 0.0), (2.0, 0.01), slanted(89.0, 0.02)), None, "a guide nearly along it meets it far away");
    assert_eq!(met(line, (1.0, 0.0), (1.1, 0.0), upright(0.9)), None, "behind the start");
    assert_eq!(met(line, (1.0, 0.0), (1.1, 0.0), upright(1.0)), None, "at the start: no line has no length");
}

/// The mark of a line the snap held the end to, as the engine tells it.
fn line_mark(axis: Axis, normal: Option<f64>, at: f64, targets: Vec<SnapTarget>, hit: bool) -> Mark {
    Mark::Line { axis, normal, at, from: (0.0, 0.0), to: (0.0, 1.0), targets, shape: None, count: 1, hit }
}

fn place_mark(target: SnapTarget, hit: bool) -> Mark {
    Mark::Place { at: (1.0, 1.0), target, shape: None, point: None, hit }
}

#[test]
fn a_guides_line_is_read_from_its_mark() {
    let guide = vec![SnapTarget::Guide];
    assert_eq!(guide_line(&line_mark(Axis::X, None, 3.0, guide.clone(), true)), Some(upright(3.0)));
    assert_eq!(guide_line(&line_mark(Axis::Y, None, 2.0, guide.clone(), true)), Some(GuideLine { normal: (0.0, 1.0), at: 2.0 }));
    let got = guide_line(&line_mark(Axis::X, Some(std::f64::consts::FRAC_PI_4), 2.0, guide.clone(), true)).unwrap();
    assert!((got.normal.0 - got.normal.1).abs() < 1.0e-12 && got.at == 2.0, "{got:?}");
    assert_eq!(guide_line(&line_mark(Axis::X, None, 3.0, guide, false)), None, "not held to it");
    assert_eq!(guide_line(&line_mark(Axis::X, None, 3.0, vec![SnapTarget::Alignment], true)), None, "no guide");
    assert_eq!(guide_line(&place_mark(SnapTarget::Guide, true)), None, "a place is no line");
}

#[test]
fn a_point_an_outline_and_a_guide_point_hold_the_end_and_a_guide_line_does_not_stop_the_pull() {
    for target in
        [SnapTarget::ConnectionPoint, SnapTarget::Handle, SnapTarget::Vertex, SnapTarget::Outline, SnapTarget::Intersection, SnapTarget::Guide]
    {
        assert!(held(&[place_mark(target, true)]), "{target:?}");
        assert!(!held(&[place_mark(target, false)]), "{target:?} not held to");
    }
    assert!(!held(&[line_mark(Axis::X, None, 3.0, vec![SnapTarget::Guide], true)]));
    assert!(!held(&[line_mark(Axis::X, None, 3.0, vec![SnapTarget::Grid], true)]));
}

/// The end's marks go but for a guide's line; the marks of the start stay.
#[test]
fn a_pulled_end_keeps_the_mark_of_its_guide() {
    let start = place_mark(SnapTarget::Vertex, true);
    let grid = line_mark(Axis::Y, None, 1.0, vec![SnapTarget::Grid], true);
    let guide = line_mark(Axis::X, None, 3.0, vec![SnapTarget::Guide], true);
    let mut marks = vec![start.clone(), grid.clone(), guide.clone(), place_mark(SnapTarget::Vertex, false)];
    keep_guide_marks(&mut marks, 1);
    assert_eq!(marks, [start, guide]);
    let mut none = vec![grid];
    keep_guide_marks(&mut none, 5);
    assert_eq!(none.len(), 1, "a start beyond the marks keeps them all");
}
