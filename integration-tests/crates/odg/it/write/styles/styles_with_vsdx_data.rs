//! Style sheets that hold data of a VSDX file beside their cells: the places of the cells that stood after a section, an event handler, an attribute. No markup of an `.odg` says
//! it, so DiaCraft's document file carries it, and the save that checks the style sheets it wrote finds each as the drawing has it.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Links, RawAttrs, Row, Section, Sheet, Style, Value};
use diacraft_odg::{Limits, WriteOptions, read, write_with};

use crate::support::carry_model::{kept, raw_node, rest};
use crate::write::model::document::model_write::blank;
use crate::write::plan::write_core::{open_bytes, real};

fn constant(text: &str) -> Cell {
    Cell::constant(Value::from_text(text))
}

/// Puts a theme's number and a gradient of one stop in `sheet`, as a VSDX file holds them that has the cell after the section.
fn fill(sheet: &mut Sheet) {
    let mut stops = Section::new("FillGradient", None);
    let cells = ["GradientStopColor", "GradientStopColorTrans", "GradientStopPosition"].map(|name| (name, constant("0")));
    stops.append_row(Row::indexed(0, None, cells.to_vec()));
    sheet.sections.push(Arc::new(stops));
    sheet.cells.insert(CellName::new("ThemeIndex"), constant("33"));
}

/// Puts `data` beside the cells of the root style of a drawing, and of one after it.
fn drawing(data: impl Fn(&mut Sheet)) -> Document {
    let mut doc = blank(2);
    let mut own = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    let root = Arc::make_mut(&mut Arc::make_mut(doc.styles.get_mut(0).unwrap()).sheet);
    for sheet in [root, &mut own] {
        fill(sheet);
        data(sheet);
    }
    doc.styles.push(Arc::new(Style { id: 1, name: Some("Box".into()), name_u: Some("Box".into()), sheet: Arc::new(own), ..Style::default() }));
    doc
}

fn assert_same_styles(back: &Document, wanted: &Document, what: &str) {
    assert_eq!(back.styles.len(), wanted.styles.len(), "{what}");
    for (at, (back, wanted)) in back.styles.iter().zip(wanted.styles.iter()).enumerate() {
        assert_eq!(back.sheet, wanted.sheet, "{what}: style sheet {at}");
    }
}

/// The drawing is saved, and what the style sheets hold beside their cells is there when the file is read. A save with no change is no edit, and one after a shape moved keeps it.
#[test]
fn what_a_vsdx_file_holds_beside_the_cells_of_a_style_sheet_is_in_the_file() {
    let place = |sheet: &mut Sheet| sheet.ext.make_mut().vsdx = rest(vec![("CellPlaces", kept(&[("ThemeIndex", "1")], Vec::new()))]);
    let handler = |sheet: &mut Sheet| sheet.passthrough.push(1, raw_node("Trigger", &[("N", "RecalcColor")], Vec::new()));
    let attribute = |sheet: &mut Sheet| sheet.raw = RawAttrs::from_pairs([("Hint", "h")]);
    let all = |sheet: &mut Sheet| [&place as &dyn Fn(&mut Sheet), &handler, &attribute].into_iter().for_each(|data| data(sheet));
    for (what, doc) in
        [("the place of a cell", drawing(place)), ("an event handler", drawing(handler)), ("an attribute", drawing(attribute)), ("all", drawing(all))]
    {
        let saved = write_with(&doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{what}: not saved: {e}"));
        let opened = open_bytes(saved.bytes);
        assert_same_styles(&opened.doc, &doc, what);
        let untouched = real(&opened.doc, &opened.bytes, &opened.index).unwrap();
        assert!(!untouched.edited && untouched.bytes == opened.bytes, "{what}: a save with no change is no edit");
        let mut moved = opened.doc.clone();
        let shape = Arc::make_mut(Arc::make_mut(moved.pages.get_mut(0).unwrap()).shapes.get_mut(0).unwrap());
        Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("PinX"), constant("2.5").with_unit("IN"));
        let after = real(&moved, &opened.bytes, &opened.index).unwrap();
        assert!(after.edited, "{what}: the shape moved");
        assert_same_styles(&read(&after.bytes, &Limits::default()).unwrap().0, &doc, what);
    }
}
