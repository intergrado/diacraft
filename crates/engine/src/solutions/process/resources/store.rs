//! The rows of the document's sheet that keep the list, read and written.

use std::collections::{BTreeMap, HashMap};

use diacraft_doc::{Cell, CellAddr, CellEdit, CellWrite, Document, Row, RowKey, SectionKey, SheetRef, Value, WriteOrigin};

use super::MAX_NUMBER;
use super::kind::Kind;
use super::list::List;
use crate::draw::{Problem, Reader};

/// The section of the rows: the User-defined Cells.
const SECTION: &str = "User";

/// The names of the list, joined in its order. The rows of the activities read it.
pub(super) const JOINED: &str = "BpmnResources";

/// The number the next resource gets.
const NEXT: &str = "BpmnResourceNext";

/// What the row of a resource begins with; its number follows.
const NUMBERED: &str = "BpmnResource_";

/// What the row of a resource's kind ends with, after the name of its row.
const KIND: &str = "_Kind";

/// What the row of what another program keeps of a resource ends with, after the name of its row.
const SETTINGS: &str = "_Settings";

/// What the drawing holds of the list, before any of it is judged.
#[derive(Clone, Debug, Default)]
pub(super) struct Stored {
    pub(super) joined: Option<String>,
    pub(super) counter: Option<String>,
    /// The names of the numbered rows, by their numbers.
    pub(super) names: BTreeMap<u32, String>,
    pub(super) kinds: HashMap<u32, String>,
    /// How many rows have a number above [`MAX_NUMBER`].
    pub(super) past: usize,
}

/// What a row of the document's sheet is to the list.
enum Part {
    Joined,
    Next,
    Name(u32),
    Kind(u32),
    /// The row of a resource whose number is above the highest.
    Past,
}

impl Stored {
    pub(super) fn read(doc: &Document) -> Stored {
        let mut stored = Stored::default();
        let Some(section) = doc.sheet.section(&section()).filter(|section| !section.del) else { return stored };
        let reader = Reader::new(doc);
        for row in section.rows.iter().filter(|row| !row.del) {
            let Some((name, part)) = row.name.as_deref().and_then(|name| Some((name, part_of(name)?))) else { continue };
            let text = || text_of(&reader, name);
            match part {
                Part::Joined => stored.joined = Some(text()),
                Part::Next => stored.counter = Some(text()),
                Part::Name(number) => {
                    stored.names.insert(number, text());
                }
                Part::Kind(number) => {
                    stored.kinds.insert(number, text());
                }
                Part::Past => stored.past = stored.past.saturating_add(1),
            }
        }
        stored
    }
}

/// Writes `list` over what the drawing holds of it, the joined row and the numbered rows alike, and takes the rows of the resource `gone` out. A cell that says so already is left as it is, and
/// so is every row that the list leaves out. What reads the cells written is not worked out. → the cells written or taken out.
pub(super) fn write(doc: &mut Document, list: &List, gone: Option<u32>) -> Result<Vec<CellAddr>, Problem> {
    let was = Stored::read(doc);
    let mut texts: Vec<(String, String)> = Vec::new();
    let mut put = |row: &str, now: Option<&String>, text: String| {
        if now.is_none_or(|now| now.trim() != text) {
            texts.push((row.to_owned(), text));
        }
    };
    put(JOINED, was.joined.as_ref(), list.joined());
    put(NEXT, was.counter.as_ref(), list.counter().to_string());
    for resource in &list.items {
        let row = row_of(resource.number);
        put(&row, was.names.get(&resource.number), resource.name.clone());
        let kind = was.kinds.get(&resource.number);
        // Another word than the two is Role, and stays while the resource is one.
        let kind = kind.filter(|kind| Kind::read(kind).unwrap_or_default() == resource.kind);
        if kind.is_none() {
            put(&format!("{row}{KIND}"), None, resource.kind.stored().to_owned());
        }
    }
    let gone: Vec<String> = gone.map(row_of).into_iter().flat_map(|row| [format!("{row}{KIND}"), format!("{row}{SETTINGS}"), row]).collect();
    take_out(doc, &gone)?;
    let written: Vec<CellAddr> = texts.iter().map(|(row, _)| value_of(row)).chain(gone.iter().map(|row| value_of(row))).collect();
    let writes = texts.into_iter().map(|(row, text)| {
        let cell = Cell::constant(Value::from_text(&text));
        let cell = if row == NEXT { cell } else { cell.with_unit("STR") };
        (SheetRef::Document, CellWrite { addr: value_of(&row), edit: CellEdit::Cell(cell), origin: WriteOrigin::AutomationForce })
    });
    doc.write_batch(writes.collect()).map_err(Problem::from)?;
    Ok(written)
}

/// Takes the rows `gone` out, and with them every row of the list that a file marks deleted: a deleted row takes no write.
fn take_out(doc: &mut Document, gone: &[String]) -> Result<(), Problem> {
    let is_out = |row: &Row| row.name.as_deref().is_some_and(|name| gone.iter().any(|gone| gone == name) || (row.del && part_of(name).is_some()));
    let Some(held) = doc.sheet.section(&section()) else { return Ok(()) };
    let is_deleted = held.del;
    if !is_deleted && !held.rows.iter().any(|row| is_out(row)) {
        return Ok(());
    }
    let mut counted = doc.counted_mut(&SheetRef::Document).ok_or_else(|| Problem::failed("the drawing's own sheet went away"))?;
    let held = counted.section_mut(&section()).map_err(|fault| Problem::failed(fault.to_string()))?;
    held.del = false;
    held.retain_rows(|row| !is_deleted && !is_out(row));
    Ok(())
}

fn section() -> SectionKey {
    SectionKey::new(SECTION, None)
}

/// The cell that holds what the row `row` says.
pub(super) fn value_of(row: &str) -> CellAddr {
    CellAddr::in_row(SECTION, None, RowKey::name(row), "Value")
}

/// The text of the row `row` of the document's sheet, a formula's too; empty for a row that is not there.
pub(super) fn text_of(reader: &Reader<'_>, row: &str) -> String {
    let addr = value_of(row);
    let found = reader.resolver().resolve(&SheetRef::Document, &addr);
    found.and_then(|found| reader.worked().text_of(&SheetRef::Document, &addr, &found)).unwrap_or_default()
}

/// The row of the resource `number`.
fn row_of(number: u32) -> String {
    format!("{NUMBERED}{number}")
}

/// What the row called `row` is to the list; `None` for a row of something else, and for one that spells its number in another way than the list does.
fn part_of(row: &str) -> Option<Part> {
    match row {
        JOINED => return Some(Part::Joined),
        NEXT => return Some(Part::Next),
        _ => {}
    }
    let rest = row.strip_prefix(NUMBERED)?;
    let (digits, is_kind) = rest.strip_suffix(KIND).map_or((rest, false), |digits| (digits, true));
    if digits.is_empty() || digits.starts_with('0') || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let number = digits.parse().ok().filter(|number| *number <= MAX_NUMBER);
    match (number, is_kind) {
        (Some(number), false) => Some(Part::Name(number)),
        (Some(number), true) => Some(Part::Kind(number)),
        (None, false) => Some(Part::Past),
        (None, true) => None,
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/solutions/process/resources/store/tests.rs"]
mod tests;
