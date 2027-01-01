//! **What a save or an export would remove from the BPMN file that it replaces**. The file that is there is read when it is an earlier form of the model being written, and
//! what it holds that the new file lacks is said, a line for each kind.

mod details;
mod places;
mod settings;

use std::path::Path;

use diacraft_bpmn::model::Drawing;
use diacraft_bpmn::notes::class;
use diacraft_bpmn::write::Ids;
use diacraft_bpmn::{CASES_KEPT, MAX_FILE_BYTES};

use crate::drawiofile::written::CASE_CHARS;
use crate::file::read_drawing_stamped;
use crate::shown;

/// The classes of the reader's notes that have a line of their own.
const OF_THEIR_OWN: [&str; 11] = [
    class::EXTENSION_IGNORED,
    class::SETTINGS_KEPT,
    class::SETTINGS_TOO_LARGE,
    class::DETAILS_KEPT,
    class::DETAILS_LEFT_OUT,
    class::NOT_DEPICTED,
    class::SUBPROCESS_CONTENT_HIDDEN,
    class::ELEMENT_UNSUPPORTED,
    class::LANE_NESTING_FLATTENED,
    class::LANE_SETS_EXTRA,
    class::IMPORT_IGNORED,
];

/// The classes that say what the reader made of a file, or what it could not use that held nothing: the new file has no less for them.
const NOTHING_LOST: [&str; 9] = [
    class::LAYOUT_MADE,
    class::LAYOUT_REFUSED,
    class::UNITS_USED,
    class::RESOLUTION_IGNORED,
    class::POOL_ADDED,
    class::ID_REPEATED,
    class::SETTINGS_NAMES,
    class::SCENARIOS_READ,
    class::SIMULATION_UNREAD,
];

/// One line of the list: a kind of thing that the file holds and the new one lacks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Line {
    kind: Kind,
    count: u64,
    /// The first cases, for a line that names them.
    cases: Vec<String>,
}

/// The rows of the table, in its order. References to other files have none: the new file has them as technical details.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Settings,
    Details,
    Undrawn,
    Unsupported,
    Lanes,
    Other,
}

impl Line {
    /// The line in the words.
    pub(crate) fn words(&self) -> String {
        let (one, n, cases) = (self.count == 1, self.count, self.named());
        match self.kind {
            Kind::Settings if one => format!("settings of another program: {cases}"),
            Kind::Settings => format!("settings of {n} other programs: {cases}"),
            Kind::Details if one => "1 technical detail".to_owned(),
            Kind::Details => format!("{n} technical details"),
            Kind::Undrawn if one => "1 element that no diagram shows".to_owned(),
            Kind::Undrawn => format!("{n} elements that no diagram shows"),
            Kind::Unsupported if one => format!("1 element of a kind DiaCraft does not draw: {cases}"),
            Kind::Unsupported => format!("{n} elements of kinds DiaCraft does not draw: {cases}"),
            Kind::Lanes if one => "1 nested lane".to_owned(),
            Kind::Lanes => format!("{n} nested lanes"),
            Kind::Other if one => "1 other thing".to_owned(),
            Kind::Other => format!("{n} other things"),
        }
    }

    /// The cases, as the file gave them but shown, and a mark for more of them.
    fn named(&self) -> String {
        let names: Vec<String> = self.cases.iter().map(|case| shown(case, CASE_CHARS)).collect();
        let more = names.len() >= CASES_KEPT && self.count > u64::try_from(CASES_KEPT).unwrap_or(u64::MAX);
        let names = names.join(", ");
        if more { format!("{names}, \u{2026}") } else { names }
    }
}

/// What a save over the file at `target` would remove from it, a line for each kind. None when the file is not there, cannot be read, or is another model than the one being written, whose
/// ids are `ids` and whose reading is `new`: such a file is replaced as any file is. The web version has no file to read.
pub(crate) fn removed(target: &Path, ids: &Ids, new: &Drawing, details: bool) -> Vec<String> {
    let Some(old) = reading_of(target).filter(|old| is_earlier_form(old, ids)) else { return Vec::new() };
    lost(&old, new, details).iter().map(Line::words).collect()
}

/// The words over the list, when the file is called `name`.
pub(crate) fn heading(name: &str) -> String {
    format!("{name} holds things that DiaCraft did not open, and this save would remove them:")
}

/// The words of the whole refusal: `heading`, the list, and what a person can do.
pub(crate) fn refusal(heading: &str, lines: &[String]) -> String {
    format!("{heading} {}. Give another name, or say drop_unread: true.", lines.join("; "))
}

