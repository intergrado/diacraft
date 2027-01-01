//! What the open of a BPMN model tells the person: a sentence for each class of note that applied.

mod xpdl;

use diacraft_bpmn::notes::{class, xpdl_class};

use crate::drawiofile::words::named_parts;
use crate::import::{Imported, Note, SentenceParts, of_count};
use crate::solutions::process::settings::without_user;
use crate::{counted, said};

/// The class of the settings of other programs that the reader keeps, a case for each namespace.
const SETTINGS_KEPT: &str = "bpmn_settings_kept";

/// A class's sentence, one form for a count of 1 and another for any other number, without a full stop, and whether its cases are named after it.
#[expect(clippy::too_many_lines, reason = "one row for each class")]
fn says(class: &str) -> Option<((&'static str, &'static str), bool)> {
    Some(match class {
        class::NOT_DEPICTED => (
            counted!("{n} element of the model that no diagram shows is not drawn", "{n} elements of the model that no diagram shows are not drawn"),
            true,
        ),
        class::DI_UNRESOLVED => (
            counted!(
                "{n} shape or line of a diagram does not say which element its place is for and is left out",
                "{n} shapes or lines of a diagram do not say which element their place is for and are left out"
            ),
            true,
        ),
        class::DEPICTED_TWICE => (
            counted!("{n} element shown more than once in a diagram is drawn once", "{n} elements shown more than once in a diagram are drawn once"),
            true,
        ),
        class::BOUNDS_INVALID => (
            counted!("{n} shape with no usable size or place has the usual size", "{n} shapes with no usable size or place have the usual size"),
            true,
        ),
        class::LABEL_PLACE_LEFT => (
            counted!(
                "{n} name is placed far from its shape in the file, so it stands where its shape puts it",
                "{n} names are placed far from their shapes in the file, so they stand where their shapes put them"
            ),
            true,
        ),
        class::EDGE_PATH_INVALID => (
            counted!(
                "{n} line has points that could not be read, so its path may differ",
                "{n} lines have points that could not be read, so their path may differ"
            ),
            true,
        ),
        class::RESOLUTION_IGNORED => {
            (counted!("{n} diagram has a resolution that could not be used", "{n} diagrams have a resolution that could not be used"), true)
        }
        class::DIAGRAMS_DROPPED => (
            counted!(
                "{n} diagram past the most pages DiaCraft makes of a model is not opened",
                "{n} diagrams past the most pages DiaCraft makes of a model are not opened"
            ),
            true,
        ),
        class::SUBPROCESS_CONTENT_HIDDEN => (
            counted!("{n} sub-process is drawn closed, without the steps inside", "{n} sub-processes are drawn closed, without the steps inside"),
            true,
        ),
        class::BOUNDARY_UNATTACHED => (
            counted!(
                "{n} boundary event whose activity could not be found is not attached",
                "{n} boundary events whose activity could not be found are not attached"
            ),
            true,
        ),
        class::EVENT_DEFINITION_UNSUPPORTED => (
            counted!(
                "{n} event of a kind that its shape has no mark for is drawn without one",
                "{n} events of a kind that their shape has no mark for are drawn without one"
            ),
            true,
        ),
        class::LANE_NESTING_FLATTENED => (
            counted!(
                "{n} lane that holds other lanes is left out, and the lanes inside are kept",
                "{n} lanes that hold other lanes are left out, and the lanes inside are kept"
            ),
            true,
        ),
        class::LANE_SETS_EXTRA => {
            (counted!("{n} more set of lanes for the same process is left out", "{n} more sets of lanes for the same process are left out"), true)
        }
        class::POOL_ADDED => (
            counted!(
                "{n} pool was added round the lanes of a process that has none",
                "{n} pools were added round the lanes of a process that has none"
            ),
            true,
        ),
        class::EXPRESSION_NOT_KEPT => (
            counted!(
                "{n} condition or expression has no place in the drawing, and the text is left out",
                "{n} conditions or expressions have no place in the drawing, and the text is left out"
            ),
            true,
        ),
        class::MESSAGE_DECORATOR_DROPPED => {
            (counted!("{n} message flow is drawn without its envelope", "{n} message flows are drawn without their envelope"), true)
        }
        class::DATA_ASSOCIATION_EXTRA_SOURCES => (
            counted!(
                "{n} data association with more than one source is drawn from the first",
                "{n} data associations with more than one source are drawn from the first"
            ),
            true,
        ),
        class::END_UNGLUED => (
            counted!("{n} end of lines that meet another line is not glued to it", "{n} ends of lines that meet another line are not glued to it"),
            true,
        ),
        class::REFERENCE_UNRESOLVED => (counted!("{n} reference names nothing in this file", "{n} references name nothing in this file"), true),
        class::ID_REPEATED => (
            counted!(
                "{n} id is held by more than one element: what refers to it goes to the first",
                "{n} ids are held by more than one element: what refers to them goes to the first"
            ),
            true,
        ),
        class::IMPORT_IGNORED => {
            (counted!("{n} other file that the model names is not opened", "{n} other files that the model names are not opened"), true)
        }
        class::ELEMENT_UNSUPPORTED => {
            (counted!("{n} element of a kind DiaCraft does not draw is left out", "{n} elements of a kind DiaCraft does not draw are left out"), true)
        }
        class::NOT_CARRIED => (
            counted!(
                "{n} detail of the model has no place in the drawing and is left out",
                "{n} details of the model have no place in the drawing and are left out"
            ),
            true,
        ),
        class::TEXT_CUT => (counted!("{n} text is too long and is cut", "{n} texts are too long and are cut"), true),
        class::SCENARIOS_READ => (
            counted!(
                "{n} scenario for a simulation was taken over with the values of the shapes",
                "{n} scenarios for a simulation were taken over with the values of the shapes"
            ),
            true,
        ),
        class::SIMULATION_NOT_CARRIED => (
            counted!(
                "{n} value for a simulation is left out, since the drawing has no place for it",
                "{n} values for a simulation are left out, since the drawing has no place for them"
            ),
            true,
        ),
        class::SIMULATION_UNREAD => (
            counted!(
                "{n} value for a simulation is kept in the drawing, but no run uses it",
                "{n} values for a simulation are kept in the drawing, but no run uses them"
            ),
            true,
        ),
        _ => return None,
    })
}

