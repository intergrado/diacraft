use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Owner, RowKey, SectionKey, Shape, Sheet, Text, TextPart, Value};

use crate::draw::page_mut;
use crate::formatting::{TextFormat, format_text};

/// A document with one shape, 1, whose text is one run in row 0, with a `Style` cell of `style` when one is given.
fn document(style: Option<&str>) -> Document {
    let mut doc = Document::new_blank();
    let mut shape = Shape::new(1);
    if let Some(style) = style {
        let mut sheet = Sheet::default();
        sheet.set_cell(&CellAddr::in_row("Character", None, RowKey::Ix(0), "Style"), Cell::constant(Value::from_text(style))).unwrap();
        shape.sheet = Arc::new(sheet);
    }
    shape.text = Some(Arc::new(Text { parts: vec![TextPart::Cp(0), TextPart::Chars("abc".into())], ..Default::default() }));
    page_mut(&mut doc, 1).unwrap().shapes.push(Arc::new(shape));
    doc
}

/// The `Style` of the shape's `Character` row 0.
fn style_of(doc: &Document) -> f64 {
    let shape = doc.shape(&doc.find_shape(Owner::Page(1), 1).unwrap()).unwrap();
    let row = shape.sheet.section(&SectionKey::new("Character", None)).and_then(|s| s.rows.first().cloned()).unwrap();
    row.cells.get("Style").and_then(|c| c.value.as_ref()).and_then(Value::number).unwrap()
}

fn apply(doc: &mut Document, format: TextFormat) {
    format_text(doc, 1, &[1], None, &format).unwrap();
}

#[test]
fn bold_on_a_plain_text_sets_both_bold_bits_and_off_clears_them() {
    let mut doc = document(None);
    apply(&mut doc, TextFormat { bold: Some(true), ..TextFormat::default() });
    assert_eq!(style_of(&doc), 17.0, "bold sets bit 1 and the complex script bold bit 16");
    apply(&mut doc, TextFormat { bold: Some(false), ..TextFormat::default() });
    assert_eq!(style_of(&doc), 0.0, "bold off clears bit 1 and bit 16");
}

#[test]
fn bold_on_a_bold_style_sets_the_complex_script_bit() {
    let mut doc = document(Some("1"));
    apply(&mut doc, TextFormat { bold: Some(true), ..TextFormat::default() });
    assert_eq!(style_of(&doc), 17.0, "bold on a Style of 1 adds the complex script bold bit");
}

#[test]
fn bold_off_a_bold_style_clears_both_bold_bits() {
    let mut doc = document(Some("17"));
    apply(&mut doc, TextFormat { bold: Some(false), ..TextFormat::default() });
    assert_eq!(style_of(&doc), 0.0, "bold off clears bit 1 and bit 16");
}

#[test]
fn italic_sets_both_italic_bits() {
    let mut doc = document(None);
    apply(&mut doc, TextFormat { italic: Some(true), ..TextFormat::default() });
    assert_eq!(style_of(&doc), 34.0, "italic sets bit 2 and the complex script italic bit 32");
}

#[test]
fn bold_and_italic_set_both_pairs_of_style_bits() {
    let mut doc = document(None);
    apply(&mut doc, TextFormat { bold: Some(true), italic: Some(true), ..TextFormat::default() });
    assert_eq!(style_of(&doc), 51.0, "bold and italic set bits 1, 16, 2 and 32");
}

#[test]
fn underline_keeps_the_bold_pair_of_a_style() {
    let mut doc = document(Some("17"));
    apply(&mut doc, TextFormat { underline: Some(true), ..TextFormat::default() });
    assert_eq!(style_of(&doc), 21.0, "underline adds bit 4 and keeps bits 1 and 16");
    apply(&mut doc, TextFormat { underline: Some(false), ..TextFormat::default() });
    assert_eq!(style_of(&doc), 17.0, "underline off clears bit 4 and keeps bits 1 and 16");
}

#[test]
fn the_cells_of_a_line_that_each_call_is_to_write() {
    use super::line_cells;
    let (on, off) = (Some(true), Some(false));
    // Whether the double cell is on, the single key, the double key: the single cell and the double cell to write.
    for (doubled, single, double, want) in [
        (false, None, None, (None, None)),
        (true, None, None, (None, None)),
        (false, on, None, (on, off)),
        (true, on, None, (on, off)),
        (false, None, on, (off, on)),
        (true, None, on, (off, on)),
        (false, off, None, (off, None)),
        (true, off, None, (None, None)),
        (false, None, off, (None, off)),
        (true, None, off, (off, off)),
        (false, off, off, (off, off)),
        (true, off, off, (off, off)),
    ] {
        assert_eq!(line_cells(doubled, single, double), want, "doubled {doubled}, {single:?}, {double:?}");
    }
}
