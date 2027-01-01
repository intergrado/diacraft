//! What the open of a legacy XML drawing tells, in words: one sentence for each class of note that applies.

use diacraft_vdx::Report;
use diacraft_vdx::report::{self, CLASSES};

use crate::drawiofile::words::named_parts;
use crate::import::{CASES_KEPT, Imported, Note, SentenceParts, of_count};
use crate::shown;
use crate::{counted, said};

/// The longest the file's name is, in characters.
const NAME_CHARS: usize = 64;
/// The longest a case is, in characters.
const CASE_CHARS: usize = 120;

/// The sentence of the macros, which no count changes.
const MACROS_LEFT_OUT: &str = said!("The macros of the file are left out: DiaCraft does not run macros");

/// A class's sentence, one form for a count of 1 and another for any other number, without a full stop, and whether its cases are names a person knows the things by.
#[expect(clippy::too_many_lines, reason = "one row for each class")]
fn says(class: &str) -> Option<((&'static str, &'static str), bool)> {
    Some(match class {
        report::PICTURE_LEFT_OUT => (
            counted!(
                "{n} picture or object of a kind DiaCraft does not read is not shown",
                "{n} pictures or objects of a kind DiaCraft does not read are not shown"
            ),
            true,
        ),
        report::MACROS_LEFT_OUT => ((MACROS_LEFT_OUT, MACROS_LEFT_OUT), false),
        report::PART_LEFT_OUT => (
            counted!(
                "{n} part of the file that a new drawing has no place for is left out",
                "{n} parts of the file that a new drawing has no place for are left out"
            ),
            true,
        ),
        report::SECTION_LEFT_OUT => {
            (counted!("{n} row or path that DiaCraft does not keep is left out", "{n} rows or paths that DiaCraft does not keep are left out"), true)
        }
        report::CELL_LEFT_OUT => {
            (counted!("{n} cell that DiaCraft does not know is left out", "{n} cells that DiaCraft does not know are left out"), true)
        }
        report::ELEMENT_UNKNOWN => {
            (counted!("{n} element that DiaCraft does not know is left out", "{n} elements that DiaCraft does not know are left out"), true)
        }
        report::PARTS_REPEATED => (
            counted!(
                "{n} part, page, master or style with the number of an earlier one is left out",
                "{n} parts, pages, masters or styles with the number of an earlier one are left out"
            ),
            true,
        ),
        report::ROW_REPEATED => (
            counted!(
                "{n} row with the name or number of an earlier one is left out",
                "{n} rows with the name or number of an earlier one are left out"
            ),
            true,
        ),
        report::MASTER_MISSING => (
            counted!(
                "{n} shape of a master that the file does not hold is read as plain",
                "{n} shapes of a master that the file does not hold are read as plain"
            ),
            false,
        ),
        report::INSTANCE_SPARSE => (
            counted!(
                "{n} shape of a group master is without parts that the file does not list",
                "{n} shapes of a group master are without parts that the file does not list"
            ),
            true,
        ),
        report::CONNECT_INVALID => (
            counted!(
                "{n} connection to a shape that is not on the page is left out",
                "{n} connections to a shape that is not on the page are left out"
            ),
            false,
        ),
        report::GLUE_UNSET => (
            counted!(
                "{n} end of connectors with no formula for the connection in the file is glued by the list of connections",
                "{n} ends of connectors with no formula for the connection in the file are glued by the list of connections"
            ),
            true,
        ),
        report::GLUE_LOOSE => (
            counted!(
                "{n} connected end of connectors has no formula for the connection and keeps the place the file gives",
                "{n} connected ends of connectors have no formula for the connection and keep the place the file gives"
            ),
            true,
        ),
        report::STYLE_LINK_INVALID => (
            counted!(
                "{n} link to a style that is not there, or that goes round in a circle, was set to No Style",
                "{n} links to a style that is not there, or that goes round in a circle, were set to No Style"
            ),
            false,
        ),
        report::FONT_UNKNOWN => (
            counted!(
                "{n} font number names no font of the file, and the usual font is used",
                "{n} font numbers name no font of the file, and the usual font is used"
            ),
            true,
        ),
        report::TEXT_MARKER_INVALID => (
            counted!(
                "{n} run of text with a format the shape does not have takes its first one",
                "{n} runs of text with a format the shape does not have take its first one"
            ),
            false,
        ),
        report::TEXT_CUT => (counted!("{n} text longer than a mebibyte was cut", "{n} texts longer than a mebibyte were cut"), true),
        report::BINARY_INVALID => {
            (counted!("{n} picture or icon could not be read and is left out", "{n} pictures or icons could not be read and are left out"), false)
        }
        report::VALUE_INVALID => {
            (counted!("{n} value could not be read, and the usual value is used", "{n} values could not be read, and the usual value is used"), true)
        }
        _ => return None,
    })
}

/// What a note of this import says, apart, or `None` for a class of another.
pub(crate) fn parts(note: &Note) -> Option<SentenceParts> {
    let (pair, named) = says(&note.class)?;
    Some(named_parts(of_count(pair, note.count), note, named))
}

/// The card's first sentence for a file of one of the three types, by its name: `None` for any other.
pub(crate) fn opened(name: &str) -> Option<String> {
    let extension = super::extension_of(std::path::Path::new(name))?;
    let what = if extension == super::STENCIL { "stencil" } else { "drawing" };
    Some(format!(
        // i18n: what = drawing | stencil
        said!("{name} was opened as a new {what}. Save asks for a new file, and {name} stays as it is."),
        name = name,
        what = what
    ))
}

/// What the reader counted, in the order it is told, for the file called `name`.
pub(super) fn from_report(name: &str, report: &Report) -> Imported {
    let notes = CLASSES
        .iter()
        .filter(|class| report.count(class) > 0)
        .map(|class| Note {
            class: (*class).to_owned(),
            count: report.count(class),
            cases: report.cases(class).iter().take(CASES_KEPT).map(|case| shown(case, CASE_CHARS)).collect(),
            libraries: Vec::new(),
        })
        .collect();
    Imported { name: shown(name, NAME_CHARS), notes, routed: 0, left_unrouted: 0 }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/legacyxmlfile/words/tests.rs"]
mod tests;
