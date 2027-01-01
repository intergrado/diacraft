use super::*;
use diacraft_doc::{Cell, Section, Value};

fn row(name: &str, value: &str) -> Arc<Row> {
    let mut row = Row { name: Some(Arc::from(name)), ..Row::default() };
    row.cells.put("Value", Cell { value: Some(Value::from_text(value)), ..Cell::default() });
    Arc::new(row)
}

fn sheet(section: &str, rows: Vec<Arc<Row>>) -> Sheet {
    Sheet { sections: vec![Arc::new(Section { rows: rows.into(), ..Section::new(section, None) })], ..Sheet::default() }
}

fn first(sheet: &Sheet) -> &Arc<Row> {
    sheet.sections.first().and_then(|section| section.rows.first()).unwrap()
}

/// The bytes given back are those of the row let go of, and none for a row that is held from then on.
#[test]
fn the_second_of_two_equal_rows_is_the_first_and_gives_its_bytes_back() {
    let mut rows = SameRows::default();
    let (mut a, mut b) = (sheet("Property", vec![row("A", "x")]), sheet("Property", vec![row("A", "x")]));
    assert_eq!(rows.share(&mut a), 0);
    let kept = Arc::clone(first(&a));
    let let_go = rows.share(&mut b);
    assert!(Arc::ptr_eq(&kept, first(&b)));
    let attributes = 3 * ATTR_BYTES + text_bytes(1) + text_bytes(5) + text_bytes(1);
    assert_eq!(let_go, element_bytes(el::ROW) + element_bytes(el::CELL) + cells_bytes(1) + attributes);
}

/// A reader that prices a row otherwise than the codec is given back its own price, for the rows let go of alone.
#[test]
fn the_sections_of_another_reader_give_its_own_price_back() {
    let mut rows = SameRows::default();
    let sections = |b: &str| sheet("Property", vec![row("A", "x"), row("B", b)]).sections;
    let (mut a, mut b) = (sections("1"), sections("2"));
    let seven_a_cell = |row: &Row| 7 * row.cells.len() as u64;
    assert_eq!(rows.share_sections(&mut a, seven_a_cell), 0);
    assert_eq!(rows.share_sections(&mut b, seven_a_cell), 7);
    let held = |sections: &[Arc<Section>], at: usize| Arc::clone(sections.first().and_then(|section| section.rows.get(at)).unwrap());
    assert!(Arc::ptr_eq(&held(&a, 0), &held(&b, 0)) && !Arc::ptr_eq(&held(&a, 1), &held(&b, 1)));
}

/// A row is looked for in its own place: the section's name, and the row's name and number.
#[test]
fn equal_cells_in_another_place_are_another_row() {
    let mut rows = SameRows::default();
    rows.share(&mut sheet("Property", vec![row("A", "x")]));
    assert_eq!(rows.share(&mut sheet("User", vec![row("A", "x")])), 0);
    assert_eq!(rows.share(&mut sheet("Property", vec![row("B", "x")])), 0);
    let numbered = Arc::new(Row { ix: Some(1), ..(*row("A", "x")).clone() });
    assert_eq!(rows.share(&mut sheet("Property", vec![numbered])), 0);
}

/// A sheet that holds one section twice is left as it was read.
#[test]
fn a_section_that_is_shared_already_is_not_touched() {
    let mut rows = SameRows::default();
    rows.share(&mut sheet("Property", vec![row("A", "x")]));
    let mut twice = sheet("Property", vec![row("A", "x")]);
    twice.sections.extend(twice.sections.first().map(Arc::clone));
    let own = Arc::clone(first(&twice));
    assert_eq!(rows.share(&mut twice), 0);
    assert!(Arc::ptr_eq(&own, first(&twice)));
}

/// What is held is bounded: so many different rows of one place, and so many rows in all.
#[test]
fn the_rows_held_are_bounded_in_each_place_and_in_all() {
    let mut rows = SameRows::default();
    for k in 0..100 {
        rows.share(&mut sheet("Property", vec![row("A", &k.to_string())]));
    }
    assert_eq!(rows.held, MOST_OF_A_PLACE);
    assert_eq!(rows.share(&mut sheet("Property", vec![row("A", "50")])), 0, "a row past those held is its own");
    assert!(rows.share(&mut sheet("Property", vec![row("A", "0")])) > 0);
    for k in 0..2 * MOST_ROWS {
        rows.share(&mut sheet("Property", vec![row(&format!("R{k}"), "x")]));
    }
    assert_eq!(rows.held, MOST_ROWS);
    assert_eq!(rows.rows.values().map(Vec::len).sum::<usize>(), MOST_ROWS);
    assert!(rows.rows.len() <= MOST_ROWS);
}
