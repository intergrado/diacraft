//! The choices of GIF Output Options.

use super::refuse_unless_offered;
use crate::{PictureError, Reduction};

/// The choices of a GIF.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GifChoices {
    /// Written in four passes.
    pub interlace: bool,
    /// How the colours are made fewer.
    pub reduction: Reduction,
}

impl GifChoices {
    /// The colour reductions a dialog lists.
    pub fn reductions() -> &'static [Reduction] {
        &[Reduction::None, Reduction::Adaptive, Reduction::Diffusion, Reduction::Halftone]
    }

    pub(super) fn check(self) -> Result<(), PictureError> {
        refuse_unless_offered(Self::reductions(), &self.reduction, "GIF does not offer this color reduction")
    }
}

impl Default for GifChoices {
    fn default() -> Self {
        Self { interlace: true, reduction: Reduction::Adaptive }
    }
}
