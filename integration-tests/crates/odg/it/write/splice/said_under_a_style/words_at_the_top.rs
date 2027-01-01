//! **Words that stand at the top because no style names their place**: a save that puts DiaCraft's data on their shape's style names that place, so that no data a save writes
//! there can move them when the file is read again.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Value};

use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, open, open_bytes, part, real, shape_mut};

const SHAPE: &str =
    r#"<draw:rect draw:style-name="gr1" svg:x="2cm" svg:y="2cm" svg:width="4cm" svg:height="6cm"><text:p>Alpha beta</text:p></draw:rect>"#;

fn drawing() -> Open {
    let own = r#"<style:style style:name="gr1" style:family="graphic"><style:graphic-properties draw:fill="none"/></style:style>"#;
    open(&Drawing::a4().auto(own).page(SHAPE))
}

/// The shape's own `VerticalAlign`.
fn place(file: &Open) -> Option<f64> {
    file.doc.pages.get(0).unwrap().shapes.get(0).unwrap().sheet.cell("VerticalAlign")?.value.as_ref()?.number()
}

#[test]
fn words_at_the_top_stay_there_when_a_save_puts_data_on_their_shape() {
    let mut file = drawing();
    assert_eq!(place(&file), Some(0.0), "as read");
    let id = file.doc.pages.get(0).unwrap().shapes.get(0).unwrap().id;
    let note = Cell::constant(Value::from_text("note"));
    Arc::make_mut(&mut shape_mut(&mut file.doc, 0, id).sheet).cells.insert(CellName::new("Comment"), note);
    let saved = real(&file.doc, &file.bytes, &file.index).unwrap_or_else(|e| panic!("{e}")).bytes;
    let content = part(&saved, "content.xml");
    assert!(content.contains("diacraft:cells="), "the data is there: {content}");
    assert!(content.contains(r#"draw:textarea-vertical-align="top""#), "{content}");
    assert_eq!(place(&open_bytes(saved)), Some(0.0));
}
