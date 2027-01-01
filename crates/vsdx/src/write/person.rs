//! What a person is told of a refused VSDX save: the words for each kind of cause.
//!
//! All words a person can get stand here, each marked with [`said!`] so that it has a row of the words to translate, but for the two refusals whose own words say what to do
//! ([`WriteError::MacroProject`](crate::WriteError::MacroProject) and [`WriteError::UnreadData`](crate::WriteError::UnreadData)). The technical sentence stays in the error, for the log
//! and for tests. **A Save As of a drawing opened from a VSDX file to a VSDX type is a save into that file again**, so where a cause lies in the file
//! the words name a `.diacraft` file.

use diacraft_doc::said;
use diacraft_opc::OpcError;

use crate::{ErrorKind, LimitKind, VsdxError};

/// Declares [`Say`] and the list of all its kinds, so that no kind is left out of the list.
macro_rules! every_kind {
    ($($kind:ident,)*) => {
        /// The kind of a refusal's cause, as a person meets it.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Say {
            $($kind,)*
        }

        impl Say {
            /// Every kind.
            pub const ALL: &'static [Say] = &[$(Say::$kind,)*];
        }
    };
}

/// The technical sentence of a save that cannot give each of the masters that share one part a part of its own.
const SHARED_MASTERS: &str = "the masters of this file share one part, and each would need its own";

/// The technical sentence of a save of groups nested deeper than the XML of a drawing file can hold.
pub(crate) const NESTED_GROUPS: &str = "groups lie inside each other deeper than the XML of a drawing file can hold (the reader takes no such file)";

every_kind! {
    SharedMaster,
    SharedPage,
    Missing,
    Cell,
    Picture,
    Theme,
    Character,
    Room,
    Memory,
    Carried,
    Original,
    Nested,
    Own,
}

impl Say {
    /// The words a person gets. They follow "the drawing could not be saved: " and end with no full stop.
    pub const fn words(self) -> &'static str {
        match self {
            Say::SharedMaster => {
                said!("two masters of this file share one drawing, and one of them was changed. Use Save As to save the drawing as a .diacraft file")
            }
            Say::SharedPage => {
                said!("two pages of this file share one drawing, and one of them was changed. Use Save As to save the drawing as a .diacraft file")
            }
            Say::Missing => said!("the file lacks the page or the master that was changed. Use Save As to save the drawing as a .diacraft file"),
            Say::Cell => {
                said!("a change to a shape, a page or a style cannot be written into this file. Use Save As to save the drawing as a .diacraft file")
            }
            Say::Picture => said!("a picture was changed that cannot be written into this file. Use Save As to save the drawing as a .diacraft file"),
            Say::Theme => said!("the drawing's theme is damaged. Apply a theme again"),
            Say::Character => said!("a text or a name holds a control character. Type it again without it"),
            Say::Room => said!("the drawing is larger than a VSDX file can take. Use Save As to save the drawing as a .diacraft file"),
            Say::Memory => {
                said!("there is not enough memory left to save the drawing. Close a drawing or a program and save again")
            }
            Say::Carried => said!("the drawing holds data of another file type that a VSDX file cannot take. Save it as a .diacraft file to keep it"),
            Say::Original => said!("the file this drawing was opened from cannot be read again. Use Save As to save the drawing as a .diacraft file"),
            Say::Nested => {
                said!(
                    "groups lie inside each other too many times for a VSDX file. Ungroup some of them, or use Save As to save the drawing as a .diacraft file"
                )
            }
            Say::Own => said!(
                "DiaCraft could not match the drawing with its file. This is a fault in DiaCraft, please report it. Use Save As to save the drawing as a .diacraft file"
            ),
        }
    }

    /// The kind of the technical sentence of a change that is not written, `None` for a sentence with no kind here (a test holds that none of the sources' has that).
    pub(crate) fn of_change(what: &str) -> Option<Say> {
        Some(match what {
            "an edit to a page whose part another page shares" => Say::SharedPage,
            "an edit to a page whose part is not in the file" | "an edit to a master whose part is not in the file" => Say::Missing,
            "a theme part that is not a well-formed XML part with the root a:theme" => Say::Theme,
            "the data of the other format that this drawing carries cannot be written into the file" => Say::Carried,
            "a change to the picture of a shape" => Say::Picture,
            "a change to the unknown elements of a sheet"
            | "a change to the unknown elements of a section"
            | "a change to the unknown elements of a row"
            | "a change to the unknown elements of a shape"
            | "a change to the unknown elements of a page row"
            | "a change to the unknown elements of a master row"
            | "a change to the unknown elements of a style"
            | "a part that lacks the sheet the model was read from"
            | "a shape that lacks the members the model was read from"
            | "a change to Data1, Data2 or Data3 of a shape"
            | "a change to the icon of a master"
            | "a picture new to a page the file already has (save the drawing as a .diacraft drawing, which holds it; a new .vsdx drawing does too)"
            | "an embedded object that came back while the file has another object of its name (save the drawing as a .diacraft drawing, which holds both)" => {
                Say::Cell
            }
            _ => return None,
        })
    }

    /// The kind of a passed cap: the masters' own, else the size of the drawing or the memory to hold it.
    pub(crate) fn of_limit(what: &str) -> Say {
        match what {
            SHARED_MASTERS => Say::SharedMaster,
            NESTED_GROUPS => Say::Nested,
            "the parts to patch do not fit in memory" => Say::Memory,
            _ => Say::Room,
        }
    }

    /// The kind of a refusal of the archive: its size or memory, else a fault of DiaCraft's own, which made it.
    pub(crate) fn of_package(e: &diacraft_opc::WriteError) -> Say {
        match e {
            diacraft_opc::WriteError::OutOfMemory => Say::Memory,
            diacraft_opc::WriteError::TooLarge | diacraft_opc::WriteError::TooMany => Say::Room,
            diacraft_opc::WriteError::BadContentTypes(inner) if inner.kind() == ErrorKind::TooBig => Say::Room,
            _ => Say::Own,
        }
    }

    /// The kind of a refusal to read the opened file again: its size or memory, else the file itself.
    pub(crate) fn of_original(e: &VsdxError) -> Say {
        match e {
            VsdxError::Limit { kind: LimitKind::Memory, .. } | VsdxError::Package(OpcError::OutOfMemory { .. }) => Say::Memory,
            other if other.kind() == ErrorKind::TooBig => Say::Room,
            _ => Say::Original,
        }
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/vsdx/src/write/person/tests.rs"]
mod tests;
