//! What a write of a BPMN file tells the person: the classes of the summary with their sentences, and which of them keep a drawing unsaved.
//!
//! The notes are those of a draw.io write ([`Written`], with its caps), in the order of the table. The window, the command line and MCP say them by [`words`] only.

use diacraft_sort::SharedSort as _;

use crate::drawiofile::written::CASE_CHARS;
use crate::drawiofile::{CASES_KEPT, Note, Written};
use crate::import::of_count;
use crate::shown;
use crate::{counted, said, uncounted};

/// The longest the word of a class is, in characters, in the sentence of a class the table lacks.
const CLASS_CHARS: usize = 64;

/// The words before every summary, with the Shape Data.
const FIRST: &str = said!(
    "The file holds the BPMN shapes and flows of the drawing with their places, names, colors and shape data. Fonts, line styles, effects, themes, \
                     layers, comments and links are not in it."
);

/// The words before a summary of an export that left the Shape Data out.
const FIRST_WITHOUT_DATA: &str = said!(
    "The file holds the BPMN shapes and flows of the drawing with their places, names, colors. Fonts, line styles, effects, themes, layers, comments and links are not in it."
);

/// Every class, in the order of its table. `{n}` is the count and `{cases}` the cases. **`drawn` marks what keeps a drawing unsaved after a save**; the pages left out
/// keep it unsaved only when one of them holds a shape, which the writer of the file judges. **`loss` says whether the class is something the file does not hold**, or only information.
pub const CLASSES: &[ClassRow] = &[
    lost(
        Class::PagesLeftOut,
        "bpmn_write_pages_left_out",
        counted!("{n} page holds no BPMN shape and was not saved: {cases}.", "{n} pages hold no BPMN shape and were not saved: {cases}."),
    ),
    drawn(
        Class::ShapesLeftOut,
        "bpmn_write_shapes_left_out",
        counted!("{n} shape is not a BPMN shape and was not saved: {cases}.", "{n} shapes are not BPMN shapes and were not saved: {cases}."),
    ),
    drawn(
        Class::HiddenLeftOut,
        "bpmn_write_hidden_left_out",
        counted!("{n} shape on a hidden layer was not saved: {cases}.", "{n} shapes on hidden layers were not saved: {cases}."),
    ),
    drawn(
        Class::FlowsLeftOut,
        "bpmn_write_flows_left_out",
        counted!(
            "{n} flow was not saved, because an end is loose or on a shape it cannot join: {cases}.",
            "{n} flows were not saved, because an end is loose or on a shape it cannot join: {cases}."
        ),
    ),
    lost(Class::MacrosLeftOut, "bpmn_write_macros_left_out", uncounted!(said!("The macro project was not saved."))),
    lost(
        Class::BackgroundLeftOut,
        "bpmn_write_background_left_out",
        counted!("{n} background page was not saved: {cases}.", "{n} background pages were not saved: {cases}."),
    ),
    lost(Class::SimulationDropped, "bpmn_write_simulation_dropped", uncounted!(said!("The simulation was not saved."))),
    lost(
        Class::SimulationTooLarge,
        "bpmn_write_simulation_too_large",
        uncounted!(said!("This drawing's simulation is larger than DiaCraft reads. It is kept as it is.")),
    ),
    lost(
        Class::SimulationLeftOut,
        "bpmn_write_simulation_left_out",
        counted!(
            "The simulation values of {n} shape were left out: its page is not in the file.",
            "The simulation values of {n} shapes were left out: their pages are not in the file."
        ),
    ),
    lost(
        Class::SimulationShapesLeftOut,
        "bpmn_write_simulation_shapes_left_out",
        counted!(
            "The simulation values of {n} shape were left out: it is not in the file.",
            "The simulation values of {n} shapes were left out: they are not in the file."
        ),
    ),
    lost(
        Class::SimulationTwice,
        "bpmn_write_simulation_twice",
        counted!(
            "{n} element is drawn as shapes with different simulation values. The file holds those of the first page: {cases}.",
            "{n} elements are drawn as shapes with different simulation values. The file holds those of the first pages: {cases}."
        ),
    ),
    told(
        Class::SettingsWritten,
        "bpmn_write_settings_written",
        (
            said!("The file holds settings of another program, kept from an opened file: {cases}."),
            said!("The file holds settings of {n} other programs, kept from an opened file: {cases}."),
        ),
    ),
    lost(
        Class::SettingsLeftOut,
        "bpmn_write_settings_left_out",
        counted!(
            "The settings of another program on {n} shape or page were not all saved, because they have no place in the file or are too large: {cases}.",
            "The settings of other programs on {n} shapes or pages were not all saved, because they have no place in the file or are too large: {cases}."
        ),
    ),
    lost(
        Class::SettingsMissing,
        "bpmn_write_settings_missing",
        counted!(
            "{n} shape or page had settings or technical details that the drawing does not hold: {cases}.",
            "{n} shapes or pages had settings or technical details that the drawing does not hold: {cases}."
        ),
    ),
    lost(
        Class::SettingsNames,
        "bpmn_write_settings_names",
        counted!(
            "The settings of {n} copied shape still name the shape it was copied from: {cases}.",
            "The settings of {n} copied shapes still name the shapes they were copied from: {cases}."
        ),
    ),
    told(
        Class::DetailsWritten,
        "bpmn_write_details_written",
        counted!("The file holds {n} technical detail that no shape shows.", "The file holds {n} technical details that no shape shows."),
    ),
    lost(
        Class::DetailsLeftOut,
        "bpmn_write_details_left_out",
        counted!(
            "The technical details of {n} shape or page were not all saved, because the drawing changed or what they name is not in the file: {cases}.",
            "The technical details of {n} shapes or pages were not all saved, because the drawing changed or what they name is not in the file: {cases}."
        ),
    ),
    lost(
        Class::PageNotChosen,
        "bpmn_write_page_not_chosen",
        counted!(
            "{n} sub-process leads to a page that was not chosen, and is empty in the file: {cases}.",
            "{n} pages that sub-processes lead to were not chosen, and those sub-processes are empty in the file: {cases}."
        ),
    ),
    lost(
        Class::PageTieLost,
        "bpmn_write_page_tie_lost",
        counted!(
            "{n} shape leads to a page, and the file cannot say so: {cases}.",
            "{n} shapes lead to a page, and the file cannot say so: {cases}."
        ),
    ),
    lost(
        Class::PoolInSubprocess,
        "bpmn_write_pool_in_subprocess",
        counted!(
            "{n} pool stands on the page of a sub-process. Its lanes were saved, and the pool was not: {cases}.",
            "{n} pools stand on pages of sub-processes. Their lanes were saved, and the pools were not: {cases}."
        ),
    ),
    lost(
        Class::LaneLeftOut,
        "bpmn_write_lane_left_out",
        counted!("{n} lane of an empty pool was not saved: {cases}.", "{n} lanes of empty pools were not saved: {cases}."),
    ),
    lost(
        Class::PhasesLeftOut,
        "bpmn_write_phases_left_out",
        counted!("{n} pool has phases, which were not saved: {cases}.", "{n} pools have phases, which were not saved: {cases}."),
    ),
    lost(
        Class::KindChanged,
        "bpmn_write_kind_changed",
        counted!("{n} shape was saved as another kind: {cases}.", "{n} shapes were saved as another kind: {cases}."),
    ),
    lost(
        Class::MultipleFilled,
        "bpmn_write_multiple_filled",
        counted!(
            "{n} event has several triggers without saying which. The file says a message and a signal: {cases}.",
            "{n} events have several triggers without saying which. The file says a message and a signal: {cases}."
        ),
    ),
    lost(
        Class::LinesAsFlows,
        "bpmn_write_lines_as_flows",
        counted!(
            "{n} plain line between BPMN shapes was saved as a flow: {cases}.",
            "{n} plain lines between BPMN shapes were saved as flows: {cases}."
        ),
    ),
    lost(
        Class::FlowsForbidden,
        "bpmn_write_flows_forbidden",
        counted!(
            "{n} flow joins what BPMN does not let it join. It was saved, and another program may leave it out: {cases}.",
            "{n} flows join what BPMN does not let them join. They were saved, and another program may leave them out: {cases}."
        ),
    ),
    lost(
        Class::DefaultDropped,
        "bpmn_write_default_dropped",
        counted!(
            "{n} default flow was saved as a plain one, because its source has one already or can have none: {cases}.",
            "{n} default flows were saved as plain ones, because their sources have one already or can have none: {cases}."
        ),
    ),
    lost(
        Class::Turned,
        "bpmn_write_turned",
        counted!("{n} turned shape was saved upright: {cases}.", "{n} turned shapes were saved upright: {cases}."),
    ),
    lost(
        Class::CurvesStraightened,
        "bpmn_write_curves_straightened",
        counted!("{n} curved line was saved in straight pieces.", "{n} curved lines were saved in straight pieces."),
    ),
    lost(
        Class::IdReplaced,
        "bpmn_write_id_replaced",
        counted!(
            "{n} id was used twice or cannot stand in the file, and got a new one: {cases}.",
            "{n} ids were used twice or cannot stand in the file, and got new ones: {cases}."
        ),
    ),
    lost(
        Class::TextCut,
        "bpmn_write_text_cut",
        counted!("{n} text was too long and was cut: {cases}.", "{n} texts were too long and were cut: {cases}."),
    ),
    lost(
        Class::RowsLeftOut,
        "bpmn_write_rows_left_out",
        counted!(
            "{n} shape has more than 512 rows of shape data. The rest was not saved: {cases}.",
            "{n} shapes have more than 512 rows of shape data. The rest was not saved: {cases}."
        ),
    ),
    lost(
        Class::CharactersDropped,
        "bpmn_write_characters_dropped",
        counted!("{n} character that the file cannot hold was dropped.", "{n} characters that the file cannot hold were dropped."),
    ),
];

