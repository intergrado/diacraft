use super::*;

#[test]
fn tab_goes_through_the_cells_and_stops_at_the_ends() {
    assert_eq!(next(3, 0), Some(1));
    assert_eq!(next(3, 2), None);
    assert_eq!(previous(3, 2), Some(1));
    assert_eq!(previous(3, 0), None);
}

#[test]
fn a_number_that_is_no_cell_has_no_neighbour() {
    assert_eq!(next(3, 3), None);
    assert_eq!(next(3, usize::MAX), None);
    assert_eq!(previous(3, 3), None);
    assert_eq!(previous(0, 0), None);
}
