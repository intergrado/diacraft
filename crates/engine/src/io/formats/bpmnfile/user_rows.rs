//! The `User` rows in which a drawing keeps what a BPMN file says and no row of Shape Data holds, by their names. The import writes them, and a save as BPMN reads them.
//!
//! `User.bpmn_settings` and `User.BpmnResource_<n>_Settings` name what a drawing keeps of the settings of other programs, and nothing else: `solutions::process::settings` has
//! them. No file can name a row here: what it says of Shape Data goes in rows of Shape Data alone.

use diacraft_bpmn::model::{Link, Node, Page, Pool, Trigger};
use diacraft_doc::{Cell, CellAddr, RowKey, Sheet, SheetRef, Value};

use crate::draw::Reader;
use crate::solutions::process::settings::{CONDITION, CONDITION_LANGUAGE};
use crate::solutions::process::words::Word;
use crate::stencil::plain;

/// Of the document.
const DEFINITIONS_ID: &str = "bpmn_definitions_id";
const TARGET_NAMESPACE: &str = "bpmn_target_namespace";

/// Of a page: the ids of what it stands for, the units in an inch of its diagram, and where the page's upper left corner is in it.
const COLLABORATION_ID: &str = "bpmn_collaboration_id";
const DIAGRAM_ID: &str = "bpmn_diagram_id";
pub(super) const RESOLUTION: &str = "bpmn_resolution";
pub(super) const ORIGIN_X: &str = "bpmn_origin_x";
pub(super) const ORIGIN_Y: &str = "bpmn_origin_y";

/// Of a page, for what stands in no pool, and of the frame of a pool.
const PROCESS_ID: &str = "bpmn_process_id";

/// Of a figure or a connector: the bounds that the file has for its name, four numbers in units of the diagram from the figure's upper left corner, kept where a save of its block would give others.
const LABEL_BOX: &str = "bpmn_label_box";

/// The word after the four numbers of [`LABEL_BOX`] for bounds that the name was not put at.
const LEFT: &str = "left";

/// Of a data object or a data store: the thing that it and other shapes stand for.
const OBJECT_ID: &str = "bpmn_object_id";

/// Of an event with several triggers: their words, apart at semicolons.
const TRIGGERS: &str = "bpmn_triggers";

/// The most triggers read from one event.
const MOST_TRIGGERS: usize = 256;

/// Keeps the id of the root of the file and the namespace of its elements on the document's sheet.
pub(super) fn of_drawing(sheet: &mut Sheet, id: &str, namespace: &str) {
    text(sheet, DEFINITIONS_ID, id);
    text(sheet, TARGET_NAMESPACE, namespace);
}

pub(super) fn of_page(sheet: &mut Sheet, page: &Page) {
    text(sheet, PROCESS_ID, &page.ids.process);
    text(sheet, COLLABORATION_ID, &page.ids.collaboration);
    text(sheet, DIAGRAM_ID, &page.ids.diagram);
    let (x, y) = page.origin.unzip();
    for (name, number) in [(RESOLUTION, page.resolution), (ORIGIN_X, x), (ORIGIN_Y, y)] {
        if let Some(number) = number {
            put(sheet, name, plain(number));
        }
    }
}

/// Keeps what the file says of `pool` on the sheet of its frame.
pub(super) fn of_pool(sheet: &mut Sheet, pool: &Pool) {
    text(sheet, PROCESS_ID, &pool.process);
}

pub(super) fn of_node(sheet: &mut Sheet, node: &Node) {
    text(sheet, OBJECT_ID, &node.object);
    let words: Vec<&str> = node.triggers.iter().map(|trigger| trigger.word()).collect();
    text(sheet, TRIGGERS, &words.join(";"));
}

pub(super) fn of_link(sheet: &mut Sheet, link: &Link) {
    if let Some(condition) = &link.condition {
        text(sheet, CONDITION, &condition.text);
        text(sheet, CONDITION_LANGUAGE, &condition.language);
    }
}

/// The id that the drawing keeps for the root of its file.
pub(super) fn definitions_id(reader: &Reader<'_>) -> Option<String> {
    kept(reader, &SheetRef::Document, DEFINITIONS_ID)
}

/// The namespace that the drawing keeps for the elements of its file.
pub(super) fn target_namespace(reader: &Reader<'_>) -> Option<String> {
    kept(reader, &SheetRef::Document, TARGET_NAMESPACE)
}