/// What a write of a BPMN file could not keep, gathered while the file is made.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Told {
    notes: Vec<Note>,
}

/// A class of the summary, in the order of the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    PagesLeftOut,
    ShapesLeftOut,
    HiddenLeftOut,
    FlowsLeftOut,
    MacrosLeftOut,
    BackgroundLeftOut,
    SimulationDropped,
    SimulationTooLarge,
    SimulationLeftOut,
    SimulationShapesLeftOut,
    SimulationTwice,
    SettingsWritten,
    SettingsLeftOut,
    SettingsMissing,
    SettingsNames,
    DetailsWritten,
    DetailsLeftOut,
    PageNotChosen,
    PageTieLost,
    PoolInSubprocess,
    LaneLeftOut,
    PhasesLeftOut,
    KindChanged,
    MultipleFilled,
    LinesAsFlows,
    FlowsForbidden,
    DefaultDropped,
    Turned,
    CurvesStraightened,
    IdReplaced,
    TextCut,
    RowsLeftOut,
    CharactersDropped,
}

/// One row of the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClassRow {
    pub class: Class,
    /// The word of the class in an answer.
    pub word: &'static str,
    /// Whether what it counts is something a person drew.
    pub drawn: bool,
    /// Whether it is something the file does not hold.
    pub loss: bool,
    /// The sentence for one.
    pub one: &'static str,
    /// The sentence for more.
    pub many: &'static str,
}

