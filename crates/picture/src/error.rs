//! Why a picture cannot be made or written.

use std::fmt;

/// Why a picture cannot be made or written. Its words are fit to show a person.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PictureError {
    /// The pixels, a size or a choice is refused, in words.
    Refused(String),
}

impl fmt::Display for PictureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PictureError::Refused(why) => f.write_str(why),
        }
    }
}

impl std::error::Error for PictureError {}
