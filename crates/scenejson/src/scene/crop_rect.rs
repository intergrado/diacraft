//! The part of a picture's natural pixels that an element's `crop` names.

use super::inner::number;
use super::last_keys::LastKeys;

/// The keys of a `crop` object that are read.
pub(super) const KEYS: &[&str] = &["x", "y", "width", "height", "naturalWidth", "naturalHeight"];

/// A crop: its corner and size, and the natural size of the picture they are pixels of.
#[derive(Debug, Clone, Copy)]
pub(crate) struct CropRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub natural_width: f64,
    pub natural_height: f64,
}

impl CropRect {
    /// The crop that the last values of a `crop` object name, when they name the whole of it in finite numbers.
    pub(super) fn of(last: &LastKeys, raw: &[u8]) -> Option<CropRect> {
        let finite = |key| number(last, raw, key).filter(|n| n.is_finite());
        Some(CropRect {
            x: finite("x")?,
            y: finite("y")?,
            width: finite("width")?,
            height: finite("height")?,
            natural_width: finite("naturalWidth")?,
            natural_height: finite("naturalHeight")?,
        })
    }
}