impl Told {
    /// Counts one case of `class`; the first cases are kept, each held to a length.
    pub fn add(&mut self, class: Class, case: &str) {
        self.add_cases(class, 1, Some(case));
    }

    /// Counts `count` cases of `class` that have no names of their own, such as characters.
    pub fn add_counted(&mut self, class: Class, count: u64) {
        self.add_cases(class, count, None);
    }

    /// How many cases of `class` are counted.
    pub fn count(&self, class: Class) -> u64 {
        let word = row(class).map(|row| row.word);
        self.notes.iter().find(|note| Some(note.class.as_str()) == word).map_or(0, |note| note.count)
    }

    /// Whether something drawn is counted.
    pub fn drawn(&self) -> bool {
        CLASSES.iter().any(|row| row.drawn && self.count(row.class) > 0)
    }

    /// The summary as the answer holds it, for the file called `name` with `pages` pages; `details` false leaves the Shape Data out of the first sentence.
    pub(crate) fn written(&self, name: String, pages: usize, details: bool) -> Written {
        let pages = u64::try_from(pages).unwrap_or(u64::MAX);
        Written { name, pages, notes: self.notes.clone(), bpmn_details: Some(details), ..Written::default() }
    }

    fn add_cases(&mut self, class: Class, count: u64, case: Option<&str>) {
        let Some(row) = row(class).filter(|_| count > 0) else { return };
        let at = self.notes.iter().position(|note| note.class == row.word).unwrap_or_else(|| {
            self.notes.push(Note { class: row.word.to_owned(), count: 0, cases: Vec::new(), libraries: Vec::new() });
            self.notes.len().saturating_sub(1)
        });
        let Some(note) = self.notes.get_mut(at) else { return };
        note.count = note.count.saturating_add(count);
        if let Some(case) = case.filter(|_| note.cases.len() < CASES_KEPT) {
            note.cases.push(shown(case, CASE_CHARS));
        }
    }
}

