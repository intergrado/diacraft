//! The whole reads that a save makes, each counted in its work: of the file it is spliced into, and of a file it made.

use diacraft_doc::Document;

use crate::limits::Limits;
use crate::read::read_unscaled_partial;
use crate::read::scope::{Choose, read_scoped};
use crate::write::WriteWork;
use crate::{OdgError, ReadReport, ReadWork};

/// Reads the file a save is spliced into, and counts the read ([`WriteWork::old_reads`]) and the shapes it built, those of a read that was refused among them.
pub(in crate::write) fn read_old(bytes: &[u8], limits: &Limits, work: &mut WriteWork) -> Result<(Document, ReadReport), OdgError> {
    let (read, report) = read_unscaled_partial(bytes, limits);
    count_old(&report.work, work);
    read.map(|doc| (doc, report))
}

/// [`read_old`] that makes of each shape at the top level of a page what `choose` says ([`crate::read::scope`]).
pub(in crate::write) fn read_old_by(
    bytes: &[u8],
    limits: &Limits,
    choose: Choose<'_>,
    work: &mut WriteWork,
) -> Result<(Document, ReadReport), OdgError> {
    let (read, report, _) = read_scoped(bytes, limits, choose);
    count_old(&report.work, work);
    read.map(|doc| (doc, report))
}

/// Reads a file the save made, and counts the read as [`count_made`] does. The report is given whether or not the file was read.
pub(in crate::write) fn read_made(bytes: &[u8], limits: &Limits, work: &mut WriteWork) -> (Result<Document, OdgError>, ReadReport) {
    let (read, report) = read_unscaled_partial(bytes, limits);
    count_made(&report.work, read.is_ok(), work);
    (read, report)
}

/// [`read_made`] that makes of each shape at the top level of a page what `choose` says.
pub(in crate::write) fn read_made_by(
    bytes: &[u8],
    limits: &Limits,
    choose: Choose<'_>,
    work: &mut WriteWork,
) -> (Result<Document, OdgError>, ReadReport) {
    let (read, report, _) = read_scoped(bytes, limits, choose);
    count_made(&report.work, read.is_ok(), work);
    (read, report)
}

/// Counts a whole read of a file the save made that cost `read` ([`WriteWork::whole_reads_made`]), and the shapes it built. One that came to its `end` says that the file reads.
pub(in crate::write) fn count_made(read: &ReadWork, end: bool, work: &mut WriteWork) {
    if end {
        work.items_of_made = Some(read.items);
    }
    work.whole_reads_made = work.whole_reads_made.saturating_add(1);
    work.shapes_from_made = work.shapes_from_made.saturating_add(read.shapes_built);
}

/// Counts a read of the file that a save goes into, which cost `read`.
fn count_old(read: &ReadWork, work: &mut WriteWork) {
    work.old_reads = work.old_reads.saturating_add(1);
    work.shapes_from_the_file = work.shapes_from_the_file.saturating_add(read.shapes_built);
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/save/counted_read/tests.rs"]
mod tests;