/// What `old`, the reading of the file that would be replaced, holds that `new`, the reading of the file that replaces it, lacks. The settings of other programs and the technical details are
/// compared, and those of a file written without its `details` all count as settings. Every other line comes from the old reading: all that it passes over, and all that it counts as lost, is
/// lacking from a file written from a drawing. The scenarios of a simulation are lacking only when the new file has none, and are a detail then, as every other `relationship` is.
pub(crate) fn lost(old: &Drawing, new: &Drawing, details: bool) -> Vec<Line> {
    let scenarios = u64::from(!old.simulation.data.is_empty() && new.simulation.data.is_empty());
    let other = old.notes.iter().filter(|(class, _)| !OF_THEIR_OWN.contains(class) && !NOTHING_LOST.contains(class));
    let rows = [
        (Kind::Settings, programs(old, new, details)),
        (Kind::Details, (technical(old, new).saturating_add(scenarios), Vec::new())),
        (Kind::Undrawn, noted(old, &[class::NOT_DEPICTED, class::SUBPROCESS_CONTENT_HIDDEN])),
        (Kind::Unsupported, noted(old, &[class::ELEMENT_UNSUPPORTED])),
        (Kind::Lanes, noted(old, &[class::LANE_NESTING_FLATTENED, class::LANE_SETS_EXTRA])),
        (Kind::Other, (other.fold(0_u64, |count, (_, noted)| count.saturating_add(noted.count)), Vec::new())),
    ];
    rows.into_iter().filter(|(_, (count, _))| *count > 0).map(|(kind, (count, cases))| Line { kind, count, cases }).collect()
}

/// How many technical details of `old` the new file lacks: those that the drawing holds and that are not in it, those that the opening left out, and those on an element that nothing drawn
/// holds, which no file that is written has.
fn technical(old: &Drawing, new: &Drawing) -> u64 {
    let left_out = noted(old, &[class::DETAILS_LEFT_OUT]).0;
    details::missing(old, new).0.saturating_add(left_out).saturating_add(old.passed_over)
}

/// How many programs have settings in `old` that the new file, read as `new`, lacks, and the first of them. Without `details` the new file has none, so all count. Those inside a technical
/// detail of `old` go with it. A program that several notes name is one; where a note has more than it names, it alone says how many there are.
fn programs(old: &Drawing, new: &Drawing, details: bool) -> (u64, Vec<String>) {
    // What no holder of the old file has stands in no new one.
    const LEFT: [&str; 2] = [class::EXTENSION_IGNORED, class::SETTINGS_TOO_LARGE];
    const ALL: [&str; 3] = [class::SETTINGS_KEPT, class::EXTENSION_IGNORED, class::SETTINGS_TOO_LARGE];
    let (mut cases, classes) = if details { (settings::missing(old, new).0, &LEFT[..]) } else { (Vec::new(), &ALL[..]) };
    let mut most = 0;
    for noted in classes.iter().filter_map(|class| old.notes.get(class)) {
        most = most.max(noted.count);
        for case in &noted.cases {
            if !cases.contains(case) {
                cases.push(case.clone());
            }
        }
    }
    let count = u64::try_from(cases.len()).unwrap_or(u64::MAX).max(most);
    cases.truncate(CASES_KEPT);
    (count, cases)
}

/// The count of the reader's notes of `classes` in `old`, and the first cases of them.
fn noted(old: &Drawing, classes: &[&str]) -> (u64, Vec<String>) {
    let found = classes.iter().filter_map(|class| old.notes.get(class));
    found.fold((0_u64, Vec::new()), |(count, mut cases), noted| {
        cases.extend(noted.cases.iter().cloned());
        (count.saturating_add(noted.count), cases)
    })
}

/// Adds the work that comparing `form` takes.
fn count(work: &mut u64, form: &str) {
    *work = work.saturating_add(u64::try_from(form.len()).unwrap_or(u64::MAX).saturating_add(1));
}

/// Whether `old` is an earlier form of the model whose ids are `ids`: one of its processes, collaborations or participants has an id that the new file has too.
fn is_earlier_form(old: &Drawing, ids: &Ids) -> bool {
    old.model_ids.iter().any(|id| ids.is_taken(id))
}

/// The file at `target` as the reader reads it, within its limits and the memory that is left for a file. None for one that cannot be read.
fn reading_of(target: &Path) -> Option<Drawing> {
    if crate::memfs::active() {
        return None;
    }
    let (bytes, _) = read_drawing_stamped(target, u64::try_from(MAX_FILE_BYTES).unwrap_or(u64::MAX)).ok()?;
    let room = crate::memory::reserve_read();
    diacraft_bpmn::read(&bytes, usize::try_from(room.bytes()).unwrap_or(usize::MAX)).ok()
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/bpmnfile/replaced/tests.rs"]
mod tests;
