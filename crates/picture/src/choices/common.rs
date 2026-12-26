//! The choices every raster file type shares.

use crate::Rotation;

/// The choices every raster file type shares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Common {
    /// The colour under the drawing.
    pub background: [u8; 3],
    /// The colour made see-through, if the box is checked.
    pub transparent_color: Option<[u8; 3]>,
    /// The turn.
    pub rotation: Rotation,
    /// Mirrored left to right.
    pub flip_horizontal: bool,
    /// Mirrored top to bottom.
    pub flip_vertical: bool,
}

impl Common {
    /// The turns a dialog lists.
    pub fn rotations() -> &'static [Rotation] {
        &[Rotation::None, Rotation::Left, Rotation::Right]
    }
}

impl Default for Common {
    fn default() -> Self {
        Self { background: [255; 3], transparent_color: None, rotation: Rotation::None, flip_horizontal: false, flip_vertical: false }
    }
}
