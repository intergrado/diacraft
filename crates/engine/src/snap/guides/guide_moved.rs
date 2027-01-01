//! What a move of guides did.

use crate::draw::guard_hold::Guarded;
use crate::draw::move_lock::Held;

/// What a move of a guide, or of several, did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuideMoved {
    /// Whether a cell was written.
    pub moved: bool,
    /// The guides whose move locks held an axis that was asked for.
    pub locked: Vec<Held>,
    /// The cells of the guides' pins that a `GUARD` kept.
    pub guarded: Guarded,
}
