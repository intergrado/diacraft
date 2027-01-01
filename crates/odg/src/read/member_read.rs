//! The read of a file just made for the places of the members of its groups, and for the formatting of the words that DiaCraft's data holds rows of.
//!
//! **The read lets go of each shape once it has what the writer asked for of it**: the writer holds its own drawing, and a second one beside it is what a save has the least room for. An outline of each
//! shape stays ([`parts`](super::parts)), so the read is a whole one, that spends what an open of the file spends and is refused where that is.

mod asked;
mod outputs;
mod words_output;

use super::elements::shapes::MemberOutput;
use super::parts::Taking;
use super::scope::Scoped;
use super::{MemberSelection, Reader};
use crate::limits::Limits;
use crate::{OdgError, ReadWork};
pub(in crate::read) use asked::Asked;
pub(crate) use outputs::Outputs;
pub(crate) use words_output::WordsOutput;

/// Measure selected native outputs after all markup edits, using the normal reader's coordinates and limits: the places of the members `wanted`, and the formatting of the words of the shapes `worded`.
/// Gives, beside the outputs or the refusal, what the read cost: all that an open of the file takes, the glue its formulas make among it, and the outputs.
pub(crate) fn member_outputs(
    bytes: &[u8],
    limits: &Limits,
    wanted: MemberSelection,
    worded: &MemberSelection,
) -> (Result<Outputs, OdgError>, ReadWork) {
    let mut r = Reader::new(limits);
    r.member_outputs = Some((wanted, Vec::new()));
    r.scope = Scoped::in_parts(Taking::asking(Asked::of(worded)));
    let result = r.read_drawing(bytes).and_then(|mut doc| {
        r.derive_glue(&mut doc)?;
        doc.check_limits().map_err(OdgError::Model)
    });
    let places: Vec<MemberOutput> = r.member_outputs.take().map(|(_, places)| places).unwrap_or_default();
    let words = r.scope.taking().take().map(|taking| taking.into_words()).unwrap_or_default();
    (result.map(|()| Outputs { places, words }), r.report.work)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/read/member_read/tests.rs"]
mod tests;
