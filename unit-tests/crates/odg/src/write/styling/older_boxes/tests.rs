use super::*;

/// A marker called `name` of number `number` as an earlier DiaCraft wrote its box.
fn held(name: &str, number: u32) -> MarkerDef {
    let wide = older_spread(number).expect("a number whose box changed") * 1000.0;
    MarkerDef { name: name.to_owned(), view_box: Some(format!("0 0 {} 2440", wide.round())), d: None, lead: 0, end: 0 }
}

/// A held marker draws the lines that name it, so only its own name takes the older width. A marker of the same number under another name is a new
/// one, in the current box.
#[test]
fn only_the_name_of_a_held_older_marker_takes_the_older_width() {
    let mut boxes = OlderBoxes::default();
    boxes.note(&[held("DiaCraft_20_end_20_35_20_t23", 35)]);
    let ratio = older_spread(35).zip(spread(35)).map(|(older, current)| older / current).expect("both spreads");
    assert!((boxes.width("DiaCraft_20_end_20_35_20_t23", 10.0) - 10.0 * ratio).abs() < 1.0e-9);
    assert!((boxes.width("DiaCraft_20_end_20_35_20_t48", 10.0) - 10.0).abs() < 1.0e-9);
}