/// What `note` says, apart; `None` for a class that is no process model's.
pub(crate) fn parts(note: &Note) -> Option<SentenceParts> {
    let kept = Note {
        class: note.class.clone(),
        count: note.count,
        cases: note.cases.iter().map(|case| without_user(case).into_owned()).collect(),
        libraries: note.libraries.clone(),
    };
    let note = &kept;
    if let Some(said) = xpdl::parts(note) {
        return Some(said);
    }
    let cases = || note.cases.iter().map(|case| crate::shown(case, 120)).collect::<Vec<_>>();
    match note.class.as_str() {
        class::UNITS_USED => return Some(SentenceParts::whole_of(units(note.count, &cases()))),
        SETTINGS_KEPT => return Some(settings_kept(note.count, &cases())),
        class::DETAILS_KEPT => return Some(SentenceParts::whole_of(details_kept(note.count))),
        class::LAYOUT_MADE => return Some(SentenceParts::whole_of(said!("The file has no diagram, so DiaCraft laid the model out.").to_owned())),
        class::LAYOUT_REFUSED => return Some(SentenceParts::whole_of(refused_layout(&cases().join(", ")))),
        _ => {}
    }
    if let Some(said) = left_out(&note.class, note.count) {
        return Some(xpdl::listed(said, &cases()));
    }
    let (pair, named) = says(&note.class)?;
    Some(named_parts(of_count(pair, note.count), note, named))
}

/// What is said of a model that is not laid out, for the reason `why`.
fn refused_layout(why: &str) -> String {
    if why.is_empty() {
        return said!("A part of the model is not laid out, and its shapes stand in rows.").to_owned();
    }
    format!(said!("A part of the model is not laid out, and its shapes stand in rows: {why}."), why = why.trim_end_matches('.'))
}

