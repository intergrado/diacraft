//! Opens and pastes Mermaid flowcharts, sequence diagrams and class diagrams as drawings of shapes and glued connectors.
//!
//! The reader ([`diacraft_mermaid`]) says what the text holds. A flowchart becomes a drawing here: each node an instance of a built-in master or a shape of its own outline (`figures`,
//! `nodes`), each link a connector glued to its two shapes (`links`), the whole laid out by Re-Layout Page. A sequence diagram is drawn by its own plan (`sequence`), and a class
//! diagram as UML classes joined by the class stencil's lines (`class`). What could not be kept is told on the card (`words`).
//!
//! An opened flowchart is a new drawing, as a draw.io file's is: the session keeps no file and no bytes, and the drawing opens clean with nothing to undo. A file is read as Mermaid when its
//! name ends in `.mmd` or `.mermaid` and no other reader has claimed its bytes. A paste makes the same drawing, whose page it then copies from (`external/mermaid.rs`). A page is written
//! back as a flowchart by `write`.
//! An opened diagram is a new drawing, as a draw.io file's is: the session keeps no file and no bytes, and the drawing opens clean with nothing to undo. A file is read as Mermaid when its
//! name ends in `.mmd` or `.mermaid` and no other reader has claimed its bytes. A paste makes the same drawing, whose page it then copies from (`external/mermaid.rs`). DiaCraft writes no
//! Mermaid.

mod class;
mod figures;
mod links;
mod look;
mod nodes;
mod sequence;
pub(crate) mod words;
pub(crate) mod write;

use std::path::Path;
use std::sync::Arc;

use diacraft_doc::{Connects, Document};
use diacraft_layout::Direction as Flow;
use diacraft_mermaid::notes::class as note_class;
use diacraft_mermaid::{Direction, ErrorKind, Flowchart, Kind};

use crate::draw::relayout::STRAIGHT_BENDS_AT_LANES;
use crate::draw::{Problem, alt_text, page_mut};
use crate::drawiofile::Done;
use crate::error::{ImportRefusal, OpenProblem, Result, cannot_import};
use crate::graphpage::arrange::{Arranged, Drawn, Flowing, MARGIN, RankLines, lay_out, to_margins, within, work_out};
use crate::graphpage::instances::{Instances, Unmade};
use crate::graphpage::{Meter, NoMemory, blank};
use crate::import::Imported;
use crate::memory::Reservation;
use crate::said;
use crate::{HeldMemory, Session};

/// The extensions of a Mermaid file's name.
const EXTENSIONS: [&str; 2] = ["mmd", "mermaid"];

/// The longest the drawing's name is, in characters.
const NAME_CHARS: usize = 128;

/// The longest the file's name is, in characters, in a refusal.
const SHOWN_CHARS: usize = 64;

/// The space between two nodes of a rank, and between two ranks, in inches: Mermaid's 50 pixels.
const GAP: f64 = 50.0 / 96.0;

/// The connectors: right-angle ways with their bends curved.
const LINES: RankLines = RankLines::Curved;

/// What is said of a drawing there is no memory for.
const NO_MEMORY: &str = said!("the drawing needs more memory than is left");

/// Why a text is refused.
#[derive(Debug)]
pub(crate) enum Refusal {
    /// The text itself.
    Text(diacraft_mermaid::Error),
    NoMemory,
    /// A master the shapes come from could not be had.
    Master(Problem),
    /// Any of these for a sequence diagram, so that the words speak of one.
    Sequence(Box<Refusal>),
    /// Any of these for a class diagram.
    Class(Box<Refusal>),
}

impl Refusal {
    /// The kind of trouble for a read made beside what `held` says: a refusal for memory when something is held is that there is not enough beside it.
    fn problem(&self, held: &HeldMemory) -> OpenProblem {
        match self {
            Refusal::Text(error) => match error.kind {
                ErrorKind::NotText | ErrorKind::OtherDiagram(_) | ErrorKind::NotADiagram => OpenProblem::NotAPackage,
                ErrorKind::Syntax | ErrorKind::Unwritable => OpenProblem::Damaged,
                ErrorKind::TooLarge => OpenProblem::TooBig,
            },
            Refusal::NoMemory if held.total() > 0 => OpenProblem::OutOfMemory,
            Refusal::NoMemory => OpenProblem::TooBig,
            Refusal::Master(_) => OpenProblem::Unreadable,
            Refusal::Sequence(refusal) | Refusal::Class(refusal) => refusal.problem(held),
        }
    }

