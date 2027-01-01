//! **The rows of a text that hold the default values of their cells**: a style sheet gives a run every cell of its row, as a VSDX file's does, and a format of a part of the words
//! gives each run a row with all of them. No attribute of the drawing says a transparency of 0, a size of its own for complex scripts or a face that is none, so the rows ride in DiaCraft's data.

use diacraft_doc::Document;
use diacraft_testkit::package::VsdxBuilder;
use serde_json::json;

use super::super::{Trip, page, rect, root_style};
use crate::run;

/// Every cell of a run's row, each at its default but for the face and the size.
const ROW: [(&str, &str); 17] = [
    ("Font", "Calibri"),
    ("Color", "0"),
    ("Style", "0"),
    ("Case", "0"),
    ("Pos", "0"),
    ("FontScale", "1"),
    ("Size", "0.1666666666666667"),
    ("DblUnderline", "0"),
    ("Overline", "0"),
    ("Strikethru", "0"),
    ("DoubleStrikethrough", "0"),
    ("Letterspace", "0"),
    ("ColorTrans", "0"),
    ("AsianFont", "0"),
    ("ComplexScriptFont", "0"),
    ("ComplexScriptSize", "-1"),
    ("LangID", "en-US"),
];

/// A drawing of one rectangle with words, whose style sheet holds `row`.
fn drawn(row: &[(&str, &str)]) -> Vec<u8> {
    let cells: String = row.iter().map(|(name, value)| format!(r#"<Cell N="{name}" V="{value}"/>"#)).collect();
    let style = root_style(&format!(r#"<Section N="Character"><Row IX="0">{cells}</Row></Section>"#));
    VsdxBuilder::new().styles(&style).page(page("", &rect(1, 4.0, 5.0))).build()
}

/// The cells of each row of the runs of the shape 1 of the first page, in the order of their names.
fn rows(doc: &Document) -> Vec<Vec<(String, String)>> {
    let shape = doc.pages.get(0).unwrap().shapes.iter().find(|shape| shape.id == 1).unwrap();
    let runs = shape.sheet.sections.iter().find(|section| section.name.as_str() == "Character").expect("the shape has rows of runs");
    let cells = |row: &diacraft_doc::Row| {
        let mut cells: Vec<(String, String)> =
            row.cells.iter().filter_map(|(name, cell)| Some((name.as_str().to_owned(), cell.value.as_ref()?.text().to_owned()))).collect();
        cells.sort();
        cells
    };
    runs.rows.iter().map(|row| cells(row)).collect()
}

#[test]
fn a_partly_formatted_text_keeps_the_default_cells_of_its_rows() {
    let trip = Trip::of(&drawn(&ROW));
    let mut s = trip.open();
    run(&mut s, "shape.set_text", json!({ "id": 1, "text": "gamma delta epsilon" }));
    run(&mut s, "text.format", json!({ "ids": [1], "start": 2, "end": 7, "bold": true }));
    let session = rows(s.document().unwrap());
    assert_eq!(session.iter().map(Vec::len).collect::<Vec<_>>(), [ROW.len(); 3], "each run has a row with every cell");
    run(&mut s, "file.save", json!({}));
    assert_eq!(rows(&trip.after()), session, "the file opened again has the rows of the session");
}
