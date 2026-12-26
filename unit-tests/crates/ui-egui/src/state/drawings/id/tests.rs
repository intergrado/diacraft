use super::*;

#[test]
fn the_first_drawing_is_number_one_and_each_next_one_is_one_more() {
    let mut counter = Counter::default();
    let numbers: Vec<u32> = (0..3).filter_map(|_| counter.next_id()).map(|id| id.0.get()).collect();
    assert_eq!(numbers, [1, 2, 3]);
}

#[test]
fn at_the_end_of_its_range_the_counter_gives_nothing_and_never_an_old_number() {
    let mut counter = Counter { last: u32::MAX - 1 };
    assert_eq!(counter.next_id().map(|id| id.0.get()), Some(u32::MAX));
    assert_eq!(counter.next_id(), None);
    assert_eq!(counter.next_id(), None);
}