    /// Why the file is not taken, for a read made beside what `held` says: `None` where the words are not the reader's of the diagram.
    fn refusal(&self, held: &HeldMemory) -> Option<ImportRefusal> {
        match self {
            Refusal::Text(error) => match error.kind {
                ErrorKind::Syntax | ErrorKind::Unwritable => Some(ImportRefusal::Damaged),
                ErrorKind::NotText | ErrorKind::OtherDiagram(_) | ErrorKind::NotADiagram | ErrorKind::TooLarge => Some(ImportRefusal::Refused),
            },
            Refusal::NoMemory => (held.total() == 0).then_some(ImportRefusal::Refused),
            Refusal::Master(_) => None,
            Refusal::Sequence(refusal) | Refusal::Class(refusal) => refusal.refusal(held),
        }
    }

    /// What the person who opens the file called `name` is told.
    fn said(&self, name: &str, held: &HeldMemory, reads: u64) -> String {
        let name = Path::new(name).file_name().and_then(|name| name.to_str()).unwrap_or_default();
        let name = crate::shown(name, SHOWN_CHARS);
        self.said_as("flowchart", &name, held, reads)
    }

    /// [`Refusal::said`] of the file shown as `name`, a diagram of the type `diagram` says.
    fn said_as(&self, diagram: &str, name: &str, held: &HeldMemory, reads: u64) -> String {
        match self {
            Refusal::Text(error) => unread(diagram, name, error),
            Refusal::NoMemory if held.total() > 0 => crate::nativefile::open::memory_beside("mermaid_out_of_memory", NO_MEMORY, held, reads),
            Refusal::NoMemory => cannot_read(diagram, name, NO_MEMORY),
            Refusal::Master(problem) => format!(said!("{name} was not opened. {why}"), name = name, why = problem.message),
            Refusal::Sequence(refusal) => refusal.said_as("sequence diagram", name, held, reads),
            Refusal::Class(refusal) => refusal.said_as("class diagram", name, held, reads),
        }
    }

    /// What the person who pastes the text is told.
    pub(crate) fn said_of_a_paste(&self) -> String {
        self.said_of_a_paste_as("flowchart")
    }

    fn said_of_a_paste_as(&self, diagram: &str) -> String {
        let why = match self {
            Refusal::Text(error) => error.to_string(),
            Refusal::NoMemory => NO_MEMORY.to_owned(),
            Refusal::Master(problem) => problem.message.clone(),
            Refusal::Sequence(refusal) => return refusal.said_of_a_paste_as("sequence diagram"),
            Refusal::Class(refusal) => return refusal.said_of_a_paste_as("class diagram"),
        };
        format!(
            // i18n: diagram = flowchart | sequence diagram | class diagram
            said!("The pasted text is a Mermaid {diagram} DiaCraft cannot read ({why}), so nothing was pasted."),
            diagram = diagram,
            why = why
        )
    }
}

impl From<Unmade> for Refusal {
    fn from(unmade: Unmade) -> Refusal {
        match unmade {
            Unmade::NoMemory => Refusal::NoMemory,
            Unmade::Master(problem) => Refusal::Master(problem),
        }
    }
}

/// What is said of a text that is not read, a diagram of the type `diagram` says.
fn unread(diagram: &str, name: &str, error: &diacraft_mermaid::Error) -> String {
    match &error.kind {
        ErrorKind::OtherDiagram(word) => format!(
            said!("{name} is a Mermaid {word} diagram. DiaCraft opens Mermaid flowcharts, sequence diagrams and class diagrams."),
            name = name,
            word = crate::shown(word, SHOWN_CHARS)
        ),
        ErrorKind::NotText => format!(
            // i18n: diagram = flowchart | sequence diagram | class diagram
            said!("{name} is not a Mermaid {diagram}: {why}."),
            name = name,
            diagram = diagram,
            why = error.words
        ),
        ErrorKind::NotADiagram => format!(said!("{name} is not a Mermaid diagram: {why}."), name = name, why = error.words),
        ErrorKind::Syntax | ErrorKind::TooLarge | ErrorKind::Unwritable => cannot_read(diagram, name, &error.to_string()),
    }
}

