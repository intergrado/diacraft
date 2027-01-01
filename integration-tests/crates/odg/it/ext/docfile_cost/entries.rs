//! What the `group` entries of a document file cost a read, beside what they keep: a page of a business process holds an entry for each of its Tasks, which are nearly alike. Every file is written by hand
//! in the form a save writes (item 5).

// (The memory is counted by `memory_counted`, which is there on Linux alone.)
#![cfg(target_os = "linux")]

use std::sync::Arc;

use diacraft_doc::{Document, FormulaSlot, Row, SectionKey, Shape};

use crate::ext::docfile_cost::file_of;
use crate::read::memory_counted::measure;
use crate::support::drawing::{Drawing, shape};

const PATH: &str = "DiaCraft/document.xml";

/// The groups on the page of [`of_tasks`], whatever number of them have an entry: what is measured is the entries alone.
pub(crate) const GROUPS: usize = 16_385;

/// The rows of a Task's Shape Data that every new Task holds alike: the name, the value and its unit.
const ALIKE: [(&str, &str, &str); 4] =
    [("BpmnDocumentation", "", "STR"), ("BpmnTaskType", "None", "STR"), ("BpmnLoopType", "None", "STR"), ("BpmnIsForCompensation", "0", "BOOL")];

/// The most bytes that an entry is charged beyond what it keeps: the entry itself, which is let go of when its group is made, with its names and its attributes, and the bytes of the file.
const MOST_BEYOND: u64 = 3_600;

