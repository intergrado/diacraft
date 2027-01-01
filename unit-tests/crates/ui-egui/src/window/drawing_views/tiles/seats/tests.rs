use super::*;

/// The row of tabs is 1 to 5, and they were in front in the order 5, 3, 1, 2, 4 from the last on.
const ROW: [ViewId; 5] = [1, 2, 3, 4, 5];
const NEWEST: [ViewId; 5] = [5, 3, 1, 2, 4];

fn held(ids: &[ViewId]) -> Vec<Option<ViewId>> {
    ids.iter().copied().map(Some).collect()
}

#[test]
fn at_first_the_windows_take_the_places_in_the_order_given() {
    assert_eq!(seated(&[], &ROW, &NEWEST, 5), held(&ROW));
    assert_eq!(seated(&[], &[4, 2, 1, 3, 5], &NEWEST, 5), held(&[4, 2, 1, 3, 5]));
}

#[test]
fn those_longest_behind_stay_out_when_there_is_no_room() {
    assert_eq!(seated(&[], &ROW, &NEWEST, 3), held(&[1, 3, 5]));
    assert_eq!(seated(&[], &ROW, &NEWEST, 0), []);
}

#[test]
fn a_window_that_comes_to_the_front_moves_no_other() {
    assert_eq!(seated(&held(&ROW), &ROW, &[2, 5, 3, 1, 4], 5), held(&ROW));
}

/// Window 4 comes to the front from its tab, and takes the place of window 2, which is longest behind.
#[test]
fn a_window_that_had_no_place_takes_that_of_the_one_longest_behind() {
    assert_eq!(seated(&held(&[1, 2, 3]), &ROW, &[4, 3, 1, 2, 5], 3), held(&[1, 4, 3]));
}

#[test]
fn the_place_of_a_closed_window_stays_free() {
    let left = seated(&held(&[1, 2, 3]), &[1, 3], &[3, 1], 3);
    assert_eq!(left, [Some(1), None, Some(3)]);
    assert_eq!(seated(&left, &[1, 3], &[3, 1], 3), left, "and in the next frame");
    assert_eq!(seated(&left, &[1, 3, 4], &[4, 3, 1], 4), held(&[1, 4, 3]), "the next that is opened takes it");
}

#[test]
fn a_new_window_comes_last_where_no_place_is_free() {
    assert_eq!(seated(&held(&[2, 1]), &[1, 2, 3], &[3, 2, 1], 3), held(&[2, 1, 3]));
}

#[test]
fn a_smaller_room_lets_the_free_places_and_the_oldest_go() {
    assert_eq!(seated(&held(&ROW), &ROW, &NEWEST, 2), held(&[3, 5]));
    assert_eq!(seated(&[Some(1), None, Some(3), None], &[1, 3], &[3, 1], 3), [Some(1), None, Some(3)]);
    assert_eq!(seated(&[Some(1), None, Some(3), None], &[1, 3], &[3, 1], 2), held(&[1, 3]));
}
