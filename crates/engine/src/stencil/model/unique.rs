//! The `UniqueID` of a master DiaCraft makes (`docs/commands/shapes.md`, "Masters in the drawing").
//!
//! A built-in master's `BaseID` is its fixed identity, `{D1AC<series>-0000-4000-8000-<ordinal>}` ([`MasterSpec::guid`]): it names the master across
//! drawings, and a drawing that holds an unchanged copy is found again by it (`store/bring/same_master.rs`). The VSDX application keeps only
//! the first three groups of a `UniqueID` (it writes its own last two when it loads the file) and keeps `BaseID` as written (a tester's observation),
//! so masters alike in their first three groups are one master there. A `UniqueID` is therefore a version 4 GUID hashed from the master's identity
//! and what it holds (`unique_id_for`): the same in every drawing and file, and apart from every other master's in its first three groups.
//!
//! **The version digit says whether the master is as it was made** ([`is_as_made`]): 4 in every id made here, 8 in the one a person's change gives, 0 in those of the VSDX application.
//! An id a copy is given for a clash keeps the digit of the one it replaces ([`renewed`]).

use diacraft_doc::{Digest, Master};
use diacraft_sheetxml::model::{MemBlobs, encode_master_by_name, stamp_of_bytes};

use crate::stencil::MasterSpec;

/// The version digit of the `UniqueID`s made here for a master as it is.
const MADE: u8 = 4;

/// The version digit of the `UniqueID` a master gets when a person changes it (RFC 9562 leaves version 8 to ids that a program makes in its own way).
const CHANGED: u8 = 8;

impl MasterSpec {
    /// The `UniqueID` a drawing of US units gives this master, a hash of its identity and of what it holds: the same text in every drawing. A master with a US and a metric size has another in a metric
    /// drawing, for it holds another size.
    #[cfg(feature = "stencil-tables")]
    pub fn unique_id(&self) -> String {
        crate::stencil::build_master_in(self, 1, crate::stencil::Units::Us).unique_id.as_deref().map(str::to_owned).unwrap_or_default()
    }
}

/// The 64-bit finalizer of a hash (MurmurHash3's `fmix64`): every bit of the input reaches every bit of the output, so the 60 bits a `UniqueID` keeps from a stamp are as good as any 60.
pub(crate) fn mix64(mut x: u64) -> u64 {
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51_afd7_ed55_8ccd);
    x ^= x >> 33;
    x = x.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    x ^ (x >> 33)
}

/// The stamp of what `master` holds, as the sheet codec writes its part with the cells by name, taken at the `ID` 1 and with no `UniqueID` (neither says what the master holds): `None` if the codec refuses it,
/// which it does not for a master this catalogue builds (the identity alone then makes the `UniqueID`).
fn content_stamp(master: &Master) -> Option<u64> {
    let mut probe = master.clone();
    probe.id = 1;
    probe.unique_id = None;
    let tree = encode_master_by_name(&probe, &mut MemBlobs::new()).ok()?;
    let mut bytes = Vec::new();
    diacraft_container::xml::write_element(&mut bytes, &tree).ok()?;
    Some(stamp_of_bytes(&bytes).0)
}

/// The `UniqueID` of `master`, which is what `spec` builds: [`unique_id_for`] of the identity `spec` writes.
pub(crate) fn unique_id_of(spec: &MasterSpec, master: &Master) -> String {
    let (series, at) = spec.written_identity();
    unique_id_for(series, at, master)
}

/// The `UniqueID` of `master`, which has the identity `series` and `at` (a master DiaCraft makes without a [`MasterSpec`], as a line-end design's
/// is): a version 4 GUID ([`guid_text`]) of two mixed hashes of the identity and of the stamp of what the master holds ([`content_stamp`]). So the
/// same master has the same `UniqueID` in every drawing and file, a master another build made another way has another, and the first three groups, 60
/// bits of a mixed 64-bit hash, differ from every other master's: a test holds every master DiaCraft can make to it.
pub(crate) fn unique_id_for(series: u16, at: u16, master: &Master) -> String {
    let content = content_stamp(master).unwrap_or(0);
    let hashed = |domain: &str| Digest::new(domain).bytes(&series.to_le_bytes()).bytes(&at.to_le_bytes()).bytes(&content.to_le_bytes()).finish().0;
    guid_text(mix64(hashed("master-unique-id-1")), mix64(hashed("master-unique-id-2")))
}

/// A `UniqueID` for a copy of a master whose own the drawing cannot hold (`same_master::unique_id_for`): the `attempt`th one, a hash of the text it replaces, of the version of that text (of
/// version 4 where it is no GUID), so that a changed master stays a changed one and an unchanged one unchanged.
pub(crate) fn renewed(was: &str, attempt: u64) -> String {
    let was = was.trim();
    let hashed = |domain: &str| Digest::new(domain).text(was).bytes(&attempt.to_le_bytes()).finish().0;
    guid_of_version(version_of(was).unwrap_or(MADE), mix64(hashed("renewed-unique-id-1")), mix64(hashed("renewed-unique-id-2")))
}

