use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Row, RowKey, Section, Shape, Text, TextPart, Value};

use super::{MAX_MEMBERS, MAX_ROWS, MAX_SECTIONS, covers, hold_less_than, is_of_a_size};

fn holding(cells: &[&str], rows: &[&str], text: bool) -> Shape {
    let mut shape = Shape::new(1);
    let sheet = Arc::make_mut(&mut shape.sheet);
    for name in cells {
        sheet.set_cell(&CellAddr::direct(name), Cell::constant(Value::from_text("1"))).unwrap();
    }
    for name in rows {
        sheet.set_cell(&CellAddr::in_row("User", None, RowKey::name(name), "Value"), Cell::constant(Value::from_text("1"))).unwrap();
    }
    shape.text = text.then(|| Arc::new(Text { parts: vec![TextPart::Chars(Arc::from("x"))], ..Text::default() }));
    shape
}

#[test]
fn a_part_covers_a_master_that_holds_nothing_it_lacks() {
    let part = holding(&["Width", "Height"], &["a", "b"], false);
    for (master, covered) in [
        (holding(&["Width"], &["b"], false), true),
        (holding(&[], &[], false), true),
        (holding(&["Width", "LineWeight"], &["b"], false), false),
        (holding(&["Width"], &["c"], false), false),
        (holding(&["Width"], &["a"], true), false),
    ] {
        assert_eq!(covers(&part, &master), covered, "{master:?}");
    }
}

#[test]
fn a_master_that_holds_less_than_a_part_is_covered_by_it_and_keeps_what_both_hold() {
    let part = holding(&["Width", "Height"], &["a", "b"], false);
    let mut master = holding(&["Width", "LineWeight"], &["b", "c"], true);
    hold_less_than(&mut master, &part);
    assert!(covers(&part, &master));
    assert_eq!(master, holding(&["Width"], &["b"], false));
}

/// A file may hold a master of any size under the name of DiaCraft's: it is then another program's, and no part is compared with it.
#[test]
fn a_master_of_more_than_diacraft_makes_is_none_of_its_own() {
    let mut shape = holding(&["Width"], &["a"], false);
    assert!(is_of_a_size(&shape));
    let mut long = Section::new("Property", None);
    for n in 0..=MAX_ROWS {
        long.append_row(Arc::new(Row { name: Some(Arc::from(format!("r{n}"))), ..Row::default() }));
    }
    Arc::make_mut(&mut shape.sheet).sections.push(Arc::new(long));
    assert!(!is_of_a_size(&shape), "too many rows");
    let mut many = holding(&[], &[], false);
    for n in 0..=u32::try_from(MAX_SECTIONS).unwrap() {
        Arc::make_mut(&mut many.sheet).sections.push(Arc::new(Section::new("Geometry", Some(n))));
    }
    assert!(!is_of_a_size(&many), "too many sections");
    let mut twice = holding(&[], &["a"], false);
    Arc::make_mut(&mut twice.sheet).sections.push(Arc::new(Section::new("User", None)));
    assert!(!is_of_a_size(&twice), "two sections of one name");
    // The members count too: how many there are, and what each holds.
    let with = |members: Vec<Shape>| Shape { children: members.into_iter().map(Arc::new).collect(), ..holding(&["Width"], &["a"], false) };
    assert!(is_of_a_size(&with(vec![holding(&["Width"], &["a"], false); MAX_MEMBERS])));
    assert!(!is_of_a_size(&with(vec![Shape::new(6); MAX_MEMBERS + 1])), "too many members");
    for (what, member) in [("a long member", &shape), ("a member of many sections", &many), ("a member with its own", &with(vec![Shape::new(7)]))] {
        assert!(!is_of_a_size(&with(vec![member.clone()])), "{what}");
    }
}
