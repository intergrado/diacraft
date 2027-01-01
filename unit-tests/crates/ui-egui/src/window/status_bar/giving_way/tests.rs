use super::*;

const PARTS: [(Part, f32); 2] = [(Part::Cell, 100.0), (Part::Size, 200.0)];

#[test]
fn the_size_gives_way_before_the_cell_and_only_as_far_as_the_notice_needs() {
    assert_eq!(given_way(700.0, 400.0, &PARTS), [], "all fit");
    assert_eq!(given_way(650.0, 400.0, &PARTS), [Part::Size]);
    assert_eq!(given_way(500.0, 400.0, &PARTS), [Part::Size]);
    assert_eq!(given_way(499.0, 400.0, &PARTS), [Part::Size, Part::Cell]);
    assert_eq!(given_way(10.0, 400.0, &PARTS), [Part::Size, Part::Cell], "the notice is then cut");
}

#[test]
fn a_part_that_is_not_shown_gives_nothing() {
    assert_eq!(given_way(10.0, 400.0, &[]), []);
    assert_eq!(given_way(450.0, 400.0, &[(Part::Cell, 100.0)]), [Part::Cell]);
}
