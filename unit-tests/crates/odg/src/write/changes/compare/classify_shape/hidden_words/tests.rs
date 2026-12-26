use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Row, Section, Shape, ShapeType, Text, TextPart, Value};

use super::{emptied, first_row, has_no_place};

fn chars(text: &str) -> TextPart {
    TextPart::Chars(Arc::from(text))
}

/// A shape whose text has `parts`, with a `Paragraph` row for each of `bullets`, whose `Bullet` it is.
fn shape(parts: Vec<TextPart>, bullets: &[&str]) -> Shape {
    let mut shape = Shape::new(1);
    shape.text = Some(Arc::new(Text { parts, ..Text::default() }));
    let mut rows = Section::new("Paragraph", None);
    for (ix, bullet) in (0..).zip(bullets) {
        let mut row = Row { ix: Some(ix), ..Row::default() };
        row.cells.insert(CellName::new("Bullet"), Cell::constant(Value::from_text(bullet)));
        rows.rows.push(Arc::new(row));
    }
    Arc::make_mut(&mut shape.sheet).sections.push(Arc::new(rows));
    shape
}

#[test]
fn the_first_paragraph_is_on_the_row_in_force_where_it_ends() {
    let cases = [
        (vec![chars("one")], 0),
        (vec![TextPart::Pp(2), chars("one\ntwo")], 2),
        (vec![chars("one"), TextPart::Pp(1), chars("\n"), TextPart::Pp(2), chars("two")], 1),
        (vec![chars("one\r"), TextPart::Pp(3), chars("two")], 0),
        (Vec::new(), 0),
    ];
    for (parts, row) in cases {
        assert_eq!(first_row(&shape(parts.clone(), &[])), row, "{parts:?}");
    }
}

#[test]
fn the_text_that_is_left_has_no_character_and_the_row_of_the_first_paragraph() {
    let full = shape(vec![TextPart::Pp(1), chars("one\n"), TextPart::Pp(0), chars("two")], &["1", "0"]);
    let left = emptied(&full);
    assert_eq!(left.text.map(|text| text.parts.clone()), Some(vec![TextPart::Pp(1)]));
    assert_eq!((left.id, left.sheet), (full.id, full.sheet), "all else is the shape's");
}

#[test]
fn a_line_of_a_list_leaves_no_line_whose_mark_is_drawn() {
    assert!(emptied(&shape(vec![chars("one\n"), TextPart::Pp(1), chars("two")], &["1", "0"])).text.is_none());
}

#[test]
fn only_a_foreign_shape_that_shows_no_picture_has_no_place_for_words() {
    let plain = shape(vec![chars("one")], &[]);
    assert!(!has_no_place(&plain, &plain), "a shape of the drawing");
    let object = Shape { kind: ShapeType::Foreign, ..plain.clone() };
    assert!(has_no_place(&object, &object) && has_no_place(&plain, &object), "a foreign shape with no picture");
}
