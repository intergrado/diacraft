//! The currency of an amount typed into a Shape Data row of the type Currency: the sign or the code typed, else the code the row holds, else the
//! region of the system, else the language of the drawing, else none. Each test gives the region of the system, or that it is unknown.

use diacraft_engine::Session;
use diacraft_engine::money::set_system_region;
use serde_json::json;

use super::{cell, define, fields, refused, set, shape, value_of};
use crate::draw::shapes::edit::drop_shape;
use crate::support::native_common::Dir;
use crate::{blank_session, check_session, run};

/// The regions of the shared signs' tests: two with a dollar of their own, one with a krona, one with a yen, one with a yuan and an unknown one.
const REGIONS: [(Option<&str>, &str); 6] =
    [(Some("en_CA"), "CAD"), (Some("en_AU"), "AUD"), (Some("sv_SE"), "USD"), (Some("ja_JP"), "USD"), (Some("zh_CN"), "USD"), (None, "USD")];

/// A rectangle of `s` with one row, Cost, of the type Currency.
fn costed(s: &mut Session) -> u32 {
    let id = shape(s);
    define(s, id, json!([{"label": "Cost", "name": "Cost", "type": "currency"}]));
    id
}

/// The value and the unit of Cost once `typed` is entered.
fn entered(s: &mut Session, id: u32, typed: &str) -> (Option<String>, Option<String>) {
    set(s, id, "Cost", typed);
    let held = cell(s, id, "Cost", "Value").expect("the value cell");
    (held.1, held.2)
}

fn money(value: &str) -> (Option<String>, Option<String>) {
    (Some(value.to_owned()), Some("CY".to_owned()))
}

/// What Cost, the only field of shape `id`, shows.
fn shown(s: &mut Session, id: u32) -> String {
    fields(s, id)[0]["shown"].as_str().unwrap().to_owned()
}

/// A drawing made by a person whose editing language is `language`, so that it states that language.
fn drawing_in(language: &str) -> Session {
    let mut s = Session::isolated();
    s.set_editing_languages(&[language.to_owned()]);
    run(&mut s, "file.new", json!({"units": "us"}));
    s
}

#[test]
fn an_amount_typed_without_a_code_takes_the_code_of_the_systems_region() {
    let mut s = blank_session();
    for (region, typed, stored) in
        [("en_US.UTF-8", "12.5", "12.5000USD"), ("en-US", "$7", "7.0000USD"), ("de-DE", "12.5", "12.5000EUR"), ("en-GB", "7", "7.0000GBP")]
    {
        set_system_region(Some(region));
        let id = costed(&mut s);
        assert_eq!(entered(&mut s, id, typed), money(stored), "{typed} in {region}");
    }
    check_session(&s).unwrap();
}

#[test]
fn a_dollar_amount_in_a_drawing_shows_as_it_did() {
    let mut s = blank_session();
    set_system_region(Some("en-US"));
    let id = costed(&mut s);
    entered(&mut s, id, "12.5");
    assert_eq!(shown(&mut s, id), "$12.50");
}

#[test]
fn a_sign_gives_its_currency_and_a_shared_one_the_systems_where_it_uses_it() {
    let mut s = blank_session();
    for (region, typed, stored) in [
        ("en-US", "\u{20ac}7", "7.0000EUR"),
        ("en-US", "7 \u{a3}", "7.0000GBP"),
        ("en-US", "7 z\u{142}", "7.0000PLN"),
        ("de-DE", "$7", "7.0000USD"),
        ("en-CA", "$7", "7.0000CAD"),
        ("ja-JP", "\u{a5}7", "7.0000JPY"),
        ("zh-CN", "\u{a5}7", "7.0000CNY"),
        ("en-US", "\u{a5}7", "7.0000JPY"),
        ("nb-NO", "7 kr", "7.0000NOK"),
        ("en-US", "$7 CAD", "7.0000CAD"),
        ("en-US", "7 EUR", "7.0000EUR"),
    ] {
        set_system_region(Some(region));
        let id = costed(&mut s);
        assert_eq!(entered(&mut s, id, typed), money(stored), "{typed} in {region}");
    }
    set_system_region(Some("en-US"));
    let id = costed(&mut s);
    entered(&mut s, id, "\u{20ac}7");
    assert_eq!(shown(&mut s, id), "7.00 EUR");
    let words = refused(&mut s, "shapedata.set", json!({"id": id, "row": "Cost", "value": "7 kr"}));
    assert!(words.contains("7 kr"), "{words}");
    check_session(&s).unwrap();
}

#[test]
fn a_row_that_holds_a_code_keeps_it() {
    let mut s = blank_session();
    set_system_region(Some("en-US"));
    let id = costed(&mut s);
    entered(&mut s, id, "7 EUR");
    assert_eq!(entered(&mut s, id, "12.5"), money("12.5000EUR"));
}

