use super::*;

#[test]
fn a_number_a_file_rounded_is_the_same_and_a_step_a_person_made_is_not() {
    assert!(near(2.0, 2.000_4));
    assert!(!near(2.0, 2.002));
}

#[test]
fn a_length_is_so_many_times_the_drops_and_once_where_the_drop_had_none() {
    assert_eq!(scale_of(4.0, 2.0), 2.0);
    assert_eq!(scale_of(4.0, 0.0), 1.0);
}
