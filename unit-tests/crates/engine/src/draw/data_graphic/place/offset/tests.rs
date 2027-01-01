use std::sync::Arc;

use diacraft_doc::CellAddr;

use super::super::super::definition::ItemType;
use super::*;

/// A Text callout whose Callout Offset is `word`.
fn callout(word: &str) -> Item {
    let mut item = Item::new(ItemType::Text, "{A}");
    item.details = vec![("Callout Offset".to_owned(), word.to_owned())];
    item
}

fn cell(shape: &mut Shape, name: &str, value: &str) {
    Arc::make_mut(&mut shape.sheet).set_cell(&CellAddr::direct(name), Cell::constant(Value::from_text(value))).unwrap();
}

/// A member 2 inches wide, its local pin in its middle, with the Shape Data row of a Callout Offset that says `word`.
fn member(word: &str) -> Shape {
    let mut shape = Shape::new(7);
    cell(&mut shape, "Width", "2");
    cell(&mut shape, "LocPinX", "1");
    let row = CellAddr::in_row("Property", None, RowKey::name("msvCalloutPropOffset"), "Value");
    Arc::make_mut(&mut shape.sheet).set_cell(&row, Cell::constant(Value::from_text(word)).with_unit("STR")).unwrap();
    shape
}

fn with_amount(text: &str) -> Shape {
    let mut shape = member("None");
    saved::set_user(&mut shape, AMOUNT_ROW, Cell::constant(Value::from_text(text))).unwrap();
    shape
}

fn held(cell: &Cell) -> (Option<&str>, f64) {
    let text = match &cell.formula {
        FormulaSlot::Local(formula) => Some(&*formula.source),
        _ => None,
    };
    (text, cell.value.as_ref().and_then(|v| v.number()).unwrap())
}

#[test]
fn the_local_pin_reads_the_row_of_the_amount_and_the_word_of_the_setting() {
    let words = r#"IF(STRSAME(Prop.msvCalloutPropOffset,"Right",1),1,IF(STRSAME(Prop.msvCalloutPropOffset,"Left",1),-1,0))"#;
    for (word, way) in [("None", 0.0), ("Right", 1.0), ("Left", -1.0)] {
        let mut shape = member(word);
        put(&mut shape, None, &callout(word), 0.125, 1.0).unwrap();
        let at = held(shape.sheet.cell("LocPinX").unwrap());
        assert_eq!(at, (Some(format!("Width*0.5-User.CalloutOffset*{words}").as_str()), 1.0 - way * 0.125), "{word}");
        assert_eq!(user_amount(&shape, AMOUNT_ROW), Some(0.125), "{word}: a length of paper");
        assert_eq!(local_pin(&shape), None, "{word}: its place is told without its local pin");
    }
    // A drawing of a foot to the inch: the row stays a length of paper.
    let mut shape = member("Right");
    put(&mut shape, None, &callout("Right"), 0.125, 12.0).unwrap();
    assert_eq!(held(shape.sheet.cell("LocPinX").unwrap()), (Some(format!("Width*0.5-User.CalloutOffset*12*{words}").as_str()), 1.0 - 1.5));
    assert_eq!(user_amount(&shape, AMOUNT_ROW), Some(0.125));
}

#[test]
fn the_setting_may_be_a_row_of_the_styles_master_and_without_one_the_local_pin_is_the_middle() {
    let mut bare = Shape::new(8);
    cell(&mut bare, "Width", "2");
    put(&mut bare, None, &callout("None"), 0.125, 1.0).unwrap();
    assert_eq!(held(bare.sheet.cell("LocPinX").unwrap()), (Some("Width*0.5"), 1.0));
    assert_eq!(user_amount(&bare, AMOUNT_ROW), None);
    put(&mut bare, Some(&member("None")), &callout("None"), 0.125, 1.0).unwrap();
    assert_eq!(user_amount(&bare, AMOUNT_ROW), Some(0.125));
    // A style with no setting that moves it sideways is left alone.
    let mut tag = Item::new(ItemType::Text, "{A}");
    tag.style = "Sail Tag".to_owned();
    let mut shape = member("Right");
    put(&mut shape, None, &tag, 0.125, 1.0).unwrap();
    assert_eq!((held(shape.sheet.cell("LocPinX").unwrap()), user_amount(&shape, AMOUNT_ROW)), ((None, 1.0), None));
}

#[test]
fn an_amount_is_the_items_own_when_it_is_a_length_that_no_drawing_has_by_its_units() {
    for (text, want) in [("0.25", Some(0.25)), ("0", Some(0.0)), ("20", Some(20.0)), ("0.125", None), ("0.1181102362204724", None), ("0.11811", None)]
    {
        assert_eq!(own_amount(&with_amount(text)), want, "{text}");
    }
    // Hostile: no number, none that is finite, one the other way and one too far.
    for text in ["", "wide", "NaN", "inf", "1e999", "-0.25", "20.5", "1e300"] {
        assert_eq!(own_amount(&with_amount(text)), None, "{text:?}");
    }
    assert_eq!(own_amount(&member("Right")), None, "no row");
}

#[test]
fn a_pin_a_person_gave_a_member_loses_the_offset_only_where_the_pin_holds_it() {
    let (number, formula) = (Cell::constant(Value::from_text("3")).with_unit("IN"), Cell::with_formula("GUARD(3 in)", Some(Value::from_text("3"))));
    let old = member("Right");
    assert_eq!(held(&without(&old, &callout("Right"), 0.125, &number)), (None, 2.875));
    assert_eq!(held(&without(&old, &callout("Left"), 0.125, &number)), (None, 3.125));
    assert_eq!(held(&without(&old, &callout("Right"), 0.125, &formula)), (Some("(GUARD(3 in))-0.125 in"), 2.875));
    assert_eq!(held(&without(&old, &callout("None"), 0.125, &number)), (None, 3.0), "no offset");
    // A member with the row has it in its local pin, whatever the amount, and one whose local pin is elsewhere was not written so.
    let mut new = member("Right");
    put(&mut new, None, &callout("Right"), 0.0, 1.0).unwrap();
    assert_eq!(held(&without(&new, &callout("Right"), 0.125, &number)), (None, 3.0));
    let mut turned = member("Right");
    cell(&mut turned, "LocPinX", "0");
    assert_eq!(held(&without(&turned, &callout("Right"), 0.125, &number)), (None, 3.0));
}