#[test]
fn with_no_region_the_language_of_the_drawing_says_the_currency_and_a_language_without_one_gives_none() {
    set_system_region(None);
    for (language, typed, stored) in
        [("en-US", "12.5", "12.5000USD"), ("de-DE", "12.5", "12.5000EUR"), ("eo", "12.5", "12.5000"), ("eo", "$7", "7.0000USD")]
    {
        let mut s = drawing_in(language);
        let id = costed(&mut s);
        assert_eq!(entered(&mut s, id, typed), money(stored), "{typed} in a drawing in {language}");
        check_session(&s).unwrap();
    }
}

#[test]
fn an_amount_held_without_a_code_stays_until_another_amount_is_entered() {
    set_system_region(None);
    let mut s = drawing_in("eo");
    let id = costed(&mut s);
    assert_eq!(entered(&mut s, id, "12.5"), money("12.5000"));
    set_system_region(Some("en-US"));
    assert_eq!(shown(&mut s, id), "$12.50");
    // The whole list given again, as a dialog closed with nothing changed gives it, and the same amount typed again.
    define(&mut s, id, json!([{"row": "Cost", "value": "12.5"}]));
    assert_eq!(entered(&mut s, id, "12.50"), money("12.5000"));
    assert_eq!(entered(&mut s, id, "13"), money("13.0000USD"));
}

#[test]
fn a_duration_takes_no_currency() {
    set_system_region(Some("en-US"));
    let mut s = blank_session();
    let id = shape(&mut s);
    define(&mut s, id, json!([{"label": "Time", "name": "Time", "type": "duration", "value": "3 h"}]));
    let held = value_of(&s, id, "Time", "Value").unwrap();
    assert!(!held.contains("USD"), "{held}");
}

