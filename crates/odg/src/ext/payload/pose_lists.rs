//! The lists of an element's data that say its pose, for a decode of those alone.

use super::names;
use crate::error::OdgError;
use crate::read::Reader;

/// The lists of `pairs` that say a flip, `FlipX` or `FlipY` as a cell or as gone, or with `turn` an `Angle`, copied for a decode of those alone. Every element that asks walks each list for the
/// words and copies the ones that hold one, so both are charged first.
pub(crate) fn pose_lists(r: &mut Reader<'_>, pairs: &[(String, String)], turn: bool) -> Result<Vec<(String, String)>, OdgError> {
    let lists = || pairs.iter().filter(|(local, _)| local == names::CELLS || local == names::GONE);
    r.take_model_bytes(lists().map(|(_, value)| value.len()).sum())?;
    let says = || lists().filter(|(_, value)| value.contains("Flip") || (turn && value.contains("Angle")));
    r.take_bytes(says().map(|(local, value)| local.len() + value.len()).sum())?;
    Ok(says().cloned().collect())
}
