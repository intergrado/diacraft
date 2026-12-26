use diacraft_doc::{Cell, CellName, Value};

use super::*;

/// The sheet of a group whose width and height are in inches, and whose line weight is in `weight`.
fn sheet(weight: &str) -> Sheet {
    let mut sheet = Sheet::default();
    for (name, unit) in [("Width", "IN"), ("Height", "IN"), ("LineWeight", weight)] {
        sheet.cells.insert(CellName::new(name), Cell { unit: Some(unit.into()), ..Cell::constant(Value::from_text("1")) });
    }
    sheet
}

/// A document file with an entry of the group `name` that holds the list `units`.
fn file(name: &str, units: &str) -> El {
    let xmlns = ("xmlns:diacraft".to_owned(), "urn:app.diacraft:extension".to_owned());
    let mut attrs = attrs(name);
    attrs.push((ATTR.to_owned(), units.to_owned()));
    let entry = El { name: "diacraft:group".to_owned(), attrs, children: Vec::new() };
    El { name: "diacraft:document".to_owned(), attrs: vec![xmlns], children: vec![diacraft_container::xml::Node::El(entry)] }
}

fn attrs(name: &str) -> Vec<(String, String)> {
    [("page", "page1"), ("name", name), ("id", "4")].map(|(key, value)| (key.to_owned(), value.to_owned())).to_vec()
}

/// The list that stays for the group `Box` of the sheet `sheet`, for which the save worked out `list`, where the file `held` says something.
fn staying(held: &El, list: &str, sheet: &Sheet) -> Option<String> {
    let mut steps = Steps::new(1_000);
    HeldUnits::of(Some(held), &mut steps).staying(&attrs("Box"), &Units::parse(list).0, sheet, &mut steps).map(|list| list.text())
}

/// Words that are true stay, whether the save has need of all of them, of some or of none.
#[test]
fn a_list_that_is_true_and_says_enough_stays() {
    for list in ["", "IN", "LineWeight=PT", "IN LineWeight=PT"] {
        assert_eq!(staying(&file("Box", "IN LineWeight=PT"), list, &sheet("PT")).as_deref(), Some("IN LineWeight=PT"), "{list:?}");
    }
}

/// A list goes that is wrong in one word, that lacks a word the save has need of, that does not read whole, or that is another group's.
#[test]
fn a_list_that_is_false_or_too_short_or_not_the_groups_goes() {
    assert_eq!(staying(&file("Box", "MM"), "", &sheet("PT")), None, "false");
    assert_eq!(staying(&file("Box", "IN LineWeight=MM"), "IN", &sheet("PT")), None, "one false word");
    assert_eq!(staying(&file("Box", "IN"), "LineWeight=PT", &sheet("PT")), None, "too short");
    assert_eq!(staying(&file("Box", "IN =="), "", &sheet("PT")), None, "a word that does not read");
    assert_eq!(staying(&file("Other", "IN"), "", &sheet("PT")), None, "another group's");
}

/// The walks of the sheet are charged, and a save with no room left for them works with its own list.
#[test]
fn a_list_is_not_looked_at_past_the_steps_of_the_save() {
    let held = HeldUnits::of(Some(&file("Box", "IN")), &mut Steps::new(1_000));
    assert!(held.staying(&attrs("Box"), &Units::default(), &sheet("PT"), &mut Steps::new(3)).is_none());
    assert!(HeldUnits::of(Some(&file("Box", "IN")), &mut Steps::new(0)).0.is_empty());
    assert!(HeldUnits::of(None, &mut Steps::new(9)).0.is_empty());
}
