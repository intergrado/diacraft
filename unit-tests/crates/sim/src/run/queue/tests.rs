use std::cell::Cell;
use std::mem::size_of;

use super::{Event, Queue, ROOM};
use crate::ids::Position as _;
use crate::run::slots::{Slots, Turn};
use crate::{NodeId, Ticks};

fn arrival(number: usize) -> Event {
    Event::Arrival(NodeId::of(number))
}

/// Turns of different places.
fn turns(count: usize) -> Vec<Turn> {
    let mut slots = Slots::default();
    (0..count)
        .map(|_| {
            let place = slots.put(()).unwrap();
            slots.turn(place).unwrap()
        })
        .collect()
}

/// Everything in `queue`, in the order it comes out.
fn drained(queue: &mut Queue) -> Vec<(Ticks, Event)> {
    let mut out = Vec::new();
    while let Some(next) = queue.next() {
        queue.take();
        out.push(next);
    }
    out
}

#[test]
fn events_of_one_time_come_out_in_the_order_they_went_in() {
    let mut queue = Queue::default();
    for number in 0..1_000 {
        queue.put(Ticks(7), arrival(number));
    }
    let wanted: Vec<_> = (0..1_000).map(|number| (Ticks(7), arrival(number))).collect();
    assert_eq!(drained(&mut queue), wanted);
}

#[test]
fn an_earlier_time_comes_first_whenever_it_was_made() {
    let mut queue = Queue::default();
    for at in [5, 3, 9, 3] {
        queue.put(Ticks(at), arrival(0));
    }
    let times: Vec<_> = drained(&mut queue).into_iter().map(|(at, _)| at.0).collect();
    assert_eq!(times, [3, 3, 5, 9]);
}

/// The deadline is made first, and its instant makes one more event while it waits.
#[test]
fn a_deadline_comes_last_at_its_time() {
    let mut queue = Queue::default();
    queue.add(Ticks(5), true, arrival(0));
    queue.put(Ticks(5), arrival(1));
    queue.put(Ticks(6), arrival(3));
    assert_eq!(queue.next(), Some((Ticks(5), arrival(1))));
    queue.take();
    queue.put(Ticks(5), arrival(2));
    let wanted = [(Ticks(5), arrival(2)), (Ticks(5), arrival(0)), (Ticks(6), arrival(3))];
    assert_eq!(drained(&mut queue), wanted);
}

/// Three messages go out together. What each of them makes for the same instant comes after the last one, and what was made before them
/// comes first.
#[test]
fn messages_that_are_sent_together_come_one_after_the_other() {
    let mut queue = Queue::default();
    let sends = |left| Event::Sends { from: NodeId(4), case: 9, left };
    queue.put(Ticks(5), arrival(0));
    queue.put(Ticks(5), sends(3));
    queue.put(Ticks(5), arrival(1));
    let mut out = Vec::new();
    while let Some((_, event)) = queue.next() {
        queue.take();
        if let Event::Sends { .. } = event {
            queue.put(Ticks(5), arrival(2));
        }
        out.push(event);
    }
    assert_eq!(out, [arrival(0), sends(3), sends(2), sends(1), arrival(1), arrival(2), arrival(2), arrival(2)]);
}

/// The first visit made its two deadlines before the second visit made its own, and has only one of them in the queue at a time.
#[test]
fn deadlines_keep_the_order_in_which_they_were_made() {
    let (mut queue, turns) = (Queue::default(), turns(2));
    let first = queue.numbers(2);
    queue.put_due(Ticks(3), first, turns[0]);
    let second = queue.numbers(1);
    queue.put_due(Ticks(8), second, turns[1]);
    queue.take();
    queue.put_due(Ticks(8), first + 1, turns[0]);
    queue.put(Ticks(8), arrival(0));
    let wanted = [arrival(0), Event::Due(turns[0]), Event::Due(turns[1])].map(|event| (Ticks(8), event));
    assert_eq!(drained(&mut queue), wanted);
}

/// The queue looks for what is over only when it has grown, so that all looks together cost no more than what was put in.
#[test]
fn what_is_over_leaves_a_queue_that_has_grown() {
    let (mut queue, looked) = (Queue::default(), Cell::new(0_usize));
    let is_to_come = |event: &Event| {
        looked.set(looked.get() + 1);
        matches!(event, Event::Arrival(node) if node.0.is_multiple_of(100))
    };
    for number in 0..10 * ROOM {
        queue.put(Ticks(number as u64), arrival(number));
        queue.tidy(is_to_come);
        assert!(queue.heap.len() <= ROOM);
    }
    assert!(looked.get() <= 11 * ROOM, "{}", looked.get());
    let left: Vec<_> = drained(&mut queue).into_iter().filter(|(at, _)| at.0.is_multiple_of(100)).map(|(at, _)| at.0).collect();
    assert_eq!(left, (0..10 * ROOM as u64).step_by(100).collect::<Vec<_>>());
}

#[test]
fn queues_with_the_same_to_come_are_equal() {
    let (mut one, mut other) = (Queue::default(), Queue::default());
    one.put(Ticks(1), arrival(0));
    assert_ne!(one, other);
    other.put(Ticks(1), arrival(0));
    assert_eq!(one, other);
}

/// A million of them stand in a run at its limit.
#[test]
fn an_event_takes_32_bytes_in_the_queue() {
    assert!(size_of::<(Ticks, bool, u64, Event)>() <= 32);
}