fn row(name: &str, value: &str, unit: &str) -> String {
    format!(r#"<diacraft:Row N="{name}"><diacraft:Cell N="Value" V="{value}" U="{unit}"/></diacraft:Row>"#)
}

/// The entry of the `k`th Task: its name on the page, its `ID`, the units and the points it took away, and its Shape Data, of which two rows are its own.
fn task(k: usize) -> String {
    let own = row("BpmnId", &format!("t{k}"), "STR") + &row("BpmnName", &format!("Task {k}"), "STR");
    let alike: String = ALIKE.iter().map(|(name, value, unit)| row(name, value, unit)).collect();
    format!(
        r#"<diacraft:group page="page1" name="Task.{k}" id="{}" units="IN" gone="s.Connection._"><diacraft:sheet xmlns:diacraft="urn:app.diacraft:extension"><diacraft:Section N="Property">{own}{alike}</diacraft:Section></diacraft:sheet></diacraft:group>"#,
        2 * k + 1
    )
}

/// A page of `groups` groups of a rectangle, the first `n` of which have the entry of a Task.
fn page_of(groups: usize, n: usize) -> Drawing {
    let shapes: String = (0..groups)
        .map(|k| {
            format!(
                r#"<draw:g draw:name="Task.{k}"><draw:rect svg:x="{}mm" svg:y="10mm" svg:width="{}mm" svg:height="10mm"/></draw:g>"#,
                k % 1000,
                1 + k % 997
            )
        })
        .collect();
    let mut drawing = Drawing::a4().page(&shapes);
    let entries: String = (0..n).map(task).collect();
    drawing.files.push((PATH.to_owned(), file_of(&entries).into_bytes()));
    drawing
}

/// [`GROUPS`] groups, the first `n` of them with the entry of a Task: a kind of the counted memory tests.
pub(crate) fn of_tasks(n: usize) -> Drawing {
    page_of(GROUPS, n)
}

/// [`of_tasks`] whose entries take no points away: the units of an entry are put on the connection rows of its group, which groups of one size hold between them.
pub(crate) fn of_tasks_with_points(n: usize) -> Drawing {
    let mut drawing = page_of(GROUPS, n);
    for (_, file) in &mut drawing.files {
        *file = String::from_utf8_lossy(file).replace(r#" gone="s.Connection._""#, "").into_bytes();
    }
    drawing
}

/// `n` rectangles of `sizes` sizes, the `k`th of which has the `k % units.len()`th of the styles that say `units` of their lengths: none of them is the file's.
fn rectangles(n: usize, sizes: usize, units: &[String]) -> Drawing {
    let rectangle = |k: usize| {
        let style = k % units.len();
        format!(r#"<draw:rect draw:style-name="gr{style}" svg:x="{}mm" svg:y="1cm" svg:width="{}mm" svg:height="10mm"/>"#, k % 1000, 1 + k % sizes)
    };
    let style = |(at, unit): (usize, &String)| {
        format!(
            r#"<style:style style:name="gr{at}" style:family="graphic"><style:graphic-properties diacraft:version="1" diacraft:units="{unit}"/></style:style>"#
        )
    };
    let styles: String = units.iter().enumerate().map(style).collect();
    Drawing::a4().auto(&styles).page(&(0..n).map(rectangle).collect::<String>())
}

/// `n` rectangles of one style with units: those of one size hold their connection rows between them.
pub(crate) fn with_units(n: usize) -> Drawing {
    rectangles(n, 997, &["IN".to_owned()])
}

/// `n` rectangles of [`GROUPS`] styles, each with a unit of its own: the connection rows of each are its own by it.
pub(crate) fn with_units_of_their_own(n: usize) -> Drawing {
    rectangles(n, 997, &(0..GROUPS).map(|k| format!("U{k}")).collect::<Vec<_>>())
}

fn property_row<'d>(shape: &'d Shape, name: &str) -> &'d Arc<Row> {
    let section = shape.sheet.section(&SectionKey::new("Property", None)).expect("the Shape Data of the group");
    section.rows.iter().find(|row| row.name.as_deref() == Some(name)).unwrap_or_else(|| panic!("no row {name}"))
}

/// The value and the unit of the one cell of a row, which holds no formula.
fn value(row: &Row) -> (Option<&str>, Option<&str>) {
    assert_eq!(row.cells.len(), 1);
    let cell = row.cells.get("Value").expect("the value of the row");
    assert_eq!(cell.formula, FormulaSlot::Absent);
    (cell.value.as_ref().map(diacraft_doc::Value::text), cell.unit.as_deref())
}

/// **An entry is charged what it keeps, and little more**: the figure for the entries of a page of Tasks is at least what they keep, by the law of the counted memory tests (whose table holds the
/// kind), and not the memory that its decode has let go of when it ends.
#[test]
fn the_entry_of_a_task_is_charged_little_more_than_it_keeps() {
    let (base, full) = measure("group_entry", GROUPS);
    let (charged, need) = (full.charged - base.charged, full.need() - base.need());
    let each = |bytes: u64| bytes / GROUPS as u64;
    assert!(charged <= need + MOST_BEYOND * GROUPS as u64, "an entry is charged {} bytes and keeps {}", each(charged), each(need));
}

/// The items of a thousand entries more, each: under a fortieth of the 4,000 items that a file of 5,000 Tasks has for each of them.
#[test]
fn a_thousand_entries_take_a_fortieth_of_what_a_task_may() {
    let items = |n: usize| page_of(1_200, n).read().1.work.docfile_items;
    let each = (items(1_200) - items(200)) / 1_000;
    assert!(each <= 100, "{each} items an entry");
}

/// The rows that the Tasks hold alike are one row of the drawing, and each keeps the rows of its own.
#[test]
fn tasks_hold_the_rows_they_say_alike_once() {
    let (doc, report) = page_of(300, 300).read();
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    let first = shape(&doc, 0, 0);
    for at in 1..300 {
        let task = shape(&doc, 0, at);
        for (name, ..) in ALIKE {
            assert!(Arc::ptr_eq(property_row(first, name), property_row(task, name)), "Task {at}: {name}");
        }
        assert_eq!(value(property_row(task, "BpmnId")), (Some(format!("t{at}").as_str()), Some("STR")));
    }
}

/// The entries of a file say what they said, cell for cell: each Task has its six rows in the order of the file with their values and units, its `ID`, and none of the points its entry took away.
#[test]
fn the_entries_of_a_file_give_each_group_its_rows_in_their_order() {
    let (doc, _): (Document, _) = page_of(40, 40).read();
    for at in 0..40 {
        let task = shape(&doc, 0, at);
        assert_eq!(task.id as usize, 2 * at + 1);
        assert!(task.sheet.section(&SectionKey::new("Connection", None)).is_none());
        let section = task.sheet.section(&SectionKey::new("Property", None)).expect("the Shape Data of the group");
        let said: Vec<_> = section.rows.iter().map(|row| (row.name.as_deref().unwrap_or_default(), value(row))).collect();
        let (id, name) = (format!("t{at}"), format!("Task {at}"));
        let own = [("BpmnId", (Some(id.as_str()), Some("STR"))), ("BpmnName", (Some(name.as_str()), Some("STR")))];
        let alike = ALIKE.map(|(name, value, unit)| (name, (Some(value), Some(unit))));
        assert_eq!(said, own.into_iter().chain(alike).collect::<Vec<_>>(), "Task {at}");
    }
}

/// Rectangles of one size that say the same units go on holding their connection rows between them, and one that says others has its own: each has the units it says.
#[test]
fn rectangles_that_say_the_same_units_hold_their_connection_rows_once() {
    let (doc, _) = rectangles(6, 1, &["IN".to_owned(), "FT".to_owned()]).read();
    let rows = |at: usize| shape(&doc, 0, at).sheet.section(&SectionKey::new("Connection", None)).expect("the connection rows of a rectangle");
    for (at, unit) in ["IN", "FT", "IN", "FT", "IN", "FT"].iter().enumerate() {
        assert!(Arc::ptr_eq(rows(at), rows(at % 2)), "rectangle {at}");
        let units: Vec<_> = rows(at).rows.iter().flat_map(|row| row.cells.values()).filter_map(|cell| cell.unit.as_deref()).collect();
        assert!(!units.is_empty() && units.iter().all(|said| said == unit), "rectangle {at}: {units:?}");
    }
    assert!(!Arc::ptr_eq(rows(0), rows(1)));
}

/// A row that says something else than the one of the entry before it is its own: by its value, by its unit, and by the order of its cells, which a save writes back.
#[test]
fn a_row_that_differs_in_anything_is_its_own() {
    let with = |rows: [&str; 2]| {
        let entry = |k: usize, row: &str| {
            format!(
                r#"<diacraft:group page="page1" name="Task.{k}"><diacraft:sheet><diacraft:Section N="Property">{row}</diacraft:Section></diacraft:sheet></diacraft:group>"#
            )
        };
        let mut drawing = page_of(2, 0);
        drawing.files.clear();
        drawing.files.push((PATH.to_owned(), file_of(&(entry(0, rows[0]) + &entry(1, rows[1]))).into_bytes()));
        let (doc, _) = drawing.read();
        Arc::ptr_eq(property_row(shape(&doc, 0, 0), "A"), property_row(shape(&doc, 0, 1), "A"))
    };
    let two = |first: &str, second: &str| {
        let cell = |name: &str| format!(r#"<diacraft:Cell N="{name}" V="1"/>"#);
        format!(r#"<diacraft:Row N="A">{}{}</diacraft:Row>"#, cell(first), cell(second))
    };
    assert!(with([&row("A", "1", "STR"), &row("A", "1", "STR")]));
    assert!(!with([&row("A", "1", "STR"), &row("A", "2", "STR")]));
    assert!(!with([&row("A", "1", "STR"), &row("A", "1", "BOOL")]));
    assert!(with([&two("Value", "Label"), &two("Value", "Label")]));
    assert!(!with([&two("Value", "Label"), &two("Label", "Value")]));
}
