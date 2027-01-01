use super::super::*;
use super::{Beside, first_on, marks_of, put_marks, says_what, stretch_at};
use crate::ext::fingerprint::{PARAGRAPH_CELLS, RUN_CELLS};
use crate::ext::names::Gone;
use crate::write::runs_model::model_paragraphs;
use diacraft_doc::{Cell, CellName, RawNode, Row, Section, SectionKey, Sheet, Text, TextPart, Value};

fn chars(s: &str) -> TextPart {
    TextPart::Chars(Arc::from(s))
}

fn mark(name: &str) -> TextPart {
    TextPart::OdfRaw(Box::new(RawNode::Comment(Arc::from(name))))
}

fn text(parts: Vec<TextPart>) -> Text {
    Text { parts, ..Text::default() }
}

fn number(x: f64) -> Cell {
    Cell::constant(Value::from_number(x).expect("a finite number"))
}

fn row(ix: u32, cells: &[(&str, Cell)]) -> Row {
    let mut row = Row { ix: Some(ix), ..Row::default() };
    for (name, cell) in cells {
        row.cells.insert(CellName::new(name), cell.clone());
    }
    row
}

/// The parts of `carried` with the marks of `markup` put among them.
fn put(markup: Vec<TextPart>, carried: Vec<TextPart>) -> Vec<TextPart> {
    let (mut markup, mut carried) = (text(markup), text(carried));
    let marks = marks_of(&mut markup);
    assert!(!markup.parts.iter().any(|part| matches!(part, TextPart::OdfRaw(_))), "no mark is left behind");
    put_marks(&mut carried, marks);
    carried.parts
}

/// A mark stands after as many characters as it stood after in the markup, whatever markers the carried text has there.
#[test]
fn the_marks_of_the_markup_stand_among_the_carried_characters_where_they_stood() {
    let got = put(vec![chars("one "), mark("m"), chars("two")], vec![TextPart::Cp(1), chars("one two")]);
    assert_eq!(got, [TextPart::Cp(1), chars("one "), mark("m"), chars("two")]);
    let got = put(vec![chars("one"), mark("a"), mark("b"), chars("two")], vec![chars("one"), TextPart::Cp(2), chars("two")]);
    assert_eq!(got, [chars("one"), mark("a"), mark("b"), TextPart::Cp(2), chars("two")]);
    let got = put(vec![chars("one"), mark("end")], vec![chars("one")]);
    assert_eq!(got, [chars("one"), mark("end")]);
}

/// The markers that open a paragraph stay before the marks that open it.
#[test]
fn a_mark_that_opens_a_paragraph_stands_after_the_markers_that_open_it() {
    let got = put(
        vec![mark("first"), chars("a\n"), mark("second"), chars("b")],
        vec![TextPart::Cp(0), TextPart::Pp(0), chars("a\n"), TextPart::Pp(1), chars("b")],
    );
    assert_eq!(got, [TextPart::Cp(0), TextPart::Pp(0), mark("first"), chars("a\n"), TextPart::Pp(1), mark("second"), chars("b")]);
}

/// The characters a field shows are counted as the others are.
#[test]
fn a_mark_after_a_field_stays_after_it() {
    let field = || TextPart::Fld { ix: 0, text: Arc::from("12") };
    let got = put(vec![chars("n "), field(), mark("m"), chars("!")], vec![chars("n "), field(), TextPart::Cp(1), chars("!")]);
    assert_eq!(got, [chars("n "), field(), mark("m"), TextPart::Cp(1), chars("!")]);
}

