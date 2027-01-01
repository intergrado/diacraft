//! Which of the things of a drawing that keep one id has it.

use std::cmp::Ordering;

use super::{Key, first_holder};

fn any_key() -> Key {
    let (page, shape): (u32, u32) = (kani::any(), kani::any());
    match kani::any::<u8>() % 9 {
        0 => Key::Definitions,
        1 => Key::Collaboration(page),
        2 => Key::Diagram(page),
        3 => Key::PageProcess(page),
        4 => Key::PoolProcess { page, shape },
        5 => Key::Shape { page, shape },
        6 => Key::Leader { page, shape },
        7 => Key::Resource(page),
        _ => Key::OtherResource(page),
    }
}

/// Any three things: they stand in one order whichever is asked first, and two that are not the same never stand alike, so that one id has one holder.
#[kani::proof]
fn of_things_with_one_id_one_is_the_first() {
    let (one, other, third) = (any_key(), any_key(), any_key());
    let order = first_holder(one, other);
    assert!((order == Ordering::Equal) == (one == other));
    assert!(first_holder(other, one) == order.reverse());
    if order.is_lt() && first_holder(other, third).is_lt() {
        assert!(first_holder(one, third).is_lt());
    }
    kani::cover!(order.is_lt() && first_holder(other, third).is_lt(), "three in a row");
}

/// Any two shapes: the one on the page with the lower ID is first, and of one page the one with the lower ID.
#[kani::proof]
fn the_shape_with_the_lowest_ids_is_the_first() {
    let (page, shape, other_page, other_shape): (u32, u32, u32, u32) = (kani::any(), kani::any(), kani::any(), kani::any());
    let order = first_holder(Key::Shape { page, shape }, Key::Shape { page: other_page, shape: other_shape });
    assert!(order.is_lt() == (page < other_page || (page == other_page && shape < other_shape)));
    kani::cover!(order.is_lt() && shape > other_shape, "a page before another");
}
