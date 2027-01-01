//! What a flat drawing's root says it is: the media type on `office:mimetype`, sorted.

use crate::package::{DRAWING_MEDIA_TYPE, TEMPLATE_MEDIA_TYPE};
use crate::{OtherKind, Variant};

/// What a flat drawing's root says it is: the media type on `office:mimetype`, sorted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Claim {
    /// The drawing media type.
    Drawing,
    /// The drawing template's.
    Template,
    /// The media type of another kind of ODF document (a text, a spreadsheet, a presentation...): refused.
    Other(String),
    /// No `office:mimetype`: read as a drawing, with the warning, which says that the file names no kind of document.
    Absent,
    /// Another value, such as `…graphics-flat-xml`: read as a drawing, with the warning, which says that DiaCraft does not know the kind.
    Unrecognised,
}

impl Claim {
    /// The claim of `media`.
    pub(crate) fn of(media: Option<&str>) -> Claim {
        match media {
            None => Claim::Absent,
            Some(DRAWING_MEDIA_TYPE) => Claim::Drawing,
            Some(TEMPLATE_MEDIA_TYPE) => Claim::Template,
            Some(other) if OtherKind::of_media_type(other).is_some() => Claim::Other(other.to_owned()),
            Some(_) => Claim::Unrecognised,
        }
    }

    /// The variant [`crate::sniff`] gives: a drawing or a template by what it says, a drawing for what says nothing it knows, and none for another
    /// kind of document.
    pub(crate) fn variant(&self) -> Option<Variant> {
        match self {
            Claim::Drawing | Claim::Absent | Claim::Unrecognised => Some(Variant::Drawing),
            Claim::Template => Some(Variant::Template),
            Claim::Other(_) => None,
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/package/flat/claim/tests.rs"]
mod tests;
