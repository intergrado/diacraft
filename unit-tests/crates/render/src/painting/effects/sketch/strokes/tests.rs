//! The strokes of a hand-drawn outline: the numbers each point takes, how many sides a stroke runs through and how the fill's
//! strokes meet.

use diacraft_geom::GeomRow;
use kurbo::{Point, Size};

use super::*;
use crate::painting::effects::sketch::outline::runs;

const BOX: [(f64, f64); 5] = [(0.0, 0.0), (3.0, 0.0), (3.0, 2.0), (0.0, 2.0), (0.0, 0.0)];
const OPEN: [(f64, f64); 4] = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (4.0, 2.0)];

/// The sides of the path through `corners` with the amount `amount`: a box when the last is the first.
fn sides_of(corners: &[(f64, f64)], amount: u8) -> Vec<Side> {
    let mut rows = vec![GeomRow::MoveTo { x: corners[0].0, y: corners[0].1 }];
    rows.extend(corners[1..].iter().map(|&(x, y)| GeomRow::LineTo { x, y }));
    runs(&rows, Size::new(8.0, 8.0), 0.0, amount).remove(0).sides
}

/// Each stroke as `r/g` of its points, the sides it takes being those that fill it. With a change equal to the steps of a side a point
/// moves `r` hundredths of an inch in the direction `g`, so both are read back from where it lies.
fn read_back(strokes: &[Stroke], sides: &[Side]) -> Vec<String> {
    let mut left = sides.iter();
    strokes
        .iter()
        .map(|stroke| {
            let mut truth = Vec::new();
            while truth.len() < stroke.line.len() {
                let side = left.next().expect("a side for the points");
                let from = usize::from(!truth.is_empty());
                truth.extend((from..=side.steps).map(|i| side.point(i)));
            }
            assert_eq!(truth.len(), stroke.line.len());
            stroke.line.iter().zip(truth).map(|(&p, t)| r_and_g(p, t)).collect::<Vec<_>>().join(" ")
        })
        .collect()
}

fn r_and_g(at: Point, truth: Point) -> String {
    let moved = at - truth;
    let r = (moved.hypot() * 100.0).round();
    let g = (moved.atan2().to_degrees().round() + 360.0) % 360.0;
    format!("{r}/{g}")
}

/// The strokes of `sides`, moving each line point by `r` hundredths of an inch.
fn whole_inches(sides: &[Side], mut numbers: Numbers) -> Vec<Stroke> {
    let steps = sides[0].steps as f64;
    of_path(sides, &mut numbers, Change { line: steps, fill: steps }, false)
}

#[test]
fn a_box_of_seed_2006_and_id_3_takes_its_numbers_as_the_rule_says() {
    let sides = sides_of(&BOX, 2);
    let strokes = whole_inches(&sides, Numbers::start(2006, 3));
    assert_eq!(read_back(&strokes, &sides), ["40/342 48/36 91/114 83/24", "69/180 72/234 26/176 69/158 86/210 29/96 6/326 41/346 60/320 59/334"]);
}

#[test]
fn an_open_line_of_three_sides_of_seed_4000_and_id_4_is_one_stroke() {
    let sides = sides_of(&OPEN, 3);
    let strokes = whole_inches(&sides, Numbers::start(4000, 4));
    assert_eq!(read_back(&strokes, &sides), ["32/161 93/231 39/61 70/107 94/137 55/269 98/291 32/89 56/135 79/227 46/33 10/175 75/85"]);
}

#[test]
fn a_line_with_no_change_lies_on_its_true_path_while_its_fill_moves() {
    let sides = sides_of(&BOX, 5);
    let still = of_path(&sides, &mut Numbers::start(1, 1), Change { line: 0.0, fill: 0.5 }, false);
    let truth = |side: &Side| (0..=side.steps).map(|i| side.point(i)).collect::<Vec<_>>();
    assert_eq!(still[0].line[..7], truth(&sides[0])[..]);
    assert!(still[0].fill.iter().zip(&still[0].line).any(|(f, l)| f.distance(*l) > 0.01), "{still:?}");
}

