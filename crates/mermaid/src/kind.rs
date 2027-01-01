//! Which of the diagrams DiaCraft reads a text is, by the strict test that a paste makes.

use crate::has_header;
use crate::header::{self, CLASS_WORDS, Header, SEQUENCE_WORD};
use crate::preface::Preface;
use crate::sequence;

/// A type of diagram that is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Flowchart,
    Sequence,
    Class,
}

/// The type of diagram a pasted `text` is claimed for, `None` for a text that is pasted as text.
///
/// A flowchart is claimed by its header. A sequence or a class diagram is claimed when its first line holds the header alone and the text names a participant or a class.
pub fn kind_of(text: &str) -> Option<Kind> {
    if has_header(text) {
        return Some(Kind::Flowchart);
    }
    let mut preface = Preface::new(text);
    let line = first_line(&mut preface)?;
    match header::of(line) {
        Header::Sequence { rest } if is_alone(line, rest) && sequence::names_participant(&mut preface) => Some(Kind::Sequence),
        Header::Class { rest, .. } if is_alone(line, rest) && names_class(&mut preface) => Some(Kind::Class),
        _ => None,
    }
}

/// The type the header of `text` names, whether or not anything is named after it: what a file is read as.
///
/// A header of a sequence or a class diagram in other letters counts for its type, so that the reader of that type says what is wrong with it.
pub fn header_kind(text: &str) -> Option<Kind> {
    match header::of(first_line(&mut Preface::new(text))?) {
        Header::Flowchart { .. } | Header::Broken => Some(Kind::Flowchart),
        Header::Sequence { .. } => Some(Kind::Sequence),
        Header::Class { .. } => Some(Kind::Class),
        Header::Other(word) if word.eq_ignore_ascii_case(SEQUENCE_WORD) => Some(Kind::Sequence),
        Header::Other(word) if CLASS_WORDS.iter().any(|known| word.eq_ignore_ascii_case(known)) => Some(Kind::Class),
        Header::Other(_) | Header::Missing => None,
    }
}

/// The first line that is neither blank nor taken away before the parse.
fn first_line<'a>(preface: &mut Preface<'a>) -> Option<&'a str> {
    loop {
        let (line, _) = preface.next_line().ok()??;
        if !line.trim().is_empty() {
            return Some(line);
        }
    }
}

/// Whether nothing but blanks and `;` follow byte `rest` of the header's `line`.
fn is_alone(line: &str, rest: usize) -> bool {
    line.get(rest..).is_some_and(|after| after.trim().trim_start_matches(';').trim().is_empty())
}

/// Whether a line after the header names a class: one that declares it, gives it a member or an annotation, or relates it.
fn names_class(lines: &mut Preface<'_>) -> bool {
    let mut is_in_description = false;
    while let Ok(Some((line, _))) = lines.next_line() {
        let line = line.trim_start();
        if is_in_description {
            is_in_description = !line.contains('}');
            continue;
        }
        let word = line.split(|c: char| c.is_whitespace() || c == ':' || c == '{').next().unwrap_or_default();
        match word {
            "class" => return true,
            "accDescr" => is_in_description = line.contains('{') && !line.contains('}'),
            "direction" | "classDef" | "style" | "cssClass" | "click" | "link" | "callback" | "accTitle" | "note" | "namespace" => {}
            _ => {
                let after = line.get(word.len()..).unwrap_or_default().trim_start();
                if line.starts_with("<<") || line.contains("--") || line.contains("..") || after.starts_with(':') {
                    return true;
                }
            }
        }
    }
    false
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/mermaid/src/kind/tests.rs"]
mod tests;
