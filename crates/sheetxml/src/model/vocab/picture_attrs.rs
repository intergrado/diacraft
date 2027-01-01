//! The attributes of a `picture` and of the `stand-in` that may follow it.

use super::{AttrDef, Kind, at, required, text};

/// The attributes of a `picture`.
pub(super) const PICTURE_ATTRS: &[AttrDef] =
    &[text(at::PART, Some(""), "the picture part's name"), text(at::TYPE, Some(""), "its content type"), required(at::BLOB, Kind::Blob, "its bytes")];

/// The attributes of a `stand-in`.
pub(super) const STAND_IN_ATTRS: &[AttrDef] = &[text(at::PART, Some(""), "the PNG part's name"), required(at::BLOB, Kind::Blob, "the PNG's bytes")];
