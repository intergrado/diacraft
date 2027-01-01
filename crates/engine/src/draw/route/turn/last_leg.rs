//! Where the middle leg of a line between two ends that face each other stands, and how long that leaves its last leg (item 3).

use super::{Stand, Turning};
use crate::draw::route::{Dir, Lengths, Turn, ZlegEnd, run_of};

impl Turning {
    /// Where the middle leg of a line stands that leaves by `u` and runs `length` to its end: a whole turn from the end `near` where the line has room for that, and else as much as it has room for.
    /// `None` half way, with no such end. `stand` is where the two shapes stand, given for a line with an end on no point, which may keep its turn before its end ([`Turning::keeps_its_turn`]).
    pub(in crate::draw::route) fn turn(&self, u: Dir, length: f64, near: Option<ZlegEnd>, stand: Option<Stand>, lengths: &Lengths) -> Option<Turn> {
        let (near, whole) = (near?, lengths.standoff(u));
        if !lengths.has_room(u, length) && stand.is_some_and(|stand| self.keeps_its_turn(stand, length, whole)) {
            return Some(Turn { distance: whole, near: ZlegEnd::End });
        }
        Some(Turn { distance: lengths.turn(u, length), near })
    }

    /// How long the last leg is of the line that the routing style draws between two whole shapes with its middle leg across their gap: it leaves by `u` and runs `length` to its end, and the shapes
    /// stand as `stand` says.
    pub(in crate::draw) fn last_leg(&self, u: Dir, length: f64, stand: Stand, lengths: &Lengths) -> f64 {
        match self.turn(u, length, self.near(run_of(u), stand, true), Some(stand), lengths) {
            None => length / 2.0,
            Some(Turn { distance, near: ZlegEnd::End }) => distance,
            Some(Turn { distance, near: ZlegEnd::Begin }) => length - distance,
        }
    }
}

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/engine/src/draw/route/turn/last_leg/kani_proofs.rs"]
mod kani_proofs;
