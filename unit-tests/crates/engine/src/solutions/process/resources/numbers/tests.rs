use super::*;

fn numbers(used: &[u32], counter: Option<u32>) -> Numbers {
    Numbers::new(used.iter().copied().collect(), counter)
}

#[test]
fn the_next_number_is_the_counter_or_one_more_than_the_highest() {
    for (used, counter, next) in [
        (&[][..], None, 1),
        (&[1, 5], None, 6),
        (&[1, 2], Some(4), 4),
        (&[1, 2], Some(2), 3),
        (&[1, 2], Some(0), 3),
        (&[1, 2], Some(5_000_000), 3),
        (&[], Some(MAX_NUMBER), MAX_NUMBER),
    ] {
        assert_eq!(numbers(used, counter).give(), Some(next), "{used:?} {counter:?}");
    }
}

#[test]
fn past_the_highest_number_the_lowest_that_is_free_is_given() {
    let mut numbers = numbers(&[1, 2, 4, MAX_NUMBER], None);
    assert_eq!([numbers.give(), numbers.give(), numbers.give()], [Some(3), Some(5), Some(6)]);
}

#[test]
fn no_number_is_given_when_all_are_in_use() {
    let mut numbers = Numbers::new((1..=MAX_NUMBER).collect(), None);
    assert_eq!(numbers.give(), None);
}

#[test]
fn the_counter_stays_above_what_was_given() {
    let mut numbers = numbers(&[1, 2], Some(7));
    assert_eq!((numbers.give(), numbers.counter()), (Some(7), 8));
    numbers.used.remove(&7);
    assert_eq!(numbers.give(), Some(8));
}