/// The id that the page of `sheet` keeps for its collaboration.
pub(super) fn collaboration_id(reader: &Reader<'_>, sheet: &SheetRef) -> Option<String> {
    kept(reader, sheet, COLLABORATION_ID)
}

/// The id that the page of `sheet` keeps for its diagram.
pub(super) fn diagram_id(reader: &Reader<'_>, sheet: &SheetRef) -> Option<String> {
    kept(reader, sheet, DIAGRAM_ID)
}

/// The id that `sheet` keeps for a process: a page's for what stands in no pool, the frame's of a pool for the pool's.
pub(super) fn process_id(reader: &Reader<'_>, sheet: &SheetRef) -> Option<String> {
    kept(reader, sheet, PROCESS_ID)
}

/// The triggers that the event of `sheet` keeps, in order. A word that names none is passed over, and so is one that says no more than that there are several.
pub(super) fn triggers(reader: &Reader<'_>, sheet: &SheetRef) -> Vec<Trigger> {
    let words = kept(reader, sheet, TRIGGERS).unwrap_or_default();
    let triggers = words.split(';').filter_map(Trigger::read);
    triggers.filter(|trigger| !matches!(trigger, Trigger::None | Trigger::Multiple | Trigger::ParallelMultiple)).take(MOST_TRIGGERS).collect()
}

/// The word that the data object or the data store of `sheet` keeps for the thing that it and other shapes stand for.
pub(super) fn object_id(reader: &Reader<'_>, sheet: &SheetRef) -> Option<String> {
    kept(reader, sheet, OBJECT_ID)
}

/// The row that keeps `numbers`, the bounds that the file has for the name of a figure or of a connector. `is_left` says that the name was not put at them: the row then has a word for it.
pub(super) fn label_box_row(numbers: [f64; 4], is_left: bool) -> (CellAddr, Cell) {
    let mut words = numbers.map(|number| number.to_string()).join(" ");
    if is_left {
        words.push(' ');
        words.push_str(LEFT);
    }
    (CellAddr::in_row("User", None, RowKey::name(LABEL_BOX), "Value"), Cell::constant(Value::from_text(&words)).with_unit("STR"))
}

/// The bounds of the name that the figure or the connector of `sheet` keeps, and whether the name was not put at them; `None` for none, and for a row that is not four numbers.
pub(super) fn label_box(reader: &Reader<'_>, sheet: &SheetRef) -> Option<([f64; 4], bool)> {
    let words = kept(reader, sheet, LABEL_BOX)?;
    let (numbers, is_left) = words.strip_suffix(LEFT).map_or((words.as_str(), false), |numbers| (numbers, true));
    let numbers: Vec<f64> =
        numbers.split_whitespace().take(5).map_while(|word| word.parse().ok().filter(|number: &f64| number.is_finite())).collect();
    Some((numbers.try_into().ok()?, is_left))
}

/// The text of the condition that the sequence flow of `sheet` keeps, and the language that it is written in, empty when it says none.
pub(super) fn condition(reader: &Reader<'_>, sheet: &SheetRef) -> Option<(String, String)> {
    kept(reader, sheet, CONDITION).map(|text| (text, kept(reader, sheet, CONDITION_LANGUAGE).unwrap_or_default()))
}

/// What the row `name` of `sheet` keeps, with no blank at either end; `None` when it says nothing.
fn kept(reader: &Reader<'_>, sheet: &SheetRef, name: &str) -> Option<String> {
    let addr = CellAddr::in_row("User", None, RowKey::name(name), "Value");
    let found = reader.resolver().resolve(sheet, &addr)?;
    let text = reader.worked().text_of(sheet, &addr, &found)?;
    Some(text.trim().to_owned()).filter(|text| !text.is_empty())
}

/// Keeps `held` in the row `name`, when it says something.
fn text(sheet: &mut Sheet, name: &str, held: &str) {
    if !held.is_empty() {
        put(sheet, name, Cell::constant(Value::from_text(held)).with_unit("STR"));
    }
}

fn put(sheet: &mut Sheet, name: &str, cell: Cell) {
    // A sheet made for this file takes every row.
    let _ = sheet.set_cell(&CellAddr::in_row("User", None, RowKey::name(name), "Value"), cell);
}
