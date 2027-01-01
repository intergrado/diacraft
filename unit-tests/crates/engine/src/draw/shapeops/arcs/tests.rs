use super::*;

#[test]
fn the_candidates_of_a_piece_are_the_arcs_of_the_rows_that_drew_its_segments() {
    // A straight segment, then an arc of several cubics.
    let rows = [GeomRow::MoveTo { x: 0.0, y: 0.0 }, GeomRow::LineTo { x: 1.0, y: 0.0 }, GeomRow::ArcTo { x: 3.0, y: 0.0, bow: 0.5 }];
    let arcs = Arcs::of(&rows, (1.0, 1.0), Affine::IDENTITY);
    assert!(arcs.under(0, 0.0, 1.0).is_empty(), "the straight segment");
    assert_eq!(arcs.under(0, 1.2, 1.8).len(), 1);
    assert_eq!(arcs.under(0, 0.5, 1.5).len(), 1, "a part of the line and a part of the arc");
    // The second path of a section counts its segments on from the first.
    assert_eq!(arcs.under(1, 0.2, 0.8).len(), 1);
    let oval = [GeomRow::Ellipse { x: 0.0, y: 0.0, first_x: 2.0, first_y: 0.0, second_x: 0.0, second_y: 1.0 }];
    assert_eq!(Arcs::of(&oval, (4.0, 2.0), Affine::IDENTITY).under(0, 0.5, 1.5).len(), 1);
}

#[test]
fn a_piece_that_runs_over_more_than_three_arcs_is_held_against_none() {
    let mut rows = vec![GeomRow::MoveTo { x: 0.0, y: 0.0 }];
    rows.extend((1..=4).map(|k| GeomRow::ArcTo { x: f64::from(k), y: 0.0, bow: 0.25 }));
    let arcs = Arcs::of(&rows, (1.0, 1.0), Affine::IDENTITY);
    assert!(arcs.under(0, 0.0, 1000.0).is_empty());
    assert_eq!(arcs.under(0, 0.0, 0.5).len(), 1);
}
