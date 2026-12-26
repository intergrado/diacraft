//! The part of the clipboard a key asks for.

/// What a key asks of the clipboard.
#[derive(Clone, Copy)]
pub(super) enum Asked {
    Copy,
    Cut,
    Paste,
}