#[test]
fn a_linked_amount_takes_a_code_from_its_sign_alone_and_a_refresh_leaves_it() {
    set_system_region(Some("en-US"));
    let folder = std::env::temp_dir().join(format!("diacraft-money-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("money.csv");
    std::fs::write(&path, "Key,Price\nA,\u{20ac}7\nB,12.5\n").unwrap();
    let mut s = blank_session();
    let (a, b) = (drop_shape(&mut s, "rectangle", 2.0, 2.0), drop_shape(&mut s, "rectangle", 5.0, 2.0));
    let made = run(&mut s, "data.import", json!({"kind": "csv", "path": path.to_str().unwrap()}));
    let data = made["sets"][0]["id"].as_u64().unwrap();
    run(&mut s, "data.columns", json!({"set": data, "column": "Price", "type": "currency"}));
    run(&mut s, "data.link", json!({"set": data, "row": 1, "shapes": [a]}));
    run(&mut s, "data.link", json!({"set": data, "row": 2, "shapes": [b]}));
    let held = |s: &Session| (value_of(s, a, "_VisDM_Price", "Value"), value_of(s, b, "_VisDM_Price", "Value"));
    assert_eq!(held(&s), (Some("7.0000EUR".to_owned()), Some("12.5000".to_owned())));
    run(&mut s, "data.refresh", json!({}));
    assert_eq!(held(&s), (Some("7.0000EUR".to_owned()), Some("12.5000".to_owned())));
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn a_shared_sign_keeps_the_currency_the_row_holds_where_that_uses_the_sign() {
    let mut s = blank_session();
    for (region, _) in REGIONS {
        set_system_region(region);
        for (held, typed, stored) in [
            ("12.5 USD", "$13.5", "13.5000USD"),
            ("12.5 CAD", "$13.5", "13.5000CAD"),
            ("12.5 SEK", "13.5 kr", "13.5000SEK"),
            ("12.5 JPY", "\u{a5}13.5", "13.5000JPY"),
            ("12.5 CNY", "\u{a5}13.5", "13.5000CNY"),
            ("12.5 USD", "13.5", "13.5000USD"),
            ("12.5 USD", "\u{20ac}13.5", "13.5000EUR"),
            ("12.5 USD", "$13.5 CAD", "13.5000CAD"),
            ("12.5 USD", "13.5 CAD", "13.5000CAD"),
        ] {
            let id = costed(&mut s);
            entered(&mut s, id, held);
            assert_eq!(entered(&mut s, id, typed), money(stored), "{typed} over {held} in {region:?}");
        }
    }
    check_session(&s).unwrap();
}

/// A sign over a currency that does not use it gives the system's dollar, or the usual one.
#[test]
fn a_shared_sign_over_a_currency_that_does_not_use_it_gives_the_systems_or_the_usual_one() {
    let mut s = blank_session();
    for (region, dollar) in REGIONS {
        set_system_region(region);
        let id = costed(&mut s);
        entered(&mut s, id, "12.5 EUR");
        assert_eq!(entered(&mut s, id, "$13.5"), money(&format!("13.5000{dollar}")), "over euros in {region:?}");
        set_system_region(None);
        let codeless = costed(&mut s);
        assert_eq!(entered(&mut s, codeless, "12.5"), money("12.5000"), "a drawing that states no language");
        set_system_region(region);
        assert_eq!(entered(&mut s, codeless, "$13.5"), money(&format!("13.5000{dollar}")), "over an amount with no code in {region:?}");
    }
}

#[test]
fn a_dollar_typed_over_us_dollars_in_canada_stays_us_dollars() {
    set_system_region(Some("en_CA"));
    let mut s = blank_session();
    let id = costed(&mut s);
    entered(&mut s, id, "12.5 USD");
    assert_eq!(shown(&mut s, id), "$12.50", "what the box shows");
    assert_eq!(entered(&mut s, id, "$13.50"), money("13.5000USD"), "the box takes back what it shows");
}

/// Links the values of a currency column `column` of the data set (`values`, one for each shape) to new rectangles. → the session, the data set and the shapes.
fn linked(values: &[&str], column: Option<&str>) -> (Dir, Session, u64, Vec<u32>) {
    let dir = Dir::new();
    let rows: String = values.iter().enumerate().map(|(n, value)| format!("K{n},{value}\n")).collect();
    let path = dir.write("sign.csv", format!("Key,Price\n{rows}").as_bytes());
    let mut s = blank_session();
    let made = run(&mut s, "data.import", json!({"kind": "csv", "path": path}));
    let data = made["sets"][0]["id"].as_u64().unwrap();
    run(&mut s, "data.columns", json!({"set": data, "column": "Price", "type": "currency"}));
    if let Some(currency) = column {
        run(&mut s, "data.columns", json!({"set": data, "column": "Price", "currency": currency}));
    }
    let shapes: Vec<u32> = (0..values.len()).map(|n| drop_shape(&mut s, "rectangle", 1.0 + 2.0 * f64::from(u8::try_from(n).unwrap()), 2.0)).collect();
    for (row, shape) in (1u32..).zip(&shapes) {
        run(&mut s, "data.link", json!({"set": data, "row": row, "shapes": [shape]}));
    }
    (dir, s, data, shapes)
}

/// The value and unit of the price linked to each of `shapes`.
fn prices(s: &Session, shapes: &[u32]) -> Vec<(Option<String>, Option<String>)> {
    shapes.iter().map(|&shape| cell(s, shape, "_VisDM_Price", "Value").map_or((None, None), |held| (held.1, held.2))).collect()
}

/// Linked data: a column with no currency of its own, linked on a US system and refreshed on others.
#[test]
fn a_shared_sign_in_linked_data_asks_neither_the_system_nor_the_field() {
    set_system_region(Some("en-US"));
    let (_dir, mut s, _, shapes) = linked(&["$7", "\u{a5}7", "\u{20ac}7", "12.5", "7 kr"], None);
    let text = (Some("7 kr".to_owned()), Some("STR".to_owned()));
    let expected = vec![money("7.0000USD"), money("7.0000JPY"), money("7.0000EUR"), money("12.5000"), text];
    assert_eq!(prices(&s, &shapes), expected, "linked in the United States");
    for region in [Some("en_CA"), Some("zh_CN"), Some("nb_NO"), None] {
        set_system_region(region);
        run(&mut s, "data.refresh", json!({}));
        assert_eq!(prices(&s, &shapes), expected, "refreshed in {region:?}");
    }
}

#[test]
fn an_amount_that_says_its_currency_keeps_it_in_a_column_of_another_one() {
    for (column, values, stored) in [
        ("USD", ["\u{20ac}7", "7 \u{20ac}", "7 \u{a3}", "7"], ["7.0000EUR", "7.0000EUR", "7.0000GBP", "7.0000USD"]),
        ("EUR", ["$7", "7 $", "7 \u{20ac}", "7 USD"], ["7.0000USD", "7.0000USD", "7.0000EUR", "7.0000USD"]),
        ("USD", ["$12.50 USD", "$12.50 CAD", "12.50 USD", "$12.50"], ["12.5000USD", "12.5000CAD", "12.5000USD", "12.5000USD"]),
    ] {
        let (_dir, s, _, shapes) = linked(&values, Some(column));
        assert_eq!(prices(&s, &shapes), stored.map(money).to_vec(), "{values:?} in a column in {column}");
    }
}

#[test]
fn a_column_with_a_currency_of_its_own_reads_a_sign_that_the_currency_uses() {
    for region in [Some("en-US"), Some("en_CA"), Some("nb_NO")] {
        set_system_region(region);
        for (currency, value, stored) in [("CAD", "$7", "7.0000CAD"), ("SEK", "7 kr", "7.0000SEK"), ("NOK", "7 kr", "7.0000NOK")] {
            let (_dir, s, _, shapes) = linked(&[value], Some(currency));
            assert_eq!(prices(&s, &shapes), vec![money(stored)], "{value} in a column in {currency}, in {region:?}");
        }
    }
    let (_dir, s, _, shapes) = linked(&["7 kr"], Some("CAD"));
    assert_eq!(prices(&s, &shapes), vec![(Some("7 kr".to_owned()), Some("STR".to_owned()))], "a sign the column's currency does not use");
}
