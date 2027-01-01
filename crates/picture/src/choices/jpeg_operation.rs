//! The operations of a JPG.

/// How a JPG's scans are written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JpegOperation {
    /// One scan.
    Baseline,
    /// Several scans, each adding detail.
    Progressive,
}
