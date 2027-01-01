//! By what a drawing measures its lines, on the document element (`docs/diacraft-format.md` 3.3).

use diacraft_doc::{Document, LineMeasure};

use crate::model::model_util::{pack, round_trip};

fn drawing(line_measure: LineMeasure) -> Document {
    Document { line_measure, ..Document::new_blank() }
}

/// The start tag of the document element.
fn head(doc: &Document) -> String {
    let text = String::from_utf8(pack(doc).document).unwrap();
    let from = text.find("<diacraft:document").unwrap_or(0);
    text[from..].split('>').next().unwrap_or_default().to_owned()
}

#[test]
fn a_drawing_measured_by_the_font_says_so_and_one_measured_by_the_size_says_nothing() {
    let (font, size) = (drawing(LineMeasure::Font), drawing(LineMeasure::Size));
    assert!(head(&font).ends_with(r#" title="Untitled" line-height="font""#), "{}", head(&font));
    assert!(!head(&size).contains("line-height"));
    assert_eq!(round_trip(&font), font);
    assert_eq!(round_trip(&size), size);
}
