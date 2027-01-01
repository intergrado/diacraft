//! What is wrong with a text that is to be the name of a resource.

use super::names::MAX_NAME_CHARS;

/// Why a text is no name of a resource.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NameFault {
    Empty,
    Long,
    /// It holds `;`, which parts the items of a list.
    Semicolon,
    /// It holds a line end, a tab or another control character.
    Control,
}

impl NameFault {
    /// The refusal of the name, as a person reads it.
    pub(crate) fn words(self) -> String {
        match self {
            NameFault::Empty => crate::said!("A resource needs a name.").to_owned(),
            NameFault::Long => {
                format!(crate::said!("The name of a resource has at most {MAX_NAME_CHARS} characters."), MAX_NAME_CHARS = MAX_NAME_CHARS)
            }
            NameFault::Semicolon => crate::said!("The name of a resource cannot hold a semicolon: it parts the names of a list.").to_owned(),
            NameFault::Control => crate::said!("The name of a resource cannot hold a line end, a tab or another control character.").to_owned(),
        }
    }
}
