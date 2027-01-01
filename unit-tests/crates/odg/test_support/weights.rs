//! What a save weighs a drawing, the report of its read and the frame of a read in parts at: the bytes of memory that it takes them to hold.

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

/// The bytes of memory that the second read of a file in parts takes `frame` and the `report` of the first to hold.
#[must_use]
pub fn held_by_a_frame(frame: &crate::ReadFrame, report: &crate::ReadReport) -> u64 {
    crate::figures::held_by_a_frame(frame, report)
}
