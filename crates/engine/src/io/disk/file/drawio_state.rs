//! What a drawing whose own file is a draw.io file keeps beside the path. No byte of the file is kept.

use super::DrawioImage;

/// What a drawing whose own file is a draw.io file keeps beside the path: the form it was written in, which `file.save` writes again. **No byte of the file is kept** (NP10): each
/// save writes it whole from the model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrawioState {
    /// The compressed form (W-R4).
    pub compressed: bool,
    /// The picture the file is inside, when it is one (W-R14).
    pub image: Option<DrawioImage>,
}