/// The `UniqueID`s for `master`, which a person changed and which still has the one it had: the first that no other master of its document has in its first three groups is to be taken. Each is a hash
/// of the `BaseID`, of the `UniqueID` it had and of what the master holds now, so that a change, its undo and another change do not give two pictures one id.
pub(crate) fn changed_ids(master: &Master) -> impl Iterator<Item = String> {
    let text = |text: Option<&str>| text.map(|text| text.trim().to_ascii_uppercase()).unwrap_or_default();
    let (base, was) = (text(master.raw.get("BaseID")), text(master.unique_id.as_deref()));
    let content = content_stamp(master).unwrap_or(0).to_le_bytes();
    (0_u64..).map(move |attempt| {
        let hashed = |domain: &str| Digest::new(domain).text(&base).text(&was).bytes(&content).bytes(&attempt.to_le_bytes()).finish().0;
        guid_of_version(CHANGED, mix64(hashed("changed-unique-id-1")), mix64(hashed("changed-unique-id-2")))
    })
}

/// Where the third group of `text` begins, for a GUID: five groups of 8, 4, 4, 4 and 12 hexadecimal digits, in braces or not. `None` for any other text.
fn third_group(text: &str) -> Option<usize> {
    let bare = text.strip_prefix('{').and_then(|rest| rest.strip_suffix('}')).unwrap_or(text);
    let formed =
        bare.len() == 36 && bare.bytes().enumerate().all(|(at, b)| if matches!(at, 8 | 13 | 18 | 23) { b == b'-' } else { b.is_ascii_hexdigit() });
    formed.then(|| usize::from(bare.len() < text.len()).saturating_add(14))
}

/// The version digit of a GUID, the first of its third group.
fn version_of(text: &str) -> Option<u8> {
    let text = text.trim();
    let digit = char::from(*text.as_bytes().get(third_group(text)?)?).to_digit(16)?;
    u8::try_from(digit).ok()
}

/// Whether a master with this `UniqueID` counts as one that nobody changed: it has none, or one of version 4.
pub(crate) fn is_as_made(unique_id: Option<&str>) -> bool {
    unique_id.is_none_or(|text| version_of(text) == Some(MADE))
}

/// Whether `base` is a `BaseID` as the built-in stencils' masters have it: `{D1AC<series>-<variant>-4000-8000-<ordinal>}`.
pub(crate) fn is_built_in_form(base: &str) -> bool {
    let base = base.trim();
    third_group(base) == Some(15) && base.get(1..5).is_some_and(|series| series.eq_ignore_ascii_case("D1AC")) && base.get(15..24) == Some("4000-8000")
}

/// The first three groups of a GUID text: all the VSDX application keeps of a `UniqueID`, so what tells two masters apart there. A text that is no GUID is whole.
fn prefix(text: &str) -> &str {
    let text = text.trim();
    third_group(text).and_then(|at| text.get(..at.saturating_add(4))).unwrap_or(text)
}

/// [`prefix`] in capitals, as a key.
pub(crate) fn prefix_key(text: &str) -> String {
    prefix(text).to_ascii_uppercase()
}

/// Whether two `UniqueID`s have the same first three groups, in any letter case.
pub(crate) fn same_prefix(a: &str, b: &str) -> bool {
    prefix(a).eq_ignore_ascii_case(prefix(b))
}

/// A GUID of the version 4 form from 124 bits ([`guid_groups`]). Upper-case digits, braces, as the other GUIDs DiaCraft writes.
pub(crate) fn guid_text(hi: u64, lo: u64) -> String {
    guid_of_version(MADE, hi, lo)
}

/// [`guid_text`] of another version, a digit from 0 to 15.
fn guid_of_version(version: u8, hi: u64, lo: u64) -> String {
    let [a, b, c, d, e] = guid_groups(hi, lo);
    let c = (c & 0x0FFF) | (u64::from(version & 0xF) << 12);
    format!("{{{a:08X}-{b:04X}-{c:04X}-{d:04X}-{e:012X}}}")
}

/// The numbers of the five groups [`guid_text`] writes from `hi` and `lo`, in their order: `hi` makes the first two groups and the third (after its version digit 4, which takes the place of
/// `hi`'s lowest four bits), `lo` the rest (the fourth group's variant, 8 to B, takes the place of `lo`'s two highest bits).
fn guid_groups(hi: u64, lo: u64) -> [u64; 5] {
    [hi >> 32, (hi >> 16) & 0xFFFF, 0x4000 | ((hi & 0xFFFF) >> 4), 0x8000 | ((lo >> 48) & 0x3FFF), lo & 0xFFFF_FFFF_FFFF]
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/model/unique/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/stencil/model/unique/kani_proofs.rs"]
mod kani_proofs;
