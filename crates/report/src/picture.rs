//! A picture, held as a slot the writer asks to have filled: a report holds no pixels.

use crate::error::Error;
use crate::run::Run;

/// A picture of a report. The writer asks its caller for the picture of `slot` when it reaches it, so only one is in memory at a time.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    /// The number the writer asks the caller to fill.
    pub slot: u32,
    /// What the picture shows, for a screen reader and for a writer that shows no picture.
    pub alt: String,
    /// The text under the picture; empty for none.
    pub caption: Vec<Run>,
    /// The width in inches, finite and above 0.
    pub width: f64,
    /// The height in inches, finite and above 0.
    pub height: f64,
    /// Whether the picture asks for a page turned on its side.
    pub wide: bool,
}

impl Picture {
    /// Refuses a size that is not finite and above 0.
    pub(crate) fn check(&self) -> Result<(), Error> {
        let sized = |length: f64| length.is_finite() && length > 0.0;
        if sized(self.width) && sized(self.height) { Ok(()) } else { Err(Error::PictureSize) }
    }

    /// The bytes of text of the picture: its alternative text and its caption.
    pub(crate) fn text_bytes(&self) -> usize {
        self.caption.iter().fold(self.alt.len(), |sum, run| sum.saturating_add(run.bytes()))
    }
}
