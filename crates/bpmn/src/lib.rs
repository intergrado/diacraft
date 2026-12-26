//! DiaCraft's reader of process models, BPMN 2.0 and XPDL 1.0 to 2.2, and its writer of BPMN 2.0.
//!
//! [`read`] reads a BPMN file and [`xpdl::read`] an XPDL file into a [`Drawing`]: one page for each of its diagrams, or one page of the whole model when it has none, with the pools, shapes
//! and connectors each shows and what the file says of them, in plain values. [`write()`] makes a BPMN file from the plain values of [`write::model`]. The crate knows nothing of
//! DiaCraft's document, which the engine makes from what is read and reads for what is written, and runs, opens and fetches nothing a file names.
//!
//! **Files are hostile.** Every limit is a number in [`limits`], a file past one is refused in words that name it, and what cannot be kept is counted in [`Notes`]. The tree is no deeper
//! than its limit, which bounds what recurses, and a reference is followed one step.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

pub mod model;
pub mod notes;
pub mod schema;
pub mod write;
pub mod xpdl;

mod bpsim;
mod drawn;
mod error;
mod geometry;
mod kept;
mod limits;
mod names;
mod rank;
mod raw;
mod read;
mod resolve;
mod several;
mod text;

pub use bpsim::{Named, Simulation};
pub use error::{Error, ErrorKind};
pub use limits::{
    KEEP_LIMITS, KeepLimits, MAX_COORDINATE, MAX_FILE_BYTES, MAX_LANES, MAX_LINKS, MAX_NODES, MAX_PAGES, MAX_POOLS, MAX_ROWS_EACH,
    MAX_SUB_PROCESS_DEPTH, MAX_TEXT_CHARS, MAX_WAYPOINTS_EACH,
};
pub use model::Drawing;
pub use names::is_foreign_element;
pub use notes::{CASES_KEPT, Noted, Notes};
pub use write::write;

use bpsim::{Found, Search, is_simulation};
use diacraft_container::Work;
use diacraft_container::text::line_of;
use diacraft_container::xml::{El, XmlError, XmlLimits, parse_measured, parse_size};
use kept::Kept;
use limits::{ITEM_BYTES, MAX_ATTRIBUTE_BYTES, MAX_XML_DEPTH, MAX_XML_ITEMS};
use names::{Space, Survey};

/// Reads a file. `allowance` is how many bytes the file and what is kept of it may hold together.
///
/// # Errors
/// A refusal in words: the file is no XML, holds a document type, is no BPMN model or passes a limit.
pub fn read(bytes: &[u8], allowance: usize) -> Result<Drawing, Error> {
    let (root, left) = measured_tree(bytes, allowance)?;
    let mut survey = Survey::default();
    survey.names.enter(&root);
    if survey.names.space(&root) != Space::Model || !root.is("definitions") {
        return Err(Error::new(ErrorKind::NotAModel, "its root is not a BPMN definitions element"));
    }
    survey.names.leave(&root);
    survey.walk(&root)?;
    let simulation = if survey.foreign.iter().any(|uri| is_simulation(uri)) { Search::of(&root) } else { Found::default() };
    let kept = Kept::new(&root, left, survey.has_settings, simulation);
    drawn::pages(resolve::Model::resolve(read::Reader::read(&root, kept)?))
}

/// The XML of a file, within the limits every file is read in.
fn tree(bytes: &[u8], allowance: usize) -> Result<El, Error> {
    measured_tree(bytes, allowance).map(|(root, _)| root)
}

/// The XML of a file, and how many bytes of `allowance` the file, its tree and what is read of that leave.
fn measured_tree(bytes: &[u8], allowance: usize) -> Result<(El, usize), Error> {
    if bytes.len() > MAX_FILE_BYTES {
        return Err(Error::too_large(format!("the file is too large: a model may hold {MAX_FILE_BYTES} bytes")));
    }
    // The text of a model is UTF-8. The XML reader takes UTF-16 too, which it has to make a copy of.
    if parse_size(bytes).copy_bytes > 0 {
        return Err(Error::new(ErrorKind::NotXml, "the file is not in UTF-8"));
    }
    // The tree holds the characters of the file once more, and the lists what they keep of them.
    let left = allowance.saturating_sub(bytes.len().saturating_mul(3));
    let room = left / ITEM_BYTES;
    let limits = XmlLimits { max_depth: MAX_XML_DEPTH, max_nodes: room.min(MAX_XML_ITEMS), max_attr_bytes: MAX_ATTRIBUTE_BYTES };
    let (root, items) = parse_measured(bytes, &limits, &mut Work::default()).map_err(|error| refusal(error, bytes, room))?;
    Ok((root, left.saturating_sub(items.saturating_mul(ITEM_BYTES))))
}

/// What the XML reader's refusal is to a person. `room` is how many items the memory left has room for.
fn refusal(error: XmlError, bytes: &[u8], room: usize) -> Error {
    match error {
        XmlError::Malformed { offset, message } => {
            let words: String = message.chars().flat_map(char::escape_debug).take(200).collect();
            Error { kind: ErrorKind::NotXml, line: Some(line_of(bytes, offset)), words }
        }
        XmlError::EntityRefused { .. } => Error::new(ErrorKind::DocumentType, "it holds a document type or an entity declaration"),
        XmlError::TooManyNodes { .. } if room < MAX_XML_ITEMS => Error::new(ErrorKind::OutOfMemory, "the model needs more memory than is left"),
        XmlError::TooManyNodes { .. } => Error::too_large(format!("the file has more than {MAX_XML_ITEMS} items of XML")),
        XmlError::TooDeep { .. } => Error::too_large(format!("its elements are nested more than {MAX_XML_DEPTH} levels deep")),
        XmlError::AttributeTooLarge { .. } => Error::too_large(format!("an attribute holds more than {MAX_ATTRIBUTE_BYTES} bytes")),
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/bpmn/src/lib/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/bpmn/src/lib/kani_proofs.rs"]
mod kani_proofs;
