use diacraft_doc::{Cell, CellName, Row, Value};

use super::*;
use crate::write::paragraphs::runs::row_props;

const NONE: Indents = Indents { left: false, first: false };
const BOTH: Indents = Indents { left: true, first: true };

fn row(cells: &[(&str, &str)]) -> Props {
    let mut row = Row::default();
    for (name, value) in cells {
        row.cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)));
    }
    let props = row_props(&row, true, &|_| None).unwrap().unwrap();
    std::sync::Arc::into_inner(props).unwrap()
}

/// The names of the attributes that a row writes on its paragraph's style.
fn written(row: &Props) -> Vec<&'static str> {
    row.ops.iter().map(|op| op.local).collect()
}

/// A change of the mark, its face or its size is the list's, and one of an indent is where the level states it. Every other cell is the paragraph's, and so is all of a row with no bullet.
#[test]
fn what_changed_of_a_row_is_the_lists_or_the_paragraphs() {
    let old = [("Bullet", "1"), ("BulletStr", "●"), ("HorzAlign", "0"), ("IndLeft", "0.5"), ("IndFirst", "-0.25")];
    let with = |name: &str, value: &str| {
        let mut cells: Vec<(&str, String)> = old.iter().filter(|(n, _)| *n != name).map(|(n, v)| (*n, (*v).to_owned())).collect();
        cells.push((name, value.to_owned()));
        row(&cells.iter().map(|(n, v)| (*n, v.as_str())).collect::<Vec<_>>())
    };
    let old_row = row(&old);
    let same = |new: &Props, level: Indents| list_part_same(Some(&old_row), Some(new), level);
    for (name, value) in [("HorzAlign", "2"), ("Flags", "1"), ("IndRight", "1"), ("SpBefore", "0.1"), ("SpAfter", "0.1"), ("SpLine", "-1.5")] {
        assert!(same(&with(name, value), BOTH), "{name} is the paragraph's");
    }
    for (name, value) in [("Bullet", "0"), ("BulletStr", "○"), ("BulletFont", "Mark Sans"), ("BulletFontSize", "0.2")] {
        assert!(!same(&with(name, value), NONE), "{name} is the list's");
    }
    let (left, first) = (with("IndLeft", "0.75"), with("IndFirst", "0"));
    assert_eq!(
        [same(&left, NONE), same(&left, Indents { left: true, first: false }), same(&left, Indents { left: false, first: true })],
        [true, false, true]
    );
    assert_eq!(
        [same(&first, NONE), same(&first, Indents { left: true, first: false }), same(&first, Indents { left: false, first: true })],
        [true, true, false]
    );
    // An empty character of its own is the table's mark, and the number 0 is no face.
    assert!(list_part_same(Some(&row(&[("Bullet", "3")])), Some(&row(&[("Bullet", "3"), ("BulletStr", ""), ("BulletFont", "0")])), BOTH));
    let plain = row(&[("HorzAlign", "1"), ("IndLeft", "0.5")]);
    assert!(list_part_same(Some(&plain), None, BOTH) && !list_part_same(Some(&plain), Some(&old_row), BOTH));
}

/// The style of a line with a bullet says the indents that its level does not state, and a plain line's says its own whatever the level states.
#[test]
fn a_line_writes_the_indents_its_level_leaves_to_it() {
    let bulleted = row(&[("Bullet", "1"), ("HorzAlign", "0"), ("IndLeft", "0.5"), ("IndFirst", "-0.25")]);
    assert_eq!(written(&paragraph_part(&bulleted, BOTH)), ["text-align"]);
    assert_eq!(written(&paragraph_part(&bulleted, Indents { left: true, first: false })), ["text-align", "text-indent"]);
    let own = paragraph_part(&bulleted, NONE);
    let mut names = written(&own);
    names.sort_unstable();
    assert_eq!(names, ["margin-left", "text-align", "text-indent"]);
    assert_ne!(own.key, paragraph_part(&bulleted, BOTH).key, "one row under two levels is two styles");
    let plain = row(&[("IndLeft", "0.5")]);
    assert_eq!(paragraph_part(&plain, BOTH), plain);
}
