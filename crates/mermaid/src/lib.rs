//! DiaCraft's reader of Mermaid flowcharts, sequence diagrams and class diagrams, and its writer of flowcharts.
//!
//! [`read`] reads a flowchart's text into a [`Flowchart`]: its nodes and links in the order the text makes them, with their labels, outlines, marks and styles as plain values.
//! [`read_sequence`] reads a sequence diagram's into a [`Sequence`]: its participants, boxes and steps. [`read_class`] reads a class diagram's into a [`ClassDiagram`]: its classes, relations,
//! namespaces and notes. [`kind_of`] says which diagram a pasted text is claimed for. [`write()`] writes a page of plain values as a flowchart's text. The text holds no positions. The crate
//! knows nothing of DiaCraft's document, which the engine makes from what it reads, and it runs, opens and fetches nothing the text names.
//!
//! **Text is hostile.** Every limit is a number in [`limits`], and a text past one is refused in words that name it. What is read and not kept is counted in [`Notes`]. Nothing recurses, and
//! each byte is looked at a bounded number of times.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

pub mod notes;

mod arrow;
mod chart;
mod class;
mod cursor;
mod draft;
mod error;
mod header;
mod ident;
mod kind;
mod label;
mod limits;
mod metadata;
mod outline;
mod parse;
mod preface;
mod sequence;
mod style;
mod write;

pub use arrow::{Mark, Stroke};
pub use chart::{Flowchart, Link, Node};
pub use class::{Class, ClassDiagram, End, Mark as ClassMark, Member, Namespace, Relation, Remark};
pub use error::{Error, ErrorKind};
pub use header::Direction;
pub use kind::{Kind, header_kind, kind_of};
pub use limits::{
    MAX_ALL_MEMBERS, MAX_ANNOTATIONS, MAX_CLASS_MEMBERS, MAX_DIAGRAM_CLASSES, MAX_FILE_BYTES, MAX_LABEL_CHARS, MAX_LINKS, MAX_MESSAGES,
    MAX_NAMESPACES, MAX_NODES, MAX_NOTES, MAX_PARTICIPANTS, MAX_RELATIONS, MAX_REMARKS,
};
pub use notes::{CASES_KEPT, Noted, Notes};
pub use outline::Outline;
pub use sequence::{Block, Group, Head, Line, Message, Note, NotePlace, Participant, Sequence, Step};
pub use style::{Paint, Style};
pub use write::{Dress, Form, Item, Join, Page, Tint, is_plain_id, kept_form, write};

use error::Refusal;
use header::{CLASS_WORDS, Header, SEQUENCE_WORD};
use parse::Parser;
use preface::{Preface, Source};

/// Whether `text` has a flowchart's header: after a byte order mark, front matter, directives, comments and blank lines, a line that says `flowchart`, `graph` or
/// `flowchart-elk`, with a direction or with nothing.
pub fn has_header(text: &str) -> bool {
    let mut preface = Preface::new(text);
    while let Ok(Some((line, _))) = preface.next_line() {
        if !line.trim().is_empty() {
            return matches!(header::of(line), Header::Flowchart { .. });
        }
    }
    false
}

/// Reads the flowchart `bytes` hold.
///
/// # Errors
/// A refusal in words: the text is no flowchart, is outside the syntax the reader takes, or passes a limit.
pub fn read(bytes: &[u8]) -> Result<Flowchart, Error> {
    let source = Source::of(text_of(bytes, "a flowchart")?)?;
    let (direction, at) = match header::of(source.first_line()) {
        Header::Flowchart { direction, rest } => (direction, rest),
        Header::Broken => {
            let words = "the header is flowchart or graph, then TB, TD, BT, LR or RL or nothing, and then the end of the line";
            return Err(source.placed(Refusal::syntax(0, words)));
        }
        Header::Sequence { .. } => return Err(not_a_flowchart(SEQUENCE_WORD.to_owned())),
        Header::Class { word, .. } => return Err(not_a_flowchart(word.to_owned())),
        Header::Other(word) => return Err(not_a_flowchart(word)),
        Header::Missing => {
            let words = "it does not start with the name of one, such as flowchart".to_owned();
            return Err(Error { kind: ErrorKind::NotADiagram, line: None, words });
        }
    };
    let mut draft = Parser::new(&source.text, at).chart().map_err(|refusal| source.placed(refusal))?;
    source.count(&mut draft.notes);
    Ok(draft.finish(direction))
}

