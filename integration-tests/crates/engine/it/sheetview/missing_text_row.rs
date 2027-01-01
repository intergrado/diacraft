//! A row that the text of a shape makes is refused in the words of `text.format`.

use diacraft_testkit::build::ShapeBuilder;
use serde_json::json;

use super::sheet_write::{one_shape, refused};

/// A row that the text makes is refused with the words of `text.format`, not with advice to add the row.
#[test]
fn a_missing_row_of_the_text_is_refused_with_the_words_of_text_format() {
    let mut s = one_shape(ShapeBuilder::new(10).text("hello"));
    for cell in ["Char.Size[2]", "Para.HorzAlign[3]"] {
        let e = refused(&mut s, "sheet.set_cell", json!({"id": 10, "cell": cell, "formula": "1"}));
        assert!(e.contains("format the text instead (text.format)"), "{cell}: {e}");
    }
}