/// That the diagram of the file called `name` cannot be read, for the reason `why`.
fn cannot_read(diagram: &str, name: &str, why: &str) -> String {
    format!(
        // i18n: diagram = flowchart | sequence diagram | class diagram
        said!("{name} is a Mermaid {diagram} DiaCraft cannot read: {why}."),
        name = name,
        diagram = diagram,
        why = why
    )
}

/// Whether `name` is a Mermaid file's.
pub fn is_named(name: &str) -> bool {
    Path::new(name).extension().and_then(|end| end.to_str()).is_some_and(is_extension)
}

/// Whether `extension` is a Mermaid file's, in any case.
pub(crate) fn is_extension(extension: &str) -> bool {
    EXTENSIONS.iter().any(|known| extension.eq_ignore_ascii_case(known))
}

/// Whether `bytes`, the file called `name`, are for this reader once every reader that knows its files by their bytes has passed on them. A package is left to the VSDX reader.
pub(crate) fn is_ours(name: &str, bytes: &[u8]) -> bool {
    is_named(name) && !crate::import::is_package(bytes)
}

/// The type of diagram the header of `bytes` names: a flowchart for any other, whose reader says what the text is.
pub(crate) fn kind(bytes: &[u8]) -> Kind {
    std::str::from_utf8(bytes).ok().and_then(diacraft_mermaid::header_kind).unwrap_or(Kind::Flowchart)
}

/// Reads `bytes`, the file called `name`, within `reserved` bytes for the file, what is read of it and the drawing.
pub(crate) fn read(bytes: &[u8], name: &str, reserved: u64) -> std::result::Result<(Document, Imported), Refusal> {
    let file_name = Path::new(name).file_name().and_then(|name| name.to_str()).unwrap_or_default();
    let room = reserved.saturating_sub(u64::try_from(bytes.len()).unwrap_or(u64::MAX));
    let (mut doc, imported) = match kind(bytes) {
        Kind::Sequence => sequence_drawing(bytes, file_name, room).map_err(|refusal| Refusal::Sequence(Box::new(refusal)))?,
        Kind::Class => class_drawing(bytes, file_name, room).map_err(|refusal| Refusal::Class(Box::new(refusal)))?,
        Kind::Flowchart => drawing(diacraft_mermaid::read(bytes).map_err(Refusal::Text)?, file_name, room)?,
    };
    let stem = Path::new(file_name).file_stem().and_then(|stem| stem.to_str()).unwrap_or_default();
    if !stem.is_empty() {
        doc.title = Arc::from(crate::shown(stem, NAME_CHARS));
    }
    Ok((doc, imported))
}

/// The drawing of the sequence diagram `bytes` hold.
fn sequence_drawing(bytes: &[u8], file_name: &str, room: u64) -> std::result::Result<(Document, Imported), Refusal> {
    let diagram = diacraft_mermaid::read_sequence(bytes).map_err(Refusal::Text)?;
    Ok(sequence::drawing(diagram, file_name, room)?)
}

/// The drawing of the class diagram `bytes` hold.
fn class_drawing(bytes: &[u8], file_name: &str, room: u64) -> std::result::Result<(Document, Imported), Refusal> {
    let diagram = diacraft_mermaid::read_class(bytes).map_err(Refusal::Text)?;
    Ok(class::drawing(diagram, file_name, room)?)
}

