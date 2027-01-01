use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Row, Section, Sheet, Text, TextPart, Value};

use crate::write::paragraphs::runs::{Rows, View, views};

fn number(value: f64) -> Value {
    Value::from_number(value).unwrap()
}

/// A section named `name` of one row for each of `rows`: its `IX` and its cells.
fn section(name: &str, rows: Vec<(u32, Vec<(&str, Value)>)>) -> Arc<Section> {
    let mut section = Section::new(name, None);
    for (ix, cells) in rows {
        let mut row = Row { ix: Some(ix), ..Row::default() };
        for (cell, value) in cells {
            row.cells.insert(CellName::new(cell), Cell::constant(value));
        }
        section.rows.push(Arc::new(row));
    }
    Arc::new(section)
}

/// The views of a text with one paragraph for each of `letters`, all on one row whose bullet `mark` is 10 points high, each paragraph on a `Character` row of its own with that size of letters.
fn bulleted(letters: &[f64], mark: &str) -> Vec<View> {
    let mut sheet = Sheet::default();
    let cells = vec![("Bullet", number(1.0)), ("BulletStr", Value::from_text(mark)), ("BulletFontSize", number(10.0 / 72.0))];
    sheet.sections.push(section("Paragraph", vec![(1, cells)]));
    sheet.sections.push(section("Character", (0..).zip(letters).map(|(ix, size)| (ix, vec![("Size", number(*size))])).collect()));
    let mut parts = vec![TextPart::Pp(1)];
    for ix in (0..).take(letters.len()) {
        let line = if ix as usize + 1 < letters.len() { "a\n" } else { "a" };
        parts.extend([TextPart::Cp(ix), TextPart::Chars(line.into())]);
    }
    let text = Arc::new(Text { parts, ..Default::default() });
    let mut steps = 0u64;
    let (mut characters, mut paragraphs) = (Rows::of(&sheet, false, &|_| None, &mut steps), Rows::of(&sheet, true, &|_| None, &mut steps));
    views(Some(&text), &mut characters, &mut paragraphs, &mut steps).unwrap()
}

/// A long list has one conversion of its row, not one for each paragraph: the copy would be as large as the row, for each of up to two million paragraphs.
#[test]
fn the_paragraphs_of_one_row_and_one_size_of_letters_share_one_conversion() {
    let views = bulleted(&[12.0 / 72.0, 12.0 / 72.0, 24.0 / 72.0, 12.0 / 72.0], "*");
    let pp: Vec<_> = views.iter().map(|view| view.pp.as_ref().unwrap()).collect();
    assert!(Arc::ptr_eq(pp[0], pp[1]) && Arc::ptr_eq(pp[0], pp[3]), "one copy for one row and one size");
    assert!(!Arc::ptr_eq(pp[0], pp[2]) && pp[0].key != pp[2].key, "another size of letters is another share");
}

/// Sizes of letters that all differ make a share each: the copies stop at a budget of bytes, and the paragraphs past it take the row as it is, in inches.
#[test]
fn the_conversions_of_a_large_row_stop_at_a_budget_of_bytes() {
    let letters: Vec<f64> = (1..=16).map(|k| f64::from(k) / 72.0).collect();
    let views = bulleted(&letters, &"x".repeat(1 << 20));
    let pp: Vec<_> = views.iter().map(|view| view.pp.as_ref().unwrap()).collect();
    let copies = pp.iter().filter(|props| props.key.contains("share~")).count();
    assert!((1..=4).contains(&copies), "{copies} copies of a row of 1 MiB");
    let kept: Vec<_> = pp.iter().filter(|props| !props.key.contains("share~")).collect();
    assert!(kept.windows(2).all(|two| Arc::ptr_eq(two[0], two[1])), "the rest share the row");
}
