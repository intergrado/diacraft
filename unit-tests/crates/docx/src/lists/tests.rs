use super::*;

fn ids(items: &[(u8, Option<u32>)]) -> Vec<u32> {
    let mut lists = Lists::default();
    items.iter().map(|&(level, number)| lists.item(level, number).list).collect()
}

#[test]
fn numbers_that_follow_stay_in_one_list_through_the_levels_under_them() {
    let items = [(0, Some(1)), (1, Some(1)), (1, Some(2)), (0, Some(2)), (1, Some(1)), (2, None), (0, Some(3))];
    assert_eq!(ids(&items), [1; 7]);
}

#[test]
fn a_number_that_does_not_follow_starts_a_list() {
    assert_eq!(ids(&[(0, Some(1)), (0, Some(1))]), [1, 2]);
    assert_eq!(ids(&[(0, Some(1)), (0, Some(5))]), [1, 2]);
    assert_eq!(ids(&[(0, Some(1)), (1, Some(1)), (0, Some(2)), (1, Some(4))]), [1, 1, 1, 2]);
}

#[test]
fn bullets_and_numbers_at_one_level_are_two_lists() {
    assert_eq!(ids(&[(0, None), (0, None), (0, Some(1))]), [1, 1, 2]);
    assert_eq!(ids(&[(0, Some(1)), (0, None)]), [1, 2]);
}

#[test]
fn another_block_ends_the_list_and_the_item_says_its_start_and_level() {
    let mut lists = Lists::default();
    let first = lists.item(0, Some(4));
    lists.end();
    let second = lists.item(200, Some(5));
    assert!(first.ordered && first.start == 4 && first.list == 1);
    assert_eq!((second.list, second.level, second.start), (2, MAX_LIST_LEVEL, 5));
}
