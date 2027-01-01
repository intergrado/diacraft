//! The part of the clipboard a key asks for.

/// What a key asks of the clipboard.
#[derive(Clone, Copy)]
pub(super) enum Asked {
    Copy,
    Cut,
    Paste,
    /// A paste of the plain words into the open text (`shift_paste.rs`).
    PastePlain,
}
