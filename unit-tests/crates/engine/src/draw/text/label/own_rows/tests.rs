use diacraft_doc::{Cell, Value};

use super::*;

/// A sheet with the `User` rows `rows`.
fn sheet(rows: &[(&str, f64)]) -> Sheet {
    let mut sheet = Sheet::default();
    for &(name, number) in rows {
        let cell = Cell { value: Some(Value::from_text(&number.to_string())), ..Cell::default() };
        sheet.set_cell(&user_value(name), cell).unwrap();
    }
    sheet
}

#[test]
fn the_automatic_place_is_a_persons_only_where_a_hand_marked_it() {
    let automatic = [(FRACTION, 0.5), (LEFT, 0.0)];
    assert_eq!(held_place(&sheet(&[])), None);
    assert_eq!(held_place(&sheet(&automatic)), None, "a right-angle route records this by itself");
    assert_eq!(held_place(&sheet(&[automatic[0], automatic[1], (HAND, 1.0)])), Some((0.5, 0.0)));
    assert_eq!(held_place(&sheet(&[(FRACTION, 0.25), (LEFT, 0.0)])), Some((0.25, 0.0)), "off the middle of the way");
    assert_eq!(held_place(&sheet(&[(FRACTION, 0.5), (LEFT, -0.25)])), Some((0.5, -0.25)), "off the line");
    assert_eq!(held_place(&sheet(&[(HAND, 1.0)])), None, "a mark with no place");
}
