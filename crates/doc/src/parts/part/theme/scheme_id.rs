//! A `vt:schemeID`: the number and the GUID that a theme part gives one of its components.

use std::ops::RangeInclusive;
use std::sync::Arc;

/// How the `schemeGUID` of every theme, colour set and scheme that DiaCraft makes begins.
const OURS: &str = "{D1AC4AF7-";

/// What another program writes in the place of every `schemeGUID` when it saves a drawing.
const ZEROS: &str = "{00000000-0000-0000-0000-000000000000}";

/// The numbers that DiaCraft gives its schemes, and has given in every version: the five themes, the 24 colour sets, and the twelve schemes of effects and connectors.
const GIVEN: [RangeInclusive<u32>; 3] = [1001..=1005, 1101..=1124, 1201..=1212];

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

    /// Whether the scheme is one of DiaCraft's own, by its GUID in either letter case, or by one of the numbers [`GIVEN`] where another program made the GUID all zeros: only there may the words of
    /// a shape take another colour than the lists give them.
    pub fn is_ours(&self) -> bool {
        let Some(guid) = self.scheme_guid.as_deref() else { return false };
        let is_made_here = guid.get(..OURS.len()).is_some_and(|head| head.eq_ignore_ascii_case(OURS));
        is_made_here || (guid == ZEROS && GIVEN.iter().any(|numbers| numbers.contains(&self.scheme_enum)))
    }
}
