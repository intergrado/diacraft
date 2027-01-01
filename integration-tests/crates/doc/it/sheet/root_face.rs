//! Where the face and language cells that a writer adds to the root style stand among the cells a row holds. A file's order of cells is content:
//! a row that a DiaCraft writer made, read back with the cells taken out, is written as it was.
//!
//! Every input is built in code.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, CellPlace, Row, RowKey, Section, SectionKey, Sheet, Style, Value, root_face};

const FACE: [&str; 4] = ["Font", "AsianFont", "ComplexScriptFont", "LangID"];

/// A root whose `Character` row 0 holds `names`, read in that order.
fn read_in(names: &[&str]) -> Style {
    let mut row = Row { ix: Some(0), ..Row::default() };
    for name in names {
        row.cells.insert_read(CellName::new(name), Cell::constant(Value::from_text("1")));
    }
    let mut character = Section::new("Character", None);
    character.rows.push(Arc::new(row));
    let mut sheet = Sheet::default();
    sheet.sections.push(Arc::new(character));
    Style { id: 0, sheet: Arc::new(sheet), ..Style::default() }
}

/// The names of the cells of row 0 in the order a writer writes them.
fn written(style: &Style) -> Vec<String> {
    let row = style.sheet.section(&SectionKey::new("Character", None)).and_then(|section| section.row(&RowKey::Ix(0))).expect("row 0");
    row.cells.written(CellPlace::Row("Character")).iter().map(|(name, _)| name.as_str().to_owned()).collect()
}

/// The order in which a row that was never read, holding `names`, is written.
fn as_new(names: &[&str]) -> Vec<String> {
    let mut row = Row { ix: Some(0), ..Row::default() };
    for name in names {
        row.cells.insert(CellName::new(name), Cell::constant(Value::from_text("1")));
    }
    row.cells.written(CellPlace::Row("Character")).iter().map(|(name, _)| name.as_str().to_owned()).collect()
}

#[test]
fn cells_added_to_a_row_read_in_the_order_of_a_new_row_take_their_places_in_it() {
    let every = ["Size", "Color", "Style", "FontScale", "Font", "AsianFont", "ComplexScriptFont", "LangID"];
    let kept: Vec<String> = as_new(&every).into_iter().filter(|name| !FACE.contains(&name.as_str())).collect();
    let read: Vec<&str> = kept.iter().map(String::as_str).collect();
    let stated = root_face::stated(&read_in(&read), "en-US").expect("the four cells are lacking");
    assert_eq!(written(&stated), as_new(&every));
}

#[test]
fn cells_added_to_a_row_read_in_another_order_follow_the_cells_it_was_read_with() {
    let mut read: Vec<String> = as_new(&["Size", "Color", "Style", "FontScale"]);
    read.reverse();
    let read: Vec<&str> = read.iter().map(String::as_str).collect();
    let stated = root_face::stated(&read_in(&read), "en-US").expect("the four cells are lacking");
    assert_eq!(written(&stated).iter().take(read.len()).map(String::as_str).collect::<Vec<_>>(), read);
}
