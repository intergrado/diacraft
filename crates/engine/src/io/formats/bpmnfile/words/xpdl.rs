//! What the open of an XPDL package tells the person: a sentence for each class of note that only a package has, in the words of its table.

use diacraft_bpmn::notes::xpdl_class;

use crate::drawiofile::words::named_parts;
use crate::import::{Note, SentenceParts, of_count};
use crate::{counted, said};

/// A class's sentence, one form for a count of 1 and another for any other number, without a full stop. Its cases are named after it.
fn says(class: &str) -> Option<(&'static str, &'static str)> {
    Some(match class {
        xpdl_class::PLACE_MADE => counted!(
            "{n} shape has no place in the file and stands where DiaCraft put it",
            "{n} shapes have no place in the file and stand where DiaCraft put them"
        ),
        xpdl_class::PATH_LEFT_OUT => counted!(
            "{n} line has points that do not meet its shapes, so DiaCraft chose its path",
            "{n} lines have points that do not meet their shapes, so DiaCraft chose their path"
        ),
        xpdl_class::END_BY_PATH => counted!(
            "{n} line does not say which shapes it joins, so its ends stand where the line ends",
            "{n} lines do not say which shapes they join, so their ends stand where the lines end"
        ),
        xpdl_class::NOT_SHOWN => {
            counted!("{n} element that the file marks as hidden is not drawn", "{n} elements that the file marks as hidden are not drawn")
        }
        xpdl_class::DATA_NOT_PLACED => {
            counted!("{n} data symbol that no one placed is not drawn", "{n} data symbols that no one placed are not drawn")
        }
        xpdl_class::LINE_NOT_PLACED => {
            counted!("{n} line to a data symbol that no one placed is not drawn", "{n} lines to data symbols that no one placed are not drawn")
        }
        xpdl_class::TOOLS_LEFT_OUT => counted!(
            "The file holds places for {n} other program, which are left out",
            "The file holds places for {n} other programs, which are left out"
        ),
        xpdl_class::TASK_KIND_UNSUPPORTED => {
            counted!("{n} step that calls an application is drawn as a plain task", "{n} steps that call an application are drawn as plain tasks")
        }
        xpdl_class::SPLIT_NOT_SHOWN => {
            counted!(
                "{n} step chooses between the lines that leave it, or waits for all that enter, and the drawing does not show it",
                "{n} steps choose between the lines that leave them, or wait for all that enter, and the drawing does not show it"
            )
        }
        xpdl_class::FLOW_KIND_PLAIN => {
            counted!("{n} line for exceptions is drawn as a plain one", "{n} lines for exceptions are drawn as plain ones")
        }
        xpdl_class::EXTENDED_LEFT_OUT => counted!("{n} extended attribute is left out", "{n} extended attributes are left out"),
        _ => return None,
    })
}

/// What `note` says, apart; `None` for a class that no package has of its own.
pub(super) fn parts(note: &Note) -> Option<SentenceParts> {
    let cases = || note.cases.iter().map(|case| crate::shown(case, 120)).collect::<Vec<_>>();
    match note.class.as_str() {
        xpdl_class::VERSION_READ => return Some(SentenceParts::whole_of(version(&cases()))),
        xpdl_class::UNITS_USED => return Some(SentenceParts::whole_of(units(&cases()))),
        xpdl_class::PLACES_READ => {
            let head = said!("Some places in the file are not counted from the corner of the page, and were read as they seem to be meant");
            return Some(listed(head.to_owned(), &cases()));
        }
        // All its words are told, however many there are.
        xpdl_class::DETAILS_LEFT_OUT => return Some(listed(said!("The file also holds what a drawing has no place for").to_owned(), &cases())),
        xpdl_class::NOTHING_TO_DRAW => return Some(SentenceParts::whole_of(said!("The file holds no process, so the page is empty.").to_owned())),
        _ => {}
    }
    Some(named_parts(of_count(says(&note.class)?, note.count), note, true))
}

/// `head`, and the `cases` after a colon when there are any.
pub(super) fn listed(head: String, cases: &[String]) -> SentenceParts {
    let names = if cases.is_empty() { String::new() } else { format!(": {}", cases.join(", ")) };
    SentenceParts { sentence: head, names, more: None }
}

/// What is said of the version the file was read as, whose case is the version, with the header's number after it when that is another.
fn version(cases: &[String]) -> String {
    let Some(case) = cases.first() else { return said!("The file was read as XPDL.").to_owned() };
    match case.split_once(", header ") {
        Some((read, header)) => format!(said!("The file was read as XPDL {read}, though its header says {header}."), read = read, header = header),
        None => format!(said!("The file was read as XPDL {case}."), case = case),
    }
}

/// What is said of the units per inch the places were read with, whose case is the units and where they are from. The output of a run over many files has none, and is told the
/// rule.
fn units(cases: &[String]) -> String {
    let answer = cases.first().map(|case| match case.split_once(": ") {
        Some((units, "file")) => format!(said!("{units} units to an inch, as the file says"), units = units),
        Some((units, "not given")) => format!(said!("{units} units to an inch, the usual number"), units = units),
        Some((units, _)) => format!(said!("{units} units to an inch, since the file's own number could not be used"), units = units),
        None => case.clone(),
    });
    match answer {
        Some(answer) => format!(said!("Places were read with {words}."), words = answer),
        None => said!("Places were read with the units to an inch the file says, or with 96 where it says none that can be used.").to_owned(),
    }
}
