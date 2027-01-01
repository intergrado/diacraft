//! What the signs on the page tell of each shape, and where the middle of a flow is.

use diacraft_engine::simulation::Weight;

use super::super::checked::{Found, MOST_ROWS};
use super::{MOST_TOLD, between, half_way, marked};
use crate::edit::geom::P;

fn found(weight: Weight, shape: Option<(u32, u32)>, words: &str) -> Found {
    Found { weight, shape, words: words.to_owned() }
}

/// The list stands by weight, so a shape takes the sign of the heaviest thing found of it, and its words tell all of them.
#[test]
fn a_shape_has_one_sign_for_all_that_was_found_of_it() {
    let marks = marked(&[
        found(Weight::Stops, None, "No token arrives."),
        found(Weight::Stops, Some((1, 7)), "A never stops."),
        found(Weight::Missing, Some((1, 9)), "B has no time."),
        found(Weight::Warns, Some((1, 7)), "A is not reached."),
        found(Weight::Warns, Some((2, 7)), "C is not reached."),
    ]);
    let told: Vec<_> = marks.iter().map(|mark| ((mark.page, mark.id), mark.weight, mark.words.as_str())).collect();
    assert_eq!(
        told,
        [
            ((1, 7), Weight::Stops, "Stops the run: A never stops.\nWarning: A is not reached."),
            ((1, 9), Weight::Missing, "Missing: B has no time."),
            ((2, 7), Weight::Warns, "Warning: C is not reached."),
        ]
    );
}

#[test]
fn the_signs_and_the_lines_of_one_are_bounded() {
    let many: Vec<Found> = (0..1_000).map(|id| found(Weight::Missing, Some((1, id)), "no time")).collect();
    assert_eq!(marked(&many).len(), MOST_ROWS);
    let of_one: Vec<Found> = (0..1_000).map(|_| found(Weight::Missing, Some((1, 7)), "no time")).collect();
    let marks = marked(&of_one);
    assert_eq!((marks.len(), marks[0].words.lines().count()), (1, MOST_TOLD));
}

#[test]
fn the_middle_of_a_path_is_half_of_its_length_from_each_end() {
    for (path, middle) in [
        (vec![(0.0, 0.0), (4.0, 0.0)], (2.0, 0.0)),
        // Three along and one up: the middle is two along.
        (vec![(0.0, 0.0), (3.0, 0.0), (3.0, 1.0)], (2.0, 0.0)),
        (vec![(0.0, 0.0), (1.0, 0.0), (1.0, 3.0)], (1.0, 1.0)),
        // Two points in one place are no piece.
        (vec![(0.0, 0.0), (0.0, 0.0), (0.0, 2.0)], (0.0, 1.0)),
        (vec![(5.0, 6.0), (5.0, 6.0)], (5.0, 6.0)),
        (vec![(5.0, 6.0)], (5.0, 6.0)),
    ] {
        let (x, y): P = half_way(&path).unwrap();
        assert!((x - middle.0).abs() < 1e-12 && (y - middle.1).abs() < 1e-12, "{path:?}: ({x}, {y})");
    }
    assert_eq!(half_way(&[]), None);
}

#[test]
fn a_share_between_two_points_is_on_the_line_from_one_to_the_other() {
    assert_eq!([0.0, 0.25, 1.0].map(|share| between((0.0, 8.0), (4.0, 0.0), share)), [(0.0, 8.0), (1.0, 6.0), (4.0, 0.0)]);
}