/// The drawing of `chart`.
fn drawing(mut chart: Flowchart, file_name: &str, room: u64) -> std::result::Result<(Document, Imported), Unmade> {
    let mut notes = std::mem::take(&mut chart.notes);
    let looks = look::Looks::of(&chart.styles, &mut notes);
    let mut doc = blank(chart.nodes.is_empty())?;
    let page = doc.pages.get(0).map(|page| page.id).ok_or(NoMemory)?;
    describe(&mut doc, page, chart.title.as_deref(), chart.description.as_deref())?;
    let mut meter = Meter { left: room };
    let mut given = Instances::of(&doc, page)?;
    let mut nodes = nodes::make(&mut doc, page, &chart, &looks, &mut given, &mut meter)?;
    let links = links::make(&chart, &looks, &mut nodes, &mut given, &mut meter)?;
    let flowing = Flowing { direction: flow(chart.direction), gaps: (GAP, GAP), lines: LINES, straight_bends: STRAIGHT_BENDS_AT_LANES };
    drop(chart);
    let held = page_mut(&mut doc, page).ok_or(NoMemory)?;
    nodes.shapes.into_iter().chain(links.shapes.into_iter().map(Arc::new)).for_each(|shape| held.push_shape(shape));
    held.connects = Connects::from_vec(links.glue);
    crate::draw::give_letter_languages(&mut doc, |_, _| true);
    let arranged = arrange(&mut doc, page, &flowing, &links.drawn, room)?;
    let mut imported = Imported::of_notes(file_name, &notes, arranged.refused.as_deref().map(|why| (note_class::LAYOUT_REFUSED, why)));
    imported.left_unrouted = arranged.left_unrouted;
    Ok((doc, imported))
}

/// Gives the page the accessible title and description of a diagram as its alt text.
fn describe(doc: &mut Document, page: u32, title: Option<&str>, description: Option<&str>) -> std::result::Result<(), Unmade> {
    if title.is_some() || description.is_some() {
        let at = alt_text::locate(doc, &alt_text::Target::Page(page)).map_err(Unmade::Master)?;
        alt_text::apply(doc, &at, title, description).map_err(Unmade::Master)?;
    }
    Ok(())
}

/// The way the ranks of a chart of `direction` follow each other.
fn flow(direction: Direction) -> Flow {
    match direction {
        Direction::TopToBottom => Flow::TopToBottom,
        Direction::BottomToTop => Flow::BottomToTop,
        Direction::LeftToRight => Flow::LeftToRight,
        Direction::RightToLeft => Flow::RightToLeft,
    }
}

/// Works every value of `page` out and lays it out, within `room` bytes for the drawing and the work. A page with nothing on it stays as it is.
fn arrange(doc: &mut Document, page: u32, flowing: &Flowing, drawn: &Drawn, room: u64) -> std::result::Result<Arranged, NoMemory> {
    if doc.page(page).is_none_or(|page| page.shapes.is_empty()) {
        return Ok(Arranged::default());
    }
    within(doc, room, |doc| {
        // The fit that follows the layout carries so many shapes and no more: a page past that stands at its margins from the start.
        to_margins(doc, page, drawn, MARGIN);
        work_out(doc, page)?;
        Some(lay_out(doc, page, flowing, drawn))
    })
}

/// Reads `bytes`, the file at `path`, and makes its drawing the session's. Any refusal is an error in words, and the session is as it was.
pub(crate) fn open(s: &mut Session, cmd: &str, path: &str, bytes: Vec<u8>, reservation: &Reservation) -> Result<Done> {
    let size = bytes.len();
    let diagram = match kind(&bytes) {
        Kind::Sequence => "sequence",
        Kind::Class => "class",
        Kind::Flowchart => "flowchart",
    };
    let held = crate::nativefile::open::held_by(s, reservation);
    let (doc, imported) = read(&bytes, path, reservation.bytes()).map_err(|refusal| {
        cannot_import(cmd, refusal.problem(&held), refusal.refusal(&held), refusal.said(path, &held, reservation.beside_reads()))
    })?;
    drop(bytes);
    s.replace_document(cmd, doc)?;
    Ok(Done { imported, form: "text", pages: 1, bytes: size, diagram: Some(diagram) })
}

/// A Mermaid file read with no session, for the command line's `export`: `Ok(None)` for a file with another name and for a package, which the caller gives to the next reader.
///
/// # Errors
/// The words of the refusal.
pub fn read_unattended(bytes: &[u8], name: &str) -> std::result::Result<Option<(Document, Imported)>, String> {
    super::read_unattended(|| is_ours(name, bytes), |room| read(bytes, name, room), |refusal, held, reads| refusal.said(name, held, reads))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/formats/mermaidfile/tests.rs"]
mod tests;
