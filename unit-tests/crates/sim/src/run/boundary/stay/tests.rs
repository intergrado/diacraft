use super::{Due, Stay};
use crate::Ticks;

/// Of the events 0 to 2 the last one is due first. The numbers are those of the order in which they were made.
#[test]
fn deadlines_come_out_by_their_time_with_the_numbers_of_their_events() {
    let mut stay = Stay::default();
    let mut dues = vec![Due { at: Ticks(9), event: 0 }, Due { at: Ticks(9), event: 1 }, Due { at: Ticks(4), event: 2 }];
    dues.sort_unstable();
    stay.set(dues, 100);
    let mut out = Vec::new();
    while let Some(next) = stay.next() {
        out.push((next, stay.take()));
    }
    assert_eq!(out, [((Ticks(4), 102), Some(2)), ((Ticks(9), 100), Some(0)), ((Ticks(9), 101), Some(1))]);
    assert_eq!(stay.take(), None);
}