/// The row carried says what the markup's does while each of its cells has the markup's value, or is off where the markup says nothing.
#[test]
fn a_carried_row_stands_for_the_markups_while_it_says_no_more() {
    let was = row(3, &[("Style", number(1.0)), ("Size", number(0.25))]);
    assert!(says_what(&RUN_CELLS, &row(0, &[("Style", number(1.0))]), Some(&was)));
    assert!(says_what(&RUN_CELLS, &row(0, &[("Style", number(1.0)), ("Strikethru", number(0.0))]), Some(&was)), "off, where the markup says nothing");
    assert!(!says_what(&RUN_CELLS, &row(0, &[("Style", number(2.0))]), Some(&was)), "another value");
    assert!(!says_what(&RUN_CELLS, &row(0, &[("Strikethru", number(1.0))]), Some(&was)), "on, where the markup says nothing");
    assert!(says_what(&RUN_CELLS, &row(0, &[("Font", number(4.0))]), Some(&was)), "a face by its place in the table");
    assert!(says_what(&RUN_CELLS, &row(0, &[]), None) && !says_what(&RUN_CELLS, &row(0, &[("Style", number(1.0))]), None));
}

/// No attribute says that a run names no face, so a carried row that says it does not stand for a row of the markup that names one.
#[test]
fn a_carried_row_with_no_face_does_not_stand_for_one_that_names_a_face() {
    let named = |cell: &str| row(1, &[(cell, Cell::constant(Value::from_text("Arial"))), ("Size", number(0.25))]);
    for cell in ["Font", "AsianFont", "ComplexScriptFont"] {
        let none = row(0, &[(cell, number(0.0)), ("Size", number(0.25))]);
        assert!(!says_what(&RUN_CELLS, &none, Some(&named(cell))), "{cell}");
        assert!(says_what(&RUN_CELLS, &none, Some(&row(1, &[("Size", number(0.25))]))), "{cell} over nothing");
        assert!(says_what(&RUN_CELLS, &row(0, &[(cell, number(4.0))]), Some(&named(cell))), "{cell} by its place in the table");
    }
}

fn sheet_of(name: &str, rows: Vec<Row>) -> Sheet {
    let mut section = Section::new(name, None);
    section.rows = rows.into_iter().map(Arc::new).collect();
    Sheet { sections: vec![Arc::new(section)], ..Sheet::default() }
}

/// The rows that DiaCraft's data holds are over the ones the markup gave, and a section it says is gone leaves none.
#[test]
fn the_carried_rows_are_those_of_the_data_and_else_those_of_the_markup() {
    let markup = sheet_of("Paragraph", vec![row(0, &[("HorzAlign", number(1.0))])]);
    let over = sheet_of("Paragraph", vec![row(0, &[("HorzAlign", number(2.0))])]);
    let value = |b: &Beside<'_>| {
        b.carried.map(|s| s.rows.first().and_then(|r| r.cells.get("HorzAlign")).and_then(|c| c.value.as_ref()).and_then(Value::number))
    };
    assert_eq!(value(&Beside::of("Paragraph", &PARAGRAPH_CELLS, &markup, (&over.sections, &[]))), Some(Some(2.0)));
    assert_eq!(value(&Beside::of("Paragraph", &PARAGRAPH_CELLS, &markup, (&[], &[]))), Some(Some(1.0)));
    let gone = [Gone::Section(SectionKey::new("Paragraph", None))];
    assert_eq!(value(&Beside::of("Paragraph", &PARAGRAPH_CELLS, &markup, (&[], &gone))), None);
}

/// Where a paragraph is on a row is looked for among the stretches between two places, a few at most.
#[test]
fn the_first_character_on_a_row_is_found_between_two_places() {
    let runs = text(vec![TextPart::Cp(1), chars("aa"), TextPart::Cp(2), chars("bb"), TextPart::Cp(1), chars("cc")]);
    let read = model_paragraphs(&runs, &mut 0).expect("a text the model reads");
    let para = &read.paras[0];
    assert_eq!(stretch_at(para, 3).map(|s| s.row), Some(2));
    assert_eq!(stretch_at(para, 6).map(|s| s.row), None, "past the end");
    assert_eq!(first_on(para, 1, (1, 6), 9), Some(1), "in the middle of the first");
    assert_eq!(first_on(para, 1, (2, 6), 9), Some(4));
    assert_eq!(first_on(para, 1, (2, 4), 9), None);
    assert_eq!(first_on(para, 1, (2, 6), 1), None, "one looked at");
}
