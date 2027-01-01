use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, FormulaSlot, Lookup, Row, RowKey, Section, Shape, Text, TextPart, Value};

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

/// A part and its master as a lane is one: two cells of the sheet, a row of it, and a geometry with a cell of its own and a row of the type `kind`.
fn lane(kind: Option<&str>) -> Shape {
    let mut shape = holding(&["Width", "TxtWidth"], &["a"], false);
    let mut geometry = Section::new("Geometry", Some(0));
    geometry.cells.put("NoFill", Cell::number(0.0));
    geometry.append_row(Row::indexed(2, kind, vec![("X", Cell::number(0.0))]));
    Arc::make_mut(&mut shape.sheet).sections.push(Arc::new(geometry));
    shape
}

/// The shape with the cell at `at` written as inherited (`F="Inh"`), as another program may write one, with the value it cached when `cached`.
fn inheriting(mut shape: Shape, at: &CellAddr, cached: bool) -> Shape {
    let value = cached.then(|| Value::from_text("1"));
    Arc::make_mut(&mut shape.sheet).set_cell(at, Cell::inherited(value)).unwrap();
    shape
}

/// A cell of the sheet, of a row of it, of a row of a section and of a section.
fn places() -> [CellAddr; 4] {
    [
        CellAddr::direct("TxtWidth"),
        CellAddr::in_row("User", None, RowKey::name("a"), "Value"),
        CellAddr::in_row("Geometry", Some(0), RowKey::Ix(2), "X"),
        CellAddr::in_section("Geometry", Some(0), "NoFill"),
    ]
}

/// A cell with `F="Inh"` has the name and not the content, which is the master's: a part that holds it so is not one that could do without its master.
#[test]
fn a_part_with_a_cell_written_as_inherited_does_not_cover_a_master_that_holds_it() {
    let master = lane(Some("LineTo"));
    assert!(covers(&lane(Some("LineTo")), &master), "all cells its own");
    for own in [Cell::with_formula("Width*1", None), Cell { formula: FormulaSlot::NoFormula, ..Cell::new() }] {
        let mut part = lane(Some("LineTo"));
        Arc::make_mut(&mut part.sheet).set_cell(&CellAddr::direct("TxtWidth"), own.clone()).unwrap();
        assert!(covers(&part, &master), "{own:?}");
    }
    for at in places() {
        for cached in [false, true] {
            let part = inheriting(lane(Some("LineTo")), &at, cached);
            assert!(!covers(&part, &master), "{at:?}, cached value: {cached}");
        }
    }
}

#[test]
fn a_master_made_for_a_part_leaves_out_the_cell_the_part_writes_as_inherited() {
    for at in places() {
        let part = inheriting(lane(Some("LineTo")), &at, true);
        let mut master = lane(Some("LineTo"));
        hold_less_than(&mut master, &part);
        assert!(covers(&part, &master), "{at:?}");
        assert!(!matches!(master.sheet.lookup(&at), Lookup::Found(_)), "{at:?}: the master still holds it");
        assert!(matches!(master.sheet.lookup(&CellAddr::direct("Width")), Lookup::Found(_)), "{at:?}: a cell that both hold stays");
    }
}

/// A row with no type takes its master's, which a part off its master would lose, and its outline with it.
#[test]
fn a_part_whose_row_has_no_type_does_not_cover_a_master_whose_row_has_one() {
    let part = lane(None);
    let mut master = lane(Some("LineTo"));
    assert!(!covers(&part, &master), "the type is the master's");
    assert!(covers(&part, &lane(None)), "a row of no type in either");
    hold_less_than(&mut master, &part);
    assert!(covers(&part, &master));
    let at = CellAddr::in_row("Geometry", Some(0), RowKey::Ix(2), "X");
    assert!(!matches!(master.sheet.lookup(&at), Lookup::Found(_)), "the master still holds the row");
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
