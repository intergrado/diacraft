use serde_json::{Value, json};

use super::{ResourceTable, Source, cell_name, typed, value_of};

/// The answer of `simulation.values` for a clerk whose quantity the scenario holds and whose cost nobody has set.
fn answer() -> Value {
    json!({
        "values": [{"resource": 1, "quantity": {"value": 2, "from": "scenario"}, "cost": {"value": 0.0, "from": "default"},
            "unit_cost": {"value": 0.1, "from": "inherited"}}],
        "unread": [{"resource": 1, "parameter": "FixedCost", "what": "an expression is not read"}],
    })
}

#[test]
fn a_value_keeps_what_it_comes_from_and_what_no_run_reads() {
    let quantity = value_of(&answer(), 1, ("quantity", "Quantity"));
    assert_eq!((quantity.shown.as_str(), quantity.from == Source::Own, quantity.unread), ("2", true, None));
    let cost = value_of(&answer(), 1, ("cost", "FixedCost"));
    assert_eq!((cost.shown.as_str(), cost.from == Source::Default, cost.unread.as_deref()), ("0", true, Some("an expression is not read")));
}

#[test]
fn a_screen_reader_hears_the_resource_the_column_the_value_and_where_it_comes_from() {
    let said = |key: (&str, &str)| cell_name("Clerk", "Cost (USD) per minute", &value_of(&answer(), 1, key));
    assert_eq!(said(("quantity", "Quantity")), "Clerk, Cost (USD) per minute: 2");
    assert_eq!(said(("cost", "FixedCost")), "Clerk, Cost (USD) per minute: 0, not set");
    assert_eq!(said(("unit_cost", "UnitCost")), "Clerk, Cost (USD) per minute: 0.1, inherited");
}

#[test]
fn the_headings_name_the_currency_and_the_unit_of_the_scenario() {
    let table = |settings: Value| ResourceTable::of((0, 0, None), &json!({"resources": []}), &settings, Ok(json!({})));
    let headings = table(json!({"currency": "EUR", "time_unit": "hour"})).headings();
    assert_eq!(headings[1], "Fixed cost (EUR)");
    assert_eq!(headings[2], "Cost (EUR) per hour");
    assert_eq!(table(Value::Null).headings()[2], "Cost (USD) per minute");
}

#[test]
fn what_a_box_holds_is_a_value_or_is_refused_and_an_empty_box_takes_it_out() {
    assert_eq!(typed(" 2 ", 0), Ok(json!(2)));
    assert_eq!(typed("", 0), Ok(json!(null)));
    assert_eq!(typed("0.5", 2), Ok(json!(0.5)));
    assert!(typed("1.5", 0).is_err());
    assert!(typed("1000001", 0).is_err());
    assert!(typed("inf", 1).is_err());
    assert!(typed("ten", 2).is_err());
}
