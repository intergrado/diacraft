//! What a save weighs a drawing and the report of its read at: the bytes of memory that it takes them to hold.

use diacraft_doc::Document;

/// The bytes of memory that a save takes `doc` to hold.
#[must_use]
pub fn held_bytes(doc: &Document) -> u64 {
    crate::figures::held_bytes(doc)
}

/// The bytes of memory that a save takes `report` to hold.
#[must_use]
pub fn held_by_a_report(report: &crate::ReadReport) -> u64 {
    crate::figures::held_by_a_report(report)
}
