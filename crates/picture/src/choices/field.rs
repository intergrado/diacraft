//! The choices a dialog can change.

/// The choice a dialog has just changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    /// Color format.
    ColorFormat,
    /// Color reduction.
    Reduction,
    /// Data compression.
    Compression,
    /// Data format: interlaced or not.
    Interlace,
    /// JPG's operation.
    Operation,
    /// JPG's quality.
    Quality,
}
