//! Why the data cannot be read or changed.

use super::{MAX_DATA_BYTES, MAX_KEY_BYTES, MAX_QUICK_PER_STENCIL, MAX_QUICK_STENCILS};

/// Why the data cannot be read or changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    /// The drawing's data says something this build cannot read: it is left as it is.
    Unreadable,
    /// A group for one more stencil than the data holds.
    TooManyStencils,
    /// More Quick Shapes in one stencil than it holds.
    TooMany,
    /// The drawing's extension data is of a version this build does not change.
    NotKept,
    /// A stencil's or a master's key the data cannot hold (empty, past [`MAX_KEY_BYTES`], or with a control character).
    BadKey,
    /// What would be written would not read back the same (past [`MAX_DATA_BYTES`], say).
    Unwritable,
}

impl Problem {
    /// The refusal, in words.
    pub fn words(self) -> String {
        match self {
            Problem::Unreadable => {
                crate::said!("this drawing holds Quick Shapes data that this build cannot read (it is kept as it is), so its Quick Shapes cannot be changed").to_owned()
            }
            Problem::TooManyStencils => format!(
                // i18n: A word with a dot, such as stencil.list, is the name of a command and stays as it is.
                crate::said!("the drawing holds the Quick Shapes of {most} stencils, which is the most: reset one with stencil.reset first"),
                most = &MAX_QUICK_STENCILS
            ),
            Problem::TooMany => format!(
                // i18n: A word with a dot, such as stencil.list, is the name of a command and stays as it is.
                crate::said!("a stencil holds at most {most} Quick Shapes: remove one with stencil.remove_quick first"),
                most = &MAX_QUICK_PER_STENCIL
            ),
            Problem::NotKept => {
                crate::said!("this drawing holds extension data of a version this build does not change (it is kept as it is), so its Quick Shapes cannot be kept in it")
                    .to_owned()
            }
            Problem::BadKey => format!(
                // i18n: A key is a name that the data of the drawing is looked up by.
                crate::said!("the drawing's Quick Shapes data names a stencil and a master by a key of 1 to {most} bytes with no control character, and this one has none such"),
                most = &MAX_KEY_BYTES
            ),
            Problem::Unwritable => format!(
                crate::said!("the Quick Shapes would take more than the {most} KiB of data a drawing holds, or would not read back as they are, so they are not changed"),
                most = MAX_DATA_BYTES / 1024
            ),
        }
    }
}