/// Reads the sequence diagram `bytes` hold.
///
/// # Errors
/// A refusal in words: the text is no sequence diagram, is outside the syntax the reader takes, or passes a limit.
pub fn read_sequence(bytes: &[u8]) -> Result<Sequence, Error> {
    let source = Source::of(text_of(bytes, "a sequence diagram")?)?;
    let at = sequence_start(&source)?;
    let mut sequence = sequence::Parser::new(&source.text, at).read().map_err(|refusal| source.placed(refusal))?;
    match source.title() {
        Some(title) if sequence.heading.is_none() => {
            let title = label::Written::plain(title).shown("title", &mut sequence.notes);
            sequence.heading = Some(title).filter(|title| !title.is_empty());
            source.count_beside_title(&mut sequence.notes);
        }
        _ => source.count(&mut sequence.notes),
    }
    Ok(sequence)
}

/// Reads the class diagram `bytes` hold.
///
/// # Errors
/// A refusal in words: the text is no class diagram, is outside the syntax the reader takes, or passes a limit.
pub fn read_class(bytes: &[u8]) -> Result<ClassDiagram, Error> {
    let source = Source::of(text_of(bytes, "a class diagram")?)?;
    let at = class_start(&source)?;
    let mut diagram = class::Parser::new(&source.text, at).read().map_err(|refusal| source.placed(refusal))?;
    source.count(&mut diagram.notes);
    Ok(diagram)
}

/// The text of `bytes`, which hold `what`.
fn text_of<'a>(bytes: &'a [u8], what: &str) -> Result<&'a str, Error> {
    if bytes.len() > MAX_FILE_BYTES {
        let words = format!("it is larger than the {} KiB {what} may hold", MAX_FILE_BYTES / 1024);
        return Err(Error { kind: ErrorKind::TooLarge, line: None, words });
    }
    std::str::from_utf8(bytes).map_err(|_| Error { kind: ErrorKind::NotText, line: None, words: "it is not UTF-8 text".to_owned() })
}

/// The byte the statements of the sequence diagram `source` start at.
fn sequence_start(source: &Source<'_>) -> Result<usize, Error> {
    let other = |word: &str| {
        Err(Error { kind: ErrorKind::OtherDiagram(word.to_owned()), line: None, words: "only sequence diagrams are read here".to_owned() })
    };
    match header::of(source.first_line()) {
        Header::Sequence { rest } => Ok(rest),
        Header::Other(word) if word.eq_ignore_ascii_case(SEQUENCE_WORD) => {
            Err(source.placed(Refusal::syntax(0, "the header is sequenceDiagram, written in just those letters")))
        }
        Header::Other(word) => other(&word),
        Header::Flowchart { .. } | Header::Broken => other("flowchart"),
        Header::Class { word, .. } => other(word),
        Header::Missing => {
            let words = "it does not start with the name of one, such as sequenceDiagram".to_owned();
            Err(Error { kind: ErrorKind::NotADiagram, line: None, words })
        }
    }
}

/// The byte the statements of the class diagram `source` start at: nothing stands on the header's line beside its word.
fn class_start(source: &Source<'_>) -> Result<usize, Error> {
    let other =
        |word: &str| Err(Error { kind: ErrorKind::OtherDiagram(word.to_owned()), line: None, words: "only class diagrams are read here".to_owned() });
    let line = source.first_line();
    match header::of(line) {
        Header::Class { rest, .. } => {
            let after = line.get(rest..).unwrap_or_default().trim_start().trim_start_matches([';', ' ', '\t']);
            if after.is_empty() || after.starts_with("%%") {
                Ok(rest)
            } else {
                Err(source.placed(Refusal::syntax(0, "nothing stands on the header's line beside classDiagram")))
            }
        }
        Header::Other(word) if CLASS_WORDS.iter().any(|known| word.eq_ignore_ascii_case(known)) => {
            Err(source.placed(Refusal::syntax(0, "the header is classDiagram or classDiagram-v2, written in just those letters")))
        }
        Header::Other(word) => other(&word),
        Header::Flowchart { .. } | Header::Broken => other("flowchart"),
        Header::Sequence { .. } => other(SEQUENCE_WORD),
        Header::Missing => {
            let words = "it does not start with the name of one, such as classDiagram".to_owned();
            Err(Error { kind: ErrorKind::NotADiagram, line: None, words })
        }
    }
}

/// The refusal of a diagram of another type, which `word` names.
fn not_a_flowchart(word: String) -> Error {
    Error { kind: ErrorKind::OtherDiagram(word), line: None, words: "only flowcharts are read".to_owned() }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/mermaid/src/lib/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/mermaid/src/lib/kani_proofs.rs"]
mod kani_proofs;
