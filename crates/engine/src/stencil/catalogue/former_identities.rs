//! The identities that the releases 0.2.8 and 0.3.0 wrote for built-in masters and that no master writes now. A shape on a
//! page whose master holds one is still known for what it is and does: its wall, its fields, its timeline, its label, its menu and its handles
//! ([`known_master`](crate::stencil::known_master)). A drop, a paste and the catalogue's lookups do not read them, so a drop adds the master of today beside
//! the old one, and a save leaves the old one as it is.
//!
//! The identities are in `former_identities.tsv`, one to a line, and nowhere else. A test holds every identity of the two releases against the masters and this
//! table, and prints the line to add for one that neither has.

use std::collections::HashMap;
use std::sync::LazyLock;

use crate::stencil::packed;

/// The table: an identity, a tab and the id of its master; a line that begins with `#` says what the table is.
static TABLE: LazyLock<String> = LazyLock::new(|| packed::table(PACK));

/// `former_identities.tsv`, deflated by `build.rs`.
static PACK: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/former-identities.bin"));

/// The two places of the marker of a milestone: the figure of the earlier releases has its marker in one of them and holds no row for the choice.
const MARKER_PLACES: &[&str] = &["AutomaticMilestonePosition", "MiddleMilestonePosition"];

/// The menu row of a dimension that hides its extension lines: the figure of the earlier releases reads no such row.
const EXTENSION_LINES: &[&str] = &["ExtensionLines"];

/// The menu rows of a poly-line: the figure of the earlier releases reads no cell that they write.
const POLY_ROWS: &[&str] = &["Row_1", "Row_2", "Row_3", "Row_4", "Row_5", "Row_6", "Row_7"];

/// The menu rows that the figure of a master follows and its figure of 0.2.8 and 0.3.0 does not, by the id of the master: that figure holds the rows and reads nothing they write.
const NOT_FOLLOWED: [(&str, &[&str]); 28] = [
    ("arrows.multi-line", POLY_ROWS),
    ("arrows.multi-arrow", POLY_ROWS),
    ("arrows.multi-line-2d", POLY_ROWS),
    ("bpmn.text-annotation", &["OrientTop", "OrientBottom", "OrientLeft", "OrientRight", "OrientAuto", "ResizeWithText"]),
    ("uml-sequence.lifeline", &["Row_1", "Row_2"]),
    ("uml-sequence.actor-lifeline", &["Row_1", "Row_2"]),
    ("timeline.line-milestone", MARKER_PLACES),
    ("timeline.diamond-milestone", MARKER_PLACES),
    ("timeline.pin-milestone", MARKER_PLACES),
    ("timeline.2-triangle-milestone", MARKER_PLACES),
    ("timeline.x-milestone", MARKER_PLACES),
    ("timeline.triangle-milestone", MARKER_PLACES),
    ("timeline.square-milestone", MARKER_PLACES),
    ("timeline.circle-milestone", MARKER_PLACES),
    ("timeline.synchronized-milestone", MARKER_PLACES),
    ("timeline.cylindrical-milestone", MARKER_PLACES),
    ("dimensioning-engineering.horizontal", EXTENSION_LINES),
    ("dimensioning-engineering.vertical", EXTENSION_LINES),
    ("dimensioning-engineering.horizontal-outside", EXTENSION_LINES),
    ("dimensioning-engineering.vertical-outside", EXTENSION_LINES),
    ("dimensioning-engineering.aligned-even", EXTENSION_LINES),
    ("dimensioning-engineering.aligned-uneven", EXTENSION_LINES),
    ("dimensioning-engineering.aligned-out-even", EXTENSION_LINES),
    ("dimensioning-engineering.aligned-out-uneven", EXTENSION_LINES),
    ("dimensioning-engineering.angle-center", EXTENSION_LINES),
    ("dimensioning-engineering.angle-even", EXTENSION_LINES),
    ("dimensioning-engineering.angle-uneven", EXTENSION_LINES),
    ("dimensioning-engineering.angle-outside", EXTENSION_LINES),
];

/// The lines of the table, in its order: each identity and the id of the master that wrote it.
pub(crate) fn rows() -> impl Iterator<Item = (&'static str, &'static str)> {
    TABLE.lines().filter(|line| !line.starts_with('#')).filter_map(|line| line.split_once('\t'))
}

/// The id of the master that wrote the identity `guid` (in capitals) in 0.2.8 or 0.3.0 and writes another now; `None` for any other text.
pub(in crate::stencil) fn master_of(guid: &str) -> Option<&'static str> {
    static MASTERS: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(|| rows().collect());
    crate::test_support::former_identities::declared(guid).or_else(|| MASTERS.get(guid).copied())
}

/// Whether the figure that 0.2.8 and 0.3.0 gave the master `master` follows what the row `row` of its menu writes. Where it does not, the row has no effect on a shape of a former identity.
pub(crate) fn follows(master: &str, row: &str) -> bool {
    !NOT_FOLLOWED.iter().any(|(id, rows)| *id == master && rows.iter().any(|not| not.eq_ignore_ascii_case(row)))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/catalogue/former_identities/tests.rs"]
mod tests;