/// What is said of the settings of other programs that the drawing does not hold, of what those it holds may no longer find, of simulation data that is not taken over,
/// and of the technical details that are left out, with no cases and no full stop.
fn left_out(class: &str, count: u64) -> Option<String> {
    let one = count == 1;
    Some(match class {
        class::EXTENSION_IGNORED if one => {
            said!("Another program has settings on parts of the model that DiaCraft does not keep. They are left out").to_owned()
        }
        class::EXTENSION_IGNORED => {
            format!(said!("{n} other programs have settings on parts of the model that DiaCraft does not keep. They are left out"), n = count)
        }
        class::SETTINGS_TOO_LARGE if one => said!("Some settings of another program are too large and are left out").to_owned(),
        class::SETTINGS_TOO_LARGE => format!(said!("Some settings of {n} other programs are too large and are left out"), n = count),
        class::SIMULATION_REFUSED => of_count(
            counted!("{n} part of the file with simulation data is left out", "{n} parts of the file with simulation data are left out"),
            count,
        ),
        class::SETTINGS_NAMES => of_count(
            counted!(
                "A setting of another program names {n} part of the file by an id that DiaCraft does not keep",
                "Settings of other programs name {n} parts of the file by ids that DiaCraft does not keep"
            ),
            count,
        ),
        class::DETAILS_LEFT_OUT => of_count(
            counted!(
                "{n} technical detail is left out, because it names nothing in the file, has a form that BPMN does not know or is too large",
                "{n} technical details are left out, because they name nothing in the file, have a form that BPMN does not know or are too large"
            ),
            count,
        ),
        _ => return None,
    })
}

/// What is said of the `count` technical details of the standard that the drawing keeps, which are no loss. No case is ever named.
fn details_kept(count: u64) -> String {
    of_count(
        counted!(
            "The file has {n} technical detail that no shape shows. DiaCraft keeps it in the drawing and writes it into a BPMN file.",
            "The file has {n} technical details that no shape shows. DiaCraft keeps them in the drawing and writes them into a BPMN file."
        ),
        count,
    )
}

/// What is said of the settings of `count` other programs that the drawing keeps, which are no loss. `spaces` are their namespaces, and all that is ever said of them.
fn settings_kept(count: u64, spaces: &[String]) -> SentenceParts {
    let sentence = if count == 1 {
        said!("The file has settings of another program. DiaCraft does not use them. It keeps them in the drawing and writes them into a BPMN file")
            .to_owned()
    } else {
        format!(
            said!(
                "The file has settings of {n} other programs. DiaCraft does not use them. It keeps them in the drawing and writes them into a BPMN file"
            ),
            n = count
        )
    };
    let names = if spaces.is_empty() { String::new() } else { format!(": {}", spaces.join(", ")) };
    SentenceParts { sentence, names, more: None }
}

/// What is said of the units per inch each diagram was read with. `cases` are the answers: the units, and where they are from. The output of a run over many files has none, and
/// is told the rule.
fn units(count: u64, cases: &[String]) -> String {
    let answers: Vec<String> = cases
        .iter()
        .map(|case| match case.split_once(": ") {
            Some((units, "resolution")) => format!(said!("{units} units to an inch, as the file says"), units = units),
            Some((units, "no resolution")) => format!(said!("{units} units to an inch, the usual number"), units = units),
            Some((units, _)) => format!(said!("{units} units to an inch, since the file's own number could not be used"), units = units),
            None => case.clone(),
        })
        .collect();
    let words = answers.join(", or ");
    match (count, answers.is_empty()) {
        (1, true) => {
            said!("The diagram was read with the units to an inch the file says, or with 96 where it says none that can be used.").to_owned()
        }
        (_, true) => format!(
            said!("{n} diagrams were read with the units to an inch the file says, or with 96 where it says none that can be used."),
            n = count
        ),
        (1, false) => format!(said!("The diagram was read with {words}."), words = words),
        (_, false) => format!(said!("{n} diagrams were read with {words}."), n = count, words = words),
    }
}

/// The card's first sentence for a BPMN model or an XPDL package, by its name: `None` for any other file.
pub(crate) fn opened(name: &str) -> Option<String> {
    (super::is_named(name) || super::xpdl::is_named(name)).then(|| crate::import::opened_for_good(name))
}

/// The card's first sentence for a package whose name says nothing of it, an `.xml` file, which the notes tell: no save writes one. `None` for any other open.
pub(crate) fn opened_package(imported: &Imported) -> Option<String> {
    let is_package = imported.notes.iter().any(|note| note.class == xpdl_class::VERSION_READ);
    (is_package && !imported.name.is_empty()).then(|| crate::import::opened_for_good(&imported.name))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/bpmnfile/words/tests.rs"]
mod tests;
