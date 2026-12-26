//! A `vt:schemeID`: the number and the GUID that a theme part gives one of its components.

use std::sync::Arc;

/// How the `schemeGUID` of every theme, colour set and scheme that DiaCraft makes begins.
const OURS: &str = "{D1AC4AF7-";

/// A `vt:schemeID`: `schemeEnum` is the index a cell selects the component by; 65535 means the colour scheme comes from
/// the master whose `UniqueID` is `schemeGUID`, and for every other number `schemeGUID` selects nothing (it is kept as the file had it).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchemeId {
    pub scheme_enum: u32,
    pub scheme_guid: Option<Arc<str>>,
}

impl SchemeId {
    /// The identity of the scheme that DiaCraft makes under the number `scheme_enum`.
    pub fn ours(scheme_enum: u32) -> SchemeId {
        SchemeId { scheme_enum, scheme_guid: Some(Arc::from(format!("{OURS}0000-4000-8000-{scheme_enum:012X}}}"))) }
    }

    /// Whether the scheme is one of DiaCraft's own, by its GUID in either letter case: only there may the words of a shape take another colour than the lists give them.
    pub fn is_ours(&self) -> bool {
        self.scheme_guid.as_deref().and_then(|guid| guid.get(..OURS.len())).is_some_and(|head| head.eq_ignore_ascii_case(OURS))
    }
}
