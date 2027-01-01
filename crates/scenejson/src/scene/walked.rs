//! What the walk of one element finds before it is read.

use super::{inner::Inner, last_keys::LastKeys};

/// What the walk of one element finds before it is read.
pub(super) struct Walked {
    /// Which of x, y, width and height the file wrote (`null` counts as left out).
    pub written: [bool; 4],
    pub inner: Inner,
    /// The places of the last value of each key of the element that is read.
    pub last: LastKeys,
    /// How many items of its `boundElements` name no element.
    pub unnamed: u64,
    /// Whether a key is written twice, in the element or in what it holds.
    pub repeated: bool,
}
