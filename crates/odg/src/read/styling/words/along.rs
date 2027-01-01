//! Where the block of words that run down stands along its columns.

/// Where the block of words that run down stands along its columns: at the top, where they start, in the middle or at the bottom.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Along {
    Top,
    Middle,
    Bottom,
}
