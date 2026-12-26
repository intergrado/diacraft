//! Opens an XPDL package, the Workflow Management Coalition's file of a process model, as a BPMN model is opened.
//!
//! The reader ([`diacraft_bpmn::xpdl`]) makes of a package the same plain lists as of a BPMN model, so the drawing is made by the BPMN front. Here is what differs: the names a file is taken
//! by and the words it is refused in. A package is read by its name, `.xpdl`, or, under the name `.xml`, by its root; DiaCraft writes no XPDL file.

use std::path::Path;

use diacraft_bpmn::ErrorKind;
use diacraft_doc::Document;

use super::{Refusal, Why};
use crate::HeldMemory;
use crate::Session;
use crate::drawiofile::Done;
use crate::error::Result;
use crate::import::Imported;
use crate::memory::Reservation;
use crate::said;

/// What the rest of a refusal begins with, after the file's name.
// The reader's words complete the sentence of a root that is not the standard's: "written in a version ...", or "not an XPDL file: ...". These mark the two as texts a
// person reads.
const _: &str = said!("{name} is written in a version of XPDL that DiaCraft does not read: {version}.");
const _: &str = said!("{name} is not an XPDL file: its root is not an XPDL Package element.");

/// Whether `name` is an XPDL file's.
pub(crate) fn is_named(name: &str) -> bool {
    has_extension(name, "xpdl")
}

/// Whether `bytes`, the file called `name`, are for this reader once every reader that knows its files by their content has passed on them: a file named `.xpdl`, or one named
/// `.xml` whose root is the `Package` of a version of XPDL. A ZIP package is left to the VSDX reader.
pub(crate) fn is_ours(name: &str, bytes: &[u8]) -> bool {
    !crate::import::is_package(bytes) && (is_named(name) || (has_extension(name, "xml") && diacraft_bpmn::xpdl::is_package(bytes)))
}

/// Reads `bytes`, the package at `path`, and makes its drawing the session's. Any refusal is an error in words, and the session is as it was.
pub(crate) fn open(s: &mut Session, cmd: &str, path: &str, bytes: Vec<u8>, reservation: &Reservation) -> Result<Done> {
    super::open_by(s, cmd, path, bytes, reservation, (read, said))
}

/// A package read with no session, for the command line's `export`: `Ok(None)` for a file that is no package by its name and root, which the caller gives to the next reader.
///
/// # Errors
/// The words of the refusal.
pub fn read_unattended(bytes: &[u8], name: &str) -> std::result::Result<Option<(Document, Imported)>, String> {
    super::super::read_unattended(|| is_ours(name, bytes), |room| read(bytes, name, room), said)
}

/// Whether `name` ends in `.` and `extension`, in any case.
fn has_extension(name: &str, extension: &str) -> bool {
    Path::new(name).extension().and_then(|end| end.to_str()).is_some_and(|end| end.eq_ignore_ascii_case(extension))
}

/// Reads `bytes`, the package called `name`, within `reserved` bytes for the file, what is read of it and the drawing.
fn read(bytes: &[u8], name: &str, reserved: u64) -> std::result::Result<(Document, Imported), Refusal> {
    super::read_by(diacraft_bpmn::xpdl::read, bytes, name, reserved)
}

/// What the person is told.
fn said(refusal: &Refusal, held: &HeldMemory, reads: u64) -> String {
    let Refusal { name, why } = refusal;
    let (kind, reason) = match why {
        Why::File(kind, reason) => (kind, reason),
        // The stencil the shapes come from is told as for a BPMN model.
        Why::Master(_) => return refusal.said(held, reads),
    };
    match kind {
        ErrorKind::NotXml => format!(said!("{name} is not an XPDL file DiaCraft can read: {why}."), name = name, why = reason),
        ErrorKind::DocumentType => {
            format!(said!("{name} holds a document type or an entity declaration, which DiaCraft never reads, so it was not opened."), name = name)
        }
        // The reader's words complete the sentence: "written in a version ...", or "not an XPDL file: ...".
        ErrorKind::NotAModel => format!("{name} is {reason}."),
        ErrorKind::OutOfMemory if held.total() > 0 => super::beside(reason, held, reads),
        ErrorKind::OutOfMemory | ErrorKind::TooLarge => {
            format!(said!("{name} is an XPDL file DiaCraft cannot open: {why}."), name = name, why = reason)
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/bpmnfile/xpdl/tests.rs"]
mod tests;
