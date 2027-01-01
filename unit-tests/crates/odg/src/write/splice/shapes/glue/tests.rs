//! The `draw:glue-point` elements of a file once a row before theirs is taken out.

use diacraft_doc::RawAttrs;

use super::*;

/// The attributes of an element of the id `id` that is placed from a corner.
fn attrs(id: &str) -> RawAttrs {
    RawAttrs::from_pairs([("xml:id", "p"), ("draw:id", id), ("svg:x", "1cm"), ("draw:align", "top-left")])
}

/// The rows from the number 4 on, each at its place.
fn points(places: &[f64]) -> Vec<GlueRow> {
    places.iter().enumerate().map(|(at, x)| GlueRow { row: at + 4, point: GluePoint { x: *x, y: 0.5, way: None } }).collect()
}

/// The numbers that the rows of the file at `was` have among the rows at `now`, where they are others, in the order of the file, and the steps that it took.
fn renumbered(was: &[f64], now: &[f64]) -> (Vec<(usize, usize)>, usize) {
    let edit = PointsEdit { now: points(now), was: points(was), frame: None, was_frame: None, moved: false };
    let mut steps = 0;
    let mut found: Vec<(usize, usize)> = edit.renumbered(4, &mut steps).into_iter().collect();
    found.sort_unstable();
    (found, steps)
}

#[test]
fn a_row_that_is_taken_out_moves_those_after_it_up() {
    assert_eq!(renumbered(&[0.1, 0.2, 0.3], &[0.2, 0.3]).0, [(5, 4), (6, 5)]);
    assert_eq!(renumbered(&[0.1, 0.2, 0.3], &[0.1, 0.3]).0, [(6, 5)], "a row that stays has its own number");
    assert_eq!(renumbered(&[0.1, 0.2, 0.3], &[0.1, 0.2]).0, [], "the last");
    assert_eq!(renumbered(&[0.1, 0.2, 0.3, 0.4], &[0.2, 0.4]).0, [(5, 4), (7, 5)], "two of them");
}

/// A row that was moved as well is none of the file's, those after it are, and a row that was put in moves them down.
#[test]
fn a_row_that_was_moved_is_none_of_the_files() {
    assert_eq!(renumbered(&[0.1, 0.2, 0.3], &[0.9, 0.3]).0, [(6, 5)]);
    assert_eq!(renumbered(&[0.1, 0.2], &[0.1, 0.9, 0.2]).0, [(5, 6)]);
}

/// Points at one place are told by their numbers, and each stands for one row.
#[test]
fn points_at_one_place_stand_for_one_row_each() {
    assert_eq!(renumbered(&[0.5, 0.5, 0.5], &[0.5, 0.5]).0, []);
    assert_eq!(renumbered(&[0.1, 0.5, 0.5], &[0.5, 0.5]).0, [(6, 4)], "one stays under its number");
}

/// The rows after one that is taken out are each found at the first look, however many there are.
#[test]
fn each_row_is_found_at_the_first_look() {
    let places: Vec<f64> = (0..1000).map(f64::from).collect();
    let (found, steps) = renumbered(&places, places.get(1..).unwrap());
    assert_eq!(found.len(), 999);
    assert!(steps < 4000, "{steps}");
}

/// The model writer keeps the element with the new number, and leaves out the one whose row is gone.
#[test]
fn a_kept_element_is_written_under_the_number_of_its_row() {
    let points = ModelPoints { first: 4, keep: HashMap::from([(5, 4), (7, 7)]), made: String::new() };
    let element = |id| RawElement { name: "draw:glue-point".into(), attrs: attrs(id), children: Vec::new() };
    assert_eq!(points.renumbered(&element("5")), Some(element("4")));
    assert_eq!([points.renumbered(&element("4")), points.renumbered(&element("7"))], [None, None]);
    assert_eq!(["4", "5", "7", "2"].map(|id| points.keeps(&attrs(id))), [false, true, true, true]);
}
