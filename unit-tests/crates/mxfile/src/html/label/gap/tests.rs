use super::*;

#[test]
fn margins_go_through_one_another_and_the_largest_counts_with_the_least_added() {
    let mut gap = Gap::default();
    for px in [12.0, 5.0, -4.0, -1.0] {
        gap.margin(px);
    }
    assert_eq!(gap.take(), 8.0);
    assert_eq!(gap.take(), 0.0, "a new gap begins");
}

#[test]
fn a_padding_ends_what_goes_through_and_a_padding_of_none_does_not() {
    let mut gap = Gap::default();
    gap.margin(9.0);
    gap.padding(5.0);
    gap.margin(9.0);
    assert_eq!(gap.take(), 23.0);
    let mut gap = Gap::default();
    gap.margin(9.0);
    gap.padding(0.0);
    gap.margin(9.0);
    assert_eq!(gap.take(), 9.0);
}

#[test]
fn a_gap_below_0_is_0_and_a_space_past_the_limit_is_the_limit() {
    let mut gap = Gap::default();
    gap.margin(-14.0);
    gap.margin(10.0);
    assert_eq!(gap.take(), 0.0);
    gap.margin(1e30);
    gap.padding(1e30);
    assert_eq!(gap.take(), MOST_PX);
    gap.margin(f64::NAN);
    gap.wall(f64::INFINITY);
    assert_eq!(gap.take(), 0.0, "a number that is not finite is as if it were not there");
}
