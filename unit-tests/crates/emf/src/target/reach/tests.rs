use kurbo::{BezPath, PathEl, Point, Rect};

use super::{Reach, reach};

/// A picture of 100 by 100 twips.
const VIEW: Rect = Rect::new(0.0, 0.0, 100.0, 100.0);

/// Marks and gaps of 10 twips.
const PATTERN: [f64; 2] = [10.0, 10.0];

fn line(points: &[(f64, f64)]) -> Vec<PathEl> {
    let mut path = BezPath::new();
    for (i, &p) in points.iter().enumerate() {
        if i == 0 {
            path.move_to(p);
        } else {
            path.line_to(p);
        }
    }
    path.elements().to_vec()
}

#[test]
fn a_line_of_few_dashes_is_laid_out_whole() {
    let els = line(&[(-1_000.0, 50.0), (1_000.0, 50.0)]);
    assert!(matches!(reach(&els, &PATTERN, 0.0, VIEW), Reach::Whole));
}

/// A million twips left of the picture and past it, at 100,000 marks and gaps: the run begins at the picture's edge, its pattern where the
/// whole line's would be there.
#[test]
fn a_long_line_is_cut_to_the_picture_in_step() {
    let els = line(&[(-1_000_007.0, 50.0), (1_000.0, 50.0)]);
    let Reach::Runs(runs) = reach(&els, &PATTERN, 3.0, VIEW) else { panic!("runs") };
    let [run] = runs.as_slice() else { panic!("{} runs", runs.len()) };
    let [PathEl::MoveTo(from), PathEl::LineTo(to)] = run.figure.as_slice() else { panic!("{:?}", run.figure) };
    assert!(from.distance(Point::new(0.0, 50.0)) < 1.0e-6 && to.distance(Point::new(100.0, 50.0)) < 1.0e-6, "{:?}", run.figure);
    // 3 of offset and 1,000,007 along the line, in periods of 20.
    assert!((run.offset - 10.0).abs() < 1.0e-6, "{}", run.offset);
}

#[test]
fn a_corner_in_the_picture_stays_in_one_run() {
    let els = line(&[(-1_000_000.0, 50.0), (50.0, 50.0), (50.0, 1_000_000.0)]);
    let Reach::Runs(runs) = reach(&els, &PATTERN, 0.0, VIEW) else { panic!("runs") };
    let [run] = runs.as_slice() else { panic!("{} runs", runs.len()) };
    assert_eq!(run.figure.len(), 3, "{:?}", run.figure);
}

#[test]
fn a_line_that_leaves_the_picture_and_comes_back_is_two_runs() {
    let els = line(&[(-1_000_000.0, 50.0), (500.0, 50.0), (500.0, 60.0), (-1_000_000.0, 60.0)]);
    let Reach::Runs(runs) = reach(&els, &PATTERN, 0.0, VIEW) else { panic!("runs") };
    assert_eq!(runs.len(), 2);
}

#[test]
fn a_line_that_misses_the_picture_has_no_run() {
    let els = line(&[(-1_000_000.0, 500.0), (1_000_000.0, 500.0)]);
    let Reach::Runs(runs) = reach(&els, &PATTERN, 0.0, VIEW) else { panic!("runs") };
    assert!(runs.is_empty());
}

/// A pattern of a thousandth of a twip puts a hundred thousand marks and gaps in the 100 twips of the picture.
#[test]
fn a_line_of_too_many_dashes_in_the_picture_is_solid() {
    let els = line(&[(0.0, 50.0), (100.0, 50.0)]);
    assert!(matches!(reach(&els, &[0.001, 0.001], 0.0, VIEW), Reach::Solid));
}

/// A closed figure whose start and end are outside the picture: each side that crosses it is its own run.
#[test]
fn a_long_closed_figure_is_cut_side_by_side() {
    let mut path = BezPath::new();
    path.move_to((-1_000_000.0, 50.0));
    path.line_to((1_000_000.0, 50.0));
    path.line_to((1_000_000.0, 60.0));
    path.line_to((-1_000_000.0, 60.0));
    path.close_path();
    let Reach::Runs(runs) = reach(path.elements(), &PATTERN, 0.0, VIEW) else { panic!("runs") };
    assert_eq!(runs.len(), 2);
}
