use super::*;
use crate::state::drawings::id::Counter;

/// An order with three drawings, opened one after the other.
fn three() -> (Order, DrawingId, DrawingId, DrawingId) {
    let mut counter = Counter::default();
    let (a, b, c) = (counter.next_id().unwrap(), counter.next_id().unwrap(), counter.next_id().unwrap());
    let mut order = Order::default();
    assert!(order.add(a) && order.add(b) && order.add(c));
    (order, a, b, c)
}

fn tab(drawing: DrawingId, view: ViewId) -> Tab {
    Tab { drawing, view }
}

#[test]
fn windows_of_one_drawing_stand_together_after_a_move() {
    let (mut order, a, b, c) = three();
    // Opened by turns, as a person does.
    let windows = [tab(a, 1), tab(b, 2), tab(a, 3), tab(c, 4), tab(b, 5)];
    assert_eq!(tabs(&order, &windows), [tab(a, 1), tab(a, 3), tab(b, 2), tab(b, 5), tab(c, 4)]);
    assert!(order.move_to(c, 0));
    assert_eq!(tabs(&order, &windows), [tab(c, 4), tab(a, 1), tab(a, 3), tab(b, 2), tab(b, 5)]);
}

#[test]
fn windows_of_a_drawing_that_is_not_in_the_row_are_left_out() {
    let (mut order, a, b, c) = three();
    order.remove(b);
    assert_eq!(tabs(&order, &[tab(a, 1), tab(b, 2), tab(c, 3)]), [tab(a, 1), tab(c, 3)]);
    assert!(tabs(&Order::default(), &[tab(a, 1)]).is_empty());
}

#[test]
fn stepping_goes_round_the_row_both_ways_and_is_back_after_as_many_steps_as_tabs() {
    let (_, a, b, _) = three();
    for count in [1_usize, 2, 9] {
        let row: Vec<Tab> = (0..count).map(|at| tab(if at < 4 { a } else { b }, u32::try_from(at + 1).unwrap())).collect();
        for forward in [true, false] {
            let mut at = row[0];
            for turn in 1..=count {
                at = step(&row, at, forward).unwrap();
                let place = if forward { turn % count } else { (count - turn) % count };
                assert_eq!(at, row[place], "{count} tabs, {turn} steps, forward {forward}");
            }
            assert_eq!(at, row[0], "back at the start after {count} steps");
        }
    }
}

#[test]
fn a_step_from_a_tab_that_is_not_in_the_row_goes_nowhere() {
    let (_, a, b, _) = three();
    assert_eq!(step(&[], tab(a, 1), true), None);
    assert_eq!(step(&[tab(a, 1), tab(a, 2)], tab(b, 1), false), None);
}

#[test]
fn the_last_window_closes_the_drawing_and_any_other_closes_the_window() {
    assert_eq!(close_step(1), Close::Drawing);
    assert_eq!(close_step(2), Close::Window);
    assert_eq!(close_step(8), Close::Window);
    assert_eq!(close_step(0), Close::Drawing, "a drawing with no window left has nothing else to close");
}