/// The sentences of a summary: the first always, then one for each note in the order of the table, a class the table lacks still said in a generic sentence.
pub fn words(written: &Written) -> Vec<String> {
    let first = if written.bpmn_details == Some(false) { FIRST_WITHOUT_DATA } else { FIRST };
    let mut notes: Vec<&Note> = written.notes.iter().collect();
    notes.shared_sort_by(|a, b| rank(&a.class).cmp(&rank(&b.class)).then_with(|| a.class.cmp(&b.class)));
    std::iter::once(first.to_owned()).chain(notes.into_iter().map(sentence)).collect()
}

/// Where a class stands in the table; a class the table lacks stands after every class it has.
pub(crate) fn rank(class: &str) -> usize {
    CLASSES.iter().position(|row| row.word == class).unwrap_or(usize::MAX)
}

/// The sentence of one note.
fn sentence(note: &Note) -> String {
    let Some(row) = CLASSES.iter().find(|row| row.word == note.class) else {
        let said = said!("{n} of the kind \u{201c}{class}\u{201d} could not be saved.");
        // The class is put in last: it may hold the marks.
        return said.replace("{n}", &note.count.to_string()).replace("{class}", &shown(&note.class, CLASS_CHARS));
    };
    // The cases are put in last: one of them may hold the marks.
    of_count((row.one, row.many), note.count).replace("{cases}", &named(note))
}

/// The cases a note keeps, and a mark for more of them.
fn named(note: &Note) -> String {
    let more = note.cases.len() >= CASES_KEPT && note.count > CASES_KEPT as u64;
    let names = note.cases.join(", ");
    if more { format!("{names}, \u{2026}") } else { names }
}

fn row(class: Class) -> Option<&'static ClassRow> {
    CLASSES.iter().find(|row| row.class == class)
}

const fn drawn(class: Class, word: &'static str, (one, many): (&'static str, &'static str)) -> ClassRow {
    ClassRow { class, word, drawn: true, loss: true, one, many }
}

const fn lost(class: Class, word: &'static str, (one, many): (&'static str, &'static str)) -> ClassRow {
    ClassRow { class, word, drawn: false, loss: true, one, many }
}

const fn told(class: Class, word: &'static str, (one, many): (&'static str, &'static str)) -> ClassRow {
    ClassRow { class, word, drawn: false, loss: false, one, many }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/bpmnfile/written/tests.rs"]
mod tests;