#[test]
fn the_fill_takes_a_copy_of_the_numbers_and_moves_nothing_of_the_lines() {
    let sides = sides_of(&BOX, 5);
    let lines = |fill: f64| {
        let mut numbers = Numbers::start(3, 9);
        let strokes = of_path(&sides, &mut numbers, Change { line: 0.4, fill }, false);
        (strokes.iter().map(|s| s.line.clone()).collect::<Vec<_>>(), numbers)
    };
    assert_eq!(lines(0.0), lines(0.9));
}

#[test]
fn a_stroke_of_the_fill_starts_where_the_one_before_it_ended() {
    let sides = sides_of(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (2.0, 1.0), (2.0, 2.0), (3.0, 2.0), (3.0, 3.0), (4.0, 3.0), (4.0, 4.0)], 5);
    for seed in 1..40 {
        let strokes = of_path(&sides, &mut Numbers::start(seed, 1), Change { line: 0.3, fill: 0.3 }, false);
        for pair in strokes.windows(2) {
            assert_eq!(pair[1].fill.first(), pair[0].fill.last(), "seed {seed}");
            assert_ne!(pair[1].line.first(), pair[0].line.last(), "seed {seed}: the line's strokes do not meet exactly");
        }
    }
}

#[test]
fn every_stroke_takes_one_to_four_sides_and_together_they_take_all() {
    let sides = sides_of(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (2.0, 1.0), (2.0, 2.0), (3.0, 2.0), (3.0, 3.0), (4.0, 3.0), (4.0, 4.0)], 5);
    let mut seen = [false; 5];
    for seed in 0..200 {
        let strokes = of_path(&sides, &mut Numbers::start(seed, 1), Change { line: 0.2, fill: 0.2 }, false);
        // A stroke of k sides of 6 steps has 6 k + 1 points.
        let taken: Vec<usize> = strokes.iter().map(|s| (s.line.len() - 1) / 6).collect();
        assert_eq!(taken.iter().sum::<usize>(), sides.len(), "seed {seed}: {taken:?}");
        taken.iter().for_each(|&k| seen[k] = true);
    }
    assert_eq!(seen, [false, true, true, true, true]);
}

#[test]
fn a_side_of_no_length_gets_points_that_are_numbers() {
    let sides = sides_of(&[(1.0, 1.0), (1.0, 1.0), (1.0, 1.0), (2.0, 1.0)], 5);
    let strokes = of_path(&sides, &mut Numbers::start(1, 1), Change { line: 0.2, fill: 0.2 }, false);
    assert!(strokes.iter().flat_map(|s| s.line.iter().chain(&s.fill)).all(|p| p.is_finite()), "{strokes:?}");
}

#[test]
fn passing_over_a_path_leaves_the_numbers_as_drawing_it_does() {
    let sides = sides_of(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (2.0, 1.0), (2.0, 2.0), (3.0, 2.0), (3.0, 3.0)], 7);
    for seed in 0..50 {
        for headed in [false, true] {
            let mut drawn = Numbers::start(seed, 2);
            let mut passed = drawn;
            of_path(&sides, &mut drawn, Change { line: 0.2, fill: 0.2 }, headed);
            pass_over(&sides, &mut passed, headed);
            assert_eq!(passed, drawn, "seed {seed}");
        }
    }
}

#[test]
fn a_line_of_nine_sides_with_line_ends_is_one_stroke_after_one_unused_number() {
    let stairs: Vec<(f64, f64)> = (0..10).map(|i| (f64::from((i + 1) / 2), f64::from(i / 2))).collect();
    let sides = sides_of(&stairs, 5);
    let mut numbers = Numbers::start(9514, 2);
    let strokes = of_path(&sides, &mut numbers, Change { line: 6.0, fill: 6.0 }, true);
    assert_eq!(strokes.len(), 1);
    assert_eq!(strokes[0].line.len(), 55);
    let points = read_back(&strokes, &sides)[0].clone();
    let first: Vec<&str> = points.split(' ').take(8).collect();
    assert_eq!(first[..7], ["80/144", "77/46", "70/236", "40/34", "15/224", "59/78", "50/268"]);
    // The first point of the second side, 49/18, is left out.
    assert_ne!(first[7], "49/18");
}
