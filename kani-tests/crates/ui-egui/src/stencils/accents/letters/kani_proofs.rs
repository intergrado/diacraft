//! Kani proofs of whether a line of a figure runs through the room of a mark's letters (`crosses`): four quotients of floats, so the places lie on a grid, where every law is exact.
//!
//! Places are whole numbers from -8 to 7. A tile's room and lines are the same up to a move and a scale, and a test beside `crosses` goes over every piece and room of a smaller grid with a law of
//! its own.

use super::crosses;
use crate::edit::geom::P;

/// A whole number from -8 to 7.
fn any_step() -> f64 {
    f64::from((kani::any::<u8>() & 15) as i8 - 8)
}

fn any_place() -> P {
    (any_step(), any_step())
}

/// A room of any size, none among them.
fn any_room() -> (P, P) {
    let (lo, hi) = (any_place(), any_place());
    kani::assume(lo.0 <= hi.0 && lo.1 <= hi.1);
    (lo, hi)
}

/// Whether `p` is in `room` or on its edge.
fn is_in(p: P, (lo, hi): (P, P)) -> bool {
    lo.0 <= p.0 && p.0 <= hi.0 && lo.1 <= p.1 && p.1 <= hi.1
}

/// A piece that begins or ends in a room meets it.
#[kani::proof]
#[kani::unwind(5)]
fn a_piece_with_an_end_in_the_room_crosses_it() {
    let (a, b, room) = (any_place(), any_place(), any_room());
    kani::assume(is_in(a, room) || is_in(b, room));
    assert!(crosses(a, b, room));
    kani::cover!(is_in(a, room) & !is_in(b, room), "a piece that leaves the room");
    kani::cover!(!is_in(a, room) & is_in(b, room), "a piece that comes into it");
}

/// A piece that lies whole on one side of a room does not meet it.
#[kani::proof]
#[kani::unwind(5)]
fn a_piece_on_one_side_of_the_room_does_not_cross_it() {
    let (a, b, (lo, hi)) = (any_place(), any_place(), any_room());
    let beside = |a: f64, b: f64, lo: f64, hi: f64| (a < lo && b < lo) || (a > hi && b > hi);
    kani::assume(beside(a.0, b.0, lo.0, hi.0) || beside(a.1, b.1, lo.1, hi.1));
    assert!(!crosses(a, b, (lo, hi)));
    kani::cover!((a.0 == b.0) & (a.1 != b.1), "a piece that runs along the room");
    kani::cover!((a.0 == b.0) & (a.1 == b.1), "a piece of no length");
}
