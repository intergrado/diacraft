//! The declaration of DiaCraft's prefix in a part that uses it and lacks it ([`crate::read::values::names::own_prefix`]).

use std::borrow::Cow;

use diacraft_container::Work;
use diacraft_container::xml::XmlLimits;
use diacraft_container::xml_scan::{ScanError, scan_tags, tag_attributes};

use crate::ext::names::{PREFIX, URN};
use crate::write::WriteError;

/// The bytes of a part with DiaCraft's prefix declared on its root, after what the root's start tag holds. A part whose root has the declaration, or that no splice can be made in (one in UTF-16), is given
/// back as it is. The memory for it is asked for first: an error and not an abort when it is not had.
pub(crate) fn declared(part: Cow<'_, [u8]>) -> Result<Cow<'_, [u8]>, WriteError> {
    let Some(at) = place(&part) else { return Ok(part) };
    let declaration = format!(" xmlns:{PREFIX}=\"{URN}\"");
    let mut bytes = Vec::new();
    let wanted = part.len().saturating_add(declaration.len());
    bytes.try_reserve_exact(wanted).map_err(|_| WriteError::Limit { what: "memory for a part", max: wanted as u64 })?;
    let (before, after) = part.split_at(at);
    bytes.extend_from_slice(before);
    bytes.extend_from_slice(declaration.as_bytes());
    bytes.extend_from_slice(after);
    Ok(Cow::Owned(bytes))
}

/// Where the declaration goes: the end of the attributes of the root's start tag, the first tag of the part. `None` when the root has the declaration, or there is no such tag.
fn place(part: &[u8]) -> Option<usize> {
    let first = scan_tags(part, &XmlLimits::default(), &mut Work::default(), |tag| Err((tag.start, tag.end)));
    let Err(ScanError::Visit((start, end))) = first else { return None };
    let mut attrs = Vec::new();
    let at = tag_attributes(part, start, end, &mut attrs)?.attrs_end;
    let name = format!("xmlns:{PREFIX}");
    let has = attrs.iter().any(|attr| part.get(attr.name.0..attr.name.1) == Some(name.as_bytes()));
    (!has).then_some(at)
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/splice/package/parts/own_prefix/tests.rs"]
mod tests;
