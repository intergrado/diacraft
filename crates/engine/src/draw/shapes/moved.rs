//! What a move a person asks for did.

use crate::draw::guard_hold::Guarded;
use crate::draw::move_lock::Held;

/// What a move a person asks for did ([`move_shapes_held`](super::move_shapes_held)): the shapes named that moved, those their locks held, and
/// the cells a `GUARD` kept.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct ShapesMoved {
    pub moved: Vec<u32>,
    /// The cells of the move that a `GUARD` keeps, of the shapes named and of those that follow them.
    pub guarded: Guarded,
    /// The shapes named that their `LockMoveX` or `LockMoveY` held on an axis the move asked for (`move_lock.rs`).
    pub locked: Vec<Held>,
}
