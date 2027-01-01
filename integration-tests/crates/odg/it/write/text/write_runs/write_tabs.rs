//! The tab stops that a save writes into the paragraph styles: a row for each paragraph, the stops of a style sheet, and both ways of reading the file back.

use std::ops::ControlFlow;
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Shape, TextPart, Value};
use diacraft_odg::{Limits, read, read_frame, read_parts};

use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, open, part, real, shape_mut};
use crate::write::text::write_runs::{chars, id_of, row_cell, set_parts, set_row, shape, the_shape};

fn opened() -> Open {
    open(&Drawing::a4().page(&shape("x", "1cm", "<text:p>zero</text:p>")))
}

/// Saves the drawing, saves it again with no edit and the same bytes, and gives the file.
#[track_caller]
fn saved(o: &Open) -> Vec<u8> {
    let first = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("the save was refused: {e}"));
    let again = real(&o.doc, &first.bytes, &first.index).unwrap_or_else(|e| panic!("the second save was refused: {e}"));
    assert!(!again.edited && again.bytes == first.bytes, "the second save is no edit");
    first.bytes
}

/// Two paragraphs, the second on the stops of row 1, the first with an indent of 1 in.
fn two_paragraphs() -> Open {
    let mut o = opened();
    set_row(&mut o, "Paragraph", 0, &[("IndLeft", 1.0)]);
    set_row(&mut o, "Tabs", 0, &[("Position0", 2.0), ("Alignment0", 0.0)]);
    set_row(&mut o, "Tabs", 1, &[("Position0", 3.0), ("Alignment0", 1.0)]);
    set_parts(&mut o, vec![chars("a\tb\n"), TextPart::Tp(1), chars("c\td")]);
    o
}

/// The stops of the two rows of [`two_paragraphs`], as each of them is read back.
#[track_caller]
fn assert_rows(shape: &Shape) {
    assert_eq!(shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Tabs").count(), 1, "one section of stops");
    let rows = shape.sheet.sections.iter().find(|s| s.name.as_str() == "Tabs").map(|s| s.rows.len());
    assert_eq!(rows, Some(2), "each row once");
    assert_eq!(row_cell(shape, "Tabs", 0, "Position0"), Some(2.0));
    assert_eq!(row_cell(shape, "Tabs", 1, "Position0"), Some(3.0));
    assert_eq!(row_cell(shape, "Tabs", 1, "Alignment0"), Some(1.0));
}

#[test]
fn odg_tab_stops_each_paragraph_has_those_of_its_row_and_both_ways_of_reading_give_the_rows_once() {
    let o = two_paragraphs();
    let bytes = saved(&o);
    let content = part(&bytes, "content.xml");
    // The indent of 2.54 cm is taken off the places.
    for stops in [
        r#"<style:tab-stops><style:tab-stop style:position="2.54cm"/></style:tab-stops>"#,
        r#"<style:tab-stops><style:tab-stop style:position="5.08cm" style:type="center"/></style:tab-stops>"#,
    ] {
        assert!(content.contains(stops), "{content}");
    }
    let (doc, report) = read(&bytes, &Limits::default()).unwrap();
    assert_eq!(report.kept("paragraph_tabs"), 0, "{content}");
    assert_rows(the_shape(&doc));

    let (frame, _) = read_frame(&bytes, &Limits::default()).unwrap();
    let mut shapes: Vec<Arc<Shape>> = Vec::new();
    let parts = read_parts(&bytes, &Limits::default(), &frame, 1 << 20, &mut |read| {
        shapes.extend(read.shapes.iter().cloned());
        ControlFlow::Continue(())
    })
    .unwrap();
    assert_eq!(parts.kept("paragraph_tabs"), 0, "{content}");
    assert_rows(shapes.iter().find(|s| s.name.as_deref() == Some("x")).unwrap());
}

#[test]
fn odg_tab_stops_and_default_distance_are_written_again_when_the_row_changes() {
    let mut o = opened();
    set_row(&mut o, "Tabs", 0, &[("Position0", 1.0), ("Alignment0", 2.0)]);
    set_parts(&mut o, vec![chars("a\tb")]);
    let bytes = saved(&o);
    let (doc, index) = {
        let (doc, report) = read(&bytes, &Limits::default()).unwrap();
        (doc, report.index)
    };
    let mut o = Open { doc, bytes, index };
    let id = id_of(&o.doc);
    let sheet = Arc::make_mut(&mut shape_mut(&mut o.doc, 0, id).sheet);
    sheet.sections.retain(|section| section.name.as_str() != "Tabs");
    set_row(&mut o, "Tabs", 0, &[("Position0", 2.0), ("Alignment0", 3.0)]);
    let content = part(&saved(&o), "content.xml");
    assert!(content.contains(r#"<style:tab-stop style:position="5.08cm" style:type="char" style:char="."/>"#), "{content}");
    assert!(!content.contains(r#"style:position="2.54cm""#), "{content}");
}

#[test]
fn odg_tab_stops_default_distance_is_written_into_the_style_that_a_paragraph_has() {
    let style = r#"<style:style style:name="P1" style:family="paragraph"><style:paragraph-properties fo:text-align="center"/></style:style>"#;
    let mut o = open(&Drawing::a4().auto(style).page(&shape("x", "1cm", r#"<text:p text:style-name="P1">a<text:tab/>b</text:p>"#)));
    for (inches, written) in [(1.0, "2.54cm"), (2.0, "5.08cm")] {
        let id = id_of(&o.doc);
        let sheet = Arc::make_mut(&mut shape_mut(&mut o.doc, 0, id).sheet);
        sheet.cells.insert(CellName::new("DefaultTabStop"), Cell::constant(Value::from_number(inches).unwrap()));
        let bytes = saved(&o);
        let content = part(&bytes, "content.xml");
        assert!(content.contains(&format!(r#"style:tab-stop-distance="{written}""#)), "{content}");
        let (doc, report) = read(&bytes, &Limits::default()).unwrap();
        o = Open { doc, bytes, index: report.index };
    }
}
