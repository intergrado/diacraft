//! What of a metafile picture waits to be made into pixels.

use std::sync::Arc;

use diacraft_metafile as mf;

use super::shading::Shade;

/// What waits to be made into pixels.
pub(super) enum Waiting {
    Image(Pending),
    /// The shading of a path gradient.
    Shade(Shade),
}

/// An image not yet decoded: where its items find it, what it is, and how big its header says it is.
pub(super) struct Pending {
    pub(super) stub: Arc<Vec<u8>>,
    pub(super) image: mf::Image,
    pub(super) size: (u32, u32),
}

impl Waiting {
    pub(super) fn pixels(&self) -> u64 {
        let (width, height) = match self {
            Waiting::Image(p) => p.size,
            Waiting::Shade(s) => s.size,
        };
        u64::from(width).saturating_mul(u64::from(height))
    }

    /// The work of making it, in pixels decoded.
    pub(super) fn effort(&self) -> u64 {
        match self {
            Waiting::Image(_) => self.pixels(),
            Waiting::Shade(s) => s.effort(),
        }
    }

    /// The bytes it keeps until it is made.
    pub(super) fn held(&self) -> u64 {
        match self {
            Waiting::Image(Pending { image: mf::Image::Rgba { data, .. } | mf::Image::Encoded(data), .. }) => data.len() as u64,
            Waiting::Shade(_) => 0,
        }
    }
}
