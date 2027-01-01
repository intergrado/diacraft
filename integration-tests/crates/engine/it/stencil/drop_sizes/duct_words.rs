//! The words of the ducts of HVAC Ductwork that show their size: millimetres on a metric page and inches on a US one, whole or with the sixteenths that the length has, with no unit on
//! either.

use diacraft_doc::{Shape, TextPart};
use diacraft_engine::Session;
use serde_json::json;

use super::Page;
use super::us_handles::{drop_master, id_of, plan, set};
use crate::run;

/// Each duct that shows its size, with its words on a metric page and on a US one.
const DUCTS: [(&str, &str, &str); 11] = [
    ("hvac-ductwork.branch-duct", "600 x 600", "24 x 24"),
    ("hvac-ductwork.straight-duct", "600 x 600", "24 x 24"),
    // The vertical duct drops round: it says the one size that it has, behind the diameter sign.
    ("hvac-ductwork.vertical-duct", "\u{d8}600", "\u{d8}24"),
    ("hvac-ductwork.3-way-junction", "600 x 600", "24 x 24"),
    ("hvac-ductwork.beveled-junction", "600 x 600", "24 x 24"),
    ("hvac-ductwork.junction", "600 x 600", "24 x 24"),
    ("hvac-ductwork.miter-bend", "600 x 600", "23 5/8 x 23 5/8"),
    ("hvac-ductwork.flexible-connection-1", "600 x 600", "24 x 24"),
    ("hvac-ductwork.variable-bend", "600 x 600", "23 5/8 x 23 5/8"),
    ("hvac-ductwork.y-junction", "600 x 600", "24 x 24"),
    ("hvac-ductwork.flexible-connection-2", "600 x 600", "24 x 24"),
];

/// The characters and the field texts the shape `id` of page 1 shows.
fn words(s: &Session, id: u32) -> String {
    let doc = s.document().unwrap();
    let shape: &Shape = doc.pages.get(0).unwrap().shapes.iter().find(|shape| shape.id == id).expect("the shape");
    let parts = shape.text.as_ref().map(|text| text.parts.iter()).into_iter().flatten();
    parts
        .filter_map(|part| match part {
            TextPart::Chars(chars) => Some(chars.to_string()),
            TextPart::Fld { text, .. } => Some(text.to_string()),
            _ => None,
        })
        .collect()
}

/// Gives the Shape Data row `row` of shape `id` of page 1 the value `value`.
fn data(s: &mut Session, id: u32, row: &str, value: &str) {
    run(s, "shapedata.set", json!({"page": 1, "id": id, "row": row, "value": value}));
}

#[test]
fn a_duct_says_its_size_in_the_units_of_its_page() {
    let mut said = Vec::new();
    let mut wanted = Vec::new();
    for (master, metric, us) in DUCTS {
        for (page, want) in [(Page::Metric, metric), (Page::Us, us)] {
            let mut s = plan(page);
            let dropped = drop_master(&mut s, master);
            let id = id_of(&s, &dropped);
            said.push((master, page.word(), words(&s, id)));
            wanted.push((master, page.word(), want.to_owned()));
        }
    }
    assert_eq!(said, wanted);
}

#[test]
fn the_words_of_a_us_duct_follow_its_shape_data_and_its_size() {
    let mut s = plan(Page::Us);
    let dropped = drop_master(&mut s, "hvac-ductwork.straight-duct");
    let id = id_of(&s, &dropped);
    data(&mut s, id, "DuctWidth", "30 in");
    assert_eq!(words(&s, id), "30 x 30", "after the width in Shape Data");
    data(&mut s, id, "DuctWidth", "10.5 in");
    assert_eq!(words(&s, id), "10 1/2 x 10 1/2", "a width with a fraction");
    set(&mut s, id, "Height", "18 in");
    assert_eq!(words(&s, id), "18 x 18", "after a new size");
    run(&mut s, "shape.run_action", json!({"page": 1, "id": id, "row": "CircularDuct"}));
    assert_eq!(words(&s, id), "\u{d8}18", "a round duct");
}

#[test]
fn the_words_of_a_metric_duct_stay_in_millimetres() {
    let mut s = plan(Page::Metric);
    let dropped = drop_master(&mut s, "hvac-ductwork.straight-duct");
    let id = id_of(&s, &dropped);
    data(&mut s, id, "DuctWidth", "800 mm");
    assert_eq!(words(&s, id), "800 x 800", "after the width in Shape Data");
    set(&mut s, id, "Height", "250 mm");
    assert_eq!(words(&s, id), "250 x 250", "after a new size");
}
