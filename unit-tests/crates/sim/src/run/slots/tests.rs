use std::mem::size_of;

use super::{Place, Slot, Slots};
use crate::run::scope::Scope;
use crate::run::token::Token;

#[test]
fn a_free_place_is_used_again_and_the_old_turn_is_over() {
    let mut slots = Slots::default();
    let (a, b) = (slots.put('a').unwrap(), slots.put('b').unwrap());
    let first = slots.turn(a).unwrap();
    assert_eq!((slots.take(a), slots.take(a), slots.get(a), slots.turn(a)), (Some('a'), None, None, None));
    assert_eq!(slots.put('c'), Some(a));
    assert_ne!(slots.turn(a), Some(first));
    assert_eq!((slots.get(a), slots.get(b)), (Some(&'c'), Some(&'b')));
    assert_eq!(slots.each().collect::<String>(), "cb");
}

/// The item stays, and what was made for its last turn is over.
#[test]
fn a_new_turn_ends_the_last_one() {
    let mut slots = Slots::default();
    let place = slots.put('a').unwrap();
    let first = slots.turn(place).unwrap();
    slots.renew(place);
    assert_ne!(slots.turn(place), Some(first));
    *slots.get_mut(place).unwrap() = 'b';
    assert_eq!(slots.get(place), Some(&'b'));
}

/// A run at its limits holds a million of each in under 256 MB, beside its queue and its joins.
#[test]
fn a_token_takes_56_bytes_and_an_instance_40() {
    assert!(size_of::<Slot<Token>>() <= 56, "{}", size_of::<Slot<Token>>());
    assert!(size_of::<Slot<Scope>>() <= 40, "{}", size_of::<Slot<Scope>>());
    assert_eq!(size_of::<Option<Place>>(), 4);
}
