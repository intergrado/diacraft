use diacraft_testkit_base::rng::SplitMix;

use super::*;
use crate::state::drawings::id::Counter;

/// An order with `count` drawings, opened one after the other, their ids in the order of opening, and the counter that gave them.
fn opened(count: usize) -> (Order, Vec<DrawingId>, Counter) {
    let mut counter = Counter::default();
    let mut order = Order::default();
    let ids: Vec<DrawingId> = (0..count).filter_map(|_| counter.next_id()).collect();
    for id in &ids {
        assert!(order.add(*id));
    }
    (order, ids, counter)
}

#[test]
fn a_new_drawing_stands_at_the_end_of_the_row_and_in_front() {
    let (order, ids, _) = opened(3);
    assert_eq!(order.ids(), ids.as_slice());
    assert_eq!(order.front(), ids.last().copied());
    assert_eq!(order.len(), 3);
    assert!(ids.iter().all(|id| order.contains(*id)));
}

#[test]
fn closing_the_front_shows_the_one_that_was_in_front_before() {
    let (mut order, ids, _) = opened(3);
    let [a, b, c] = ids[..] else { panic!("three drawings") };
    assert!(order.bring_to_front(a));
    // The row neighbour of `a` is `b`, but `c` was in front before it.
    assert_eq!(order.remove(a), Some(c));
    assert_eq!(order.front(), Some(c));
    assert_eq!(order.ids(), [b, c]);
}

#[test]
fn closing_one_behind_leaves_the_front() {
    let (mut order, ids, _) = opened(3);
    let [a, b, c] = ids[..] else { panic!("three drawings") };
    assert_eq!(order.remove(a), Some(c));
    assert_eq!(order.front(), Some(c));
    assert_eq!(order.ids(), [b, c]);
}

#[test]
fn closing_the_only_drawing_leaves_none() {
    let (mut order, ids, _) = opened(1);
    assert_eq!(order.remove(ids[0]), None);
    assert_eq!(order.front(), None);
    assert_eq!(order.len(), 0);
}

#[test]
fn a_moved_drawing_keeps_the_stack() {
    let (mut order, ids, _) = opened(3);
    let [a, b, c] = ids[..] else { panic!("three drawings") };
    assert!(order.bring_to_front(b));
    assert!(order.move_to(c, 0));
    assert_eq!(order.ids(), [c, a, b]);
    assert_eq!(order.front(), Some(b));
    // The stack is still `a`, `c`, `b` from the back: closing the front shows `c`, then `a`.
    assert_eq!(order.remove(b), Some(c));
    assert_eq!(order.remove(c), Some(a));
}

#[test]
fn a_place_past_the_end_of_the_row_is_the_end() {
    let (mut order, ids, _) = opened(3);
    let [a, b, c] = ids[..] else { panic!("three drawings") };
    assert!(order.move_to(a, usize::MAX));
    assert_eq!(order.ids(), [b, c, a]);
}

#[test]
fn the_twenty_first_drawing_is_refused() {
    let (mut order, ids, mut counter) = opened(MOST_DRAWINGS);
    assert_eq!(order.len(), 20);
    let one_more = counter.next_id().unwrap();
    assert!(!order.add(one_more));
    assert_eq!(order.len(), 20);
    assert!(!order.contains(one_more));
    assert_eq!(order.front(), ids.last().copied());
    order.remove(ids[0]);
    assert!(order.add(one_more), "a closed drawing frees its place");
    assert_eq!(order.front(), Some(one_more));
}

#[test]
fn a_drawing_that_is_open_already_is_not_added_twice() {
    let (mut order, ids, _) = opened(2);
    assert!(!order.add(ids[0]));
    assert_eq!(order.ids(), ids.as_slice());
    assert_eq!(order.front(), Some(ids[1]), "the refusal does not bring it to the front");
}

#[test]
fn a_drawing_that_is_not_open_changes_nothing() {
    let (mut order, ids, mut counter) = opened(2);
    let gone = counter.next_id().unwrap();
    assert!(!order.bring_to_front(gone));
    assert!(!order.move_to(gone, 0));
    assert_eq!(order.remove(gone), Some(ids[1]));
    assert_eq!(order.ids(), ids.as_slice());
    assert_eq!(order.front(), Some(ids[1]));
}

/// The row and the stack hold the same drawings, each once, no more than the most, and the front is in the row.
fn check(order: &Order, seed: u64, turn: usize) {
    assert_eq!(order.row.len(), order.stack.len(), "seed {seed}, turn {turn}");
    assert!(order.row.len() <= MOST_DRAWINGS, "seed {seed}, turn {turn}");
    for id in &order.row {
        assert_eq!(order.row.iter().filter(|d| *d == id).count(), 1, "seed {seed}, turn {turn}");
        assert_eq!(order.stack.iter().filter(|d| *d == id).count(), 1, "seed {seed}, turn {turn}");
    }
    match order.front() {
        Some(front) => assert!(order.ids().contains(&front), "seed {seed}, turn {turn}"),
        None => assert!(order.ids().is_empty(), "seed {seed}, turn {turn}"),
    }
}

#[test]
fn random_steps_keep_the_row_and_the_stack_the_same_drawings_each_once() {
    let mut refused_for_room = 0_usize;
    for seed in 0..200_u64 {
        let mut rng = SplitMix(seed);
        let mut counter = Counter::default();
        let mut order = Order::default();
        let mut made: Vec<DrawingId> = Vec::new();
        for turn in 0..200 {
            // A drawing that is open or was closed, so that the steps meet ones that are gone too.
            let pick = made.get(rng.below(made.len())).copied();
            let front = order.front();
            // Adding is half of the steps, so that the row fills and refuses.
            match (rng.below(6), pick) {
                (0..=2, _) => {
                    let id = counter.next_id().unwrap();
                    made.push(id);
                    let room = order.len() < MOST_DRAWINGS;
                    assert_eq!(order.add(id), room, "seed {seed}, turn {turn}");
                    refused_for_room += usize::from(!room);
                    assert_eq!(order.front(), if room { Some(id) } else { front });
                }
                (3, Some(id)) => {
                    let below = order.stack.iter().rev().copied().find(|d| *d != id);
                    let expected = if front == Some(id) { below } else { front };
                    assert_eq!(order.remove(id), expected, "seed {seed}, turn {turn}");
                }
                (4, Some(id)) => {
                    let stack = order.stack.clone();
                    assert_eq!(order.move_to(id, rng.below(MOST_DRAWINGS + 5)), order.contains(id));
                    assert_eq!(order.stack, stack, "seed {seed}, turn {turn}");
                }
                (5, Some(id)) => {
                    let open = order.contains(id);
                    assert_eq!(order.bring_to_front(id), open);
                    assert_eq!(order.front(), if open { Some(id) } else { front });
                }
                _ => {}
            }
            check(&order, seed, turn);
        }
    }
    assert!(refused_for_room > 0, "no run filled the row");
}
