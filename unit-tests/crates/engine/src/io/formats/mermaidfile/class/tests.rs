use diacraft_doc::{Document, Shape, TextPart, Value};

use super::draw_on;
use crate::stencil::Units;

const MM: f64 = 1.0 / 25.4;

/// The class.
const DUCK: &[u8] = b"classDiagram\nclass Duck{\n+String beakColor\n+swim()\n+quack() bool\n}";

fn start(units: Units) -> Document {
    crate::template::document("file.open", &crate::template::BLANK, crate::template::BLANK.start(units)).unwrap()
}

/// The drawing of `text` on a page of `units`.
fn drawn(text: &[u8], units: Units) -> Document {
    let diagram = diacraft_mermaid::read_class(text).unwrap();
    let (doc, imported) = draw_on(start(units), diagram, "d.mmd", 1 << 31).unwrap_or_else(|_| panic!("the drawing is made"));
    assert_eq!(imported.warning_count(), 0);
    doc
}

fn shapes(doc: &Document) -> Vec<&Shape> {
    doc.pages.get(0).unwrap().shapes.iter().map(|shape| &**shape).collect()
}

fn number(shape: &Shape, cell: &str) -> f64 {
    shape.sheet.cell(cell).and_then(|cell| cell.value.as_ref()).and_then(Value::number).unwrap()
}

fn text_of(shape: &Shape) -> String {
    shape
        .text
        .as_deref()
        .map(|text| {
            text.parts
                .iter()
                .filter_map(|part| match part {
                    TextPart::Chars(chars) => Some(&**chars),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default()
}

fn has_japanese_letters(shape: &Shape) -> bool {
    text_of(shape).chars().any(|c| ('\u{3040}'..='\u{30ff}').contains(&c) || ('\u{4e00}'..='\u{9fff}').contains(&c))
}

fn lang_id(shape: &Shape) -> Option<String> {
    let section = shape.sheet.sections.iter().find(|section| section.name.as_str() == "Character")?;
    let row = section.rows.iter().find(|row| row.ix == Some(0))?;
    row.cells.get("LangID").and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_owned())
}

#[test]
fn a_class_has_the_sizes_of_the_units_of_its_page() {
    for (units, width, height) in [(Units::Metric, 65.0 * MM, 33.1285 * MM), (Units::Us, 2.5, 1.28125)] {
        let doc = drawn(DUCK, units);
        let all = shapes(&doc);
        // The class, then its members and the separator.
        assert_eq!(all.len(), 5);
        assert!((number(all[0], "Width") - width).abs() < 1.0e-6, "{units:?}: {}", number(all[0], "Width"));
        assert!((number(all[0], "Height") - height).abs() < 1.0e-6, "{units:?}: {}", number(all[0], "Height"));
    }
}

/// `count` classes of two members, each related to the first: the times that values are worked out, and the drawing.
fn worked_out(count: usize) -> (u64, Document) {
    let text: String = (0..count).map(|n| format!("class C{n}{{\n+a{n}\n+b() int\n}}\nC0 --> C{n}\n")).collect();
    diacraft_calc::work::reset();
    let doc = drawn(format!("classDiagram\n{text}").as_bytes(), Units::Us);
    assert_eq!(shapes(&doc).len(), count * 4 + count);
    (diacraft_calc::work::commits(), doc)
}

#[test]
fn the_shapes_and_the_routes_are_each_worked_out_once() {
    // One for each master, which a drawing takes once however many shapes are made of it, one for the shapes, one for the routes and one for the page's size.
    for count in [2, 20] {
        let (commits, doc) = worked_out(count);
        assert_eq!(doc.masters.len(), 4, "a class, a member, a separator and a relation");
        assert!(commits <= 4 + 3, "{count} classes: {commits} commits");
    }
}

#[test]
fn every_japanese_text_of_a_class_diagram_has_a_language() {
    let doc = drawn("classDiagram\nA \"一つの\" --> \"複数の\" B : 出す".as_bytes(), Units::Us);
    let japanese: Vec<_> = shapes(&doc).into_iter().filter(|shape| has_japanese_letters(shape)).collect();
    assert_eq!(japanese.len(), 3, "{:?}", japanese.iter().map(|shape| text_of(shape)).collect::<Vec<_>>());
    for shape in japanese {
        assert_eq!(lang_id(shape).as_deref(), Some("ja-JP"), "{}", text_of(shape));
    }
}

#[test]
fn a_count_of_digits_or_marks_gets_no_language() {
    let doc = drawn("classDiagram\nA \"1\" --> \"*\" B : 出す".as_bytes(), Units::Us);
    let counts: Vec<_> = shapes(&doc).into_iter().filter(|shape| matches!(text_of(shape).as_str(), "1" | "*")).collect();
    assert_eq!(counts.len(), 2, "{:?}", counts.iter().map(|shape| text_of(shape)).collect::<Vec<_>>());
    for shape in counts {
        assert_eq!(lang_id(shape), None, "{}", text_of(shape));
    }
}

#[test]
fn a_class_diagram_with_no_count_has_the_languages_it_had() {
    let doc = drawn("classDiagram\nA --> B : 出す".as_bytes(), Units::Us);
    let japanese: Vec<_> = shapes(&doc).into_iter().filter(|shape| has_japanese_letters(shape)).collect();
    assert_eq!(japanese.len(), 1, "{:?}", japanese.iter().map(|shape| text_of(shape)).collect::<Vec<_>>());
    assert_eq!(lang_id(japanese[0]).as_deref(), Some("ja-JP"), "{}", text_of(japanese[0]));
}
