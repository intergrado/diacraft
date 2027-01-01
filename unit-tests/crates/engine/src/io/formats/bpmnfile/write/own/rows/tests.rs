use std::sync::Arc;

use diacraft_bpmn::write::model::Row;

use super::said::Said;
use super::value;
use crate::draw::shapedata::{Field, Kind};
use crate::stencil::dress::{FieldDef, FieldKind};

fn field(kind: Kind, value: &str, unit: Option<&str>) -> Field {
    Field {
        row: "R".to_owned(),
        label: "R".to_owned(),
        kind,
        known: true,
        type_code: Some(i64::from(kind.code())),
        format: String::new(),
        value: value.to_owned(),
        unit: unit.map(str::to_owned),
        formula: None,
        shown: String::new(),
        prompt: String::new(),
        sort_key: String::new(),
        invisible: false,
        ask: false,
        lang_id: None,
        calendar: None,
        items: Vec::new(),
    }
}

fn text(value: &str) -> Option<Arc<str>> {
    Some(Arc::from(value))
}

#[test]
fn a_value_is_a_plain_text_with_its_unit_beside_it() {
    let cases = [
        (field(Kind::String, "a b", Some("STR")), "a b", None),
        (field(Kind::Boolean, "1", Some("BOOL")), "true", None),
        (field(Kind::Boolean, "0", Some("BOOL")), "false", None),
        (field(Kind::Number, "12.5", None), "12.5", None),
        (field(Kind::Number, "1", Some("FT")), "0.08333333333333333", Some("FT")),
        (field(Kind::Date, "0", None), "", None),
        (field(Kind::Date, "2026-03-04T00:00:00", Some("DATE")), "2026-03-04T00:00:00", None),
        (field(Kind::Duration, "1.5", Some("EH")), "1.5", Some("EH")),
        (field(Kind::Currency, "12.5000EUR", Some("CY")), "12.5", Some("EUR")),
        (field(Kind::Currency, "3.0000", Some("CY")), "3", None),
    ];
    for (held, wanted, unit) in cases {
        let (found, found_unit) = value::plain(&held);
        assert_eq!((found_unit.as_deref(), held.kind), (unit, held.kind), "{held:?}");
        if held.kind == Kind::Number && unit.is_some() {
            assert!(found.parse::<f64>().is_ok_and(|n| (n - 1.0 / 12.0).abs() < 1.0e-9), "{found}");
        } else {
            assert_eq!(found, wanted, "{held:?}");
        }
    }
}

#[test]
fn an_empty_row_is_no_row() {
    assert_eq!(Said::of_field(&field(Kind::String, "", None)).row("R", None), None);
}

#[test]
fn a_row_of_a_persons_own_says_each_cell_that_says_something() {
    let held = Field { prompt: "Say".to_owned(), invisible: true, lang_id: Some("1033".to_owned()), ..field(Kind::String, "x", None) };
    let row = Said::of_field(&held).row("R", None).unwrap();
    assert_eq!((row.label, row.kind, row.value, row.prompt, row.is_hidden), (text("R"), text("string"), text("x"), text("Say"), Some(true)));
    assert_eq!((row.asks, row.calendar, row.language), (None, None, None), "a number is no language tag");
}

#[test]
fn a_row_the_master_has_says_its_name_and_what_differs() {
    let master = Said::of_field(&field(Kind::String, "Embedded", Some("STR")));
    assert_eq!(Said::of_field(&field(Kind::String, "Embedded", Some("STR"))).row("R", Some(&master)), None);
    let prompted = Field { prompt: "Which".to_owned(), ..field(Kind::String, "Embedded", Some("STR")) };
    let found = Said::of_field(&prompted).row("R", Some(&master)).unwrap();
    assert_eq!(found, Row { name: Arc::from("R"), prompt: text("Which"), ..Row::default() });
    let cleared = Said::of_field(&field(Kind::String, "", None)).row("R", Some(&master)).unwrap();
    assert_eq!(cleared, Row { name: Arc::from("R"), value: text(""), ..Row::default() });
}

#[test]
fn a_dropped_pools_row_is_the_row_of_its_table() {
    let def = FieldDef { row: "BpmnProcessRef", label: "ProcessRef", kind: FieldKind::FixedList("Shown;Hidden"), value: "Hidden", prompt: "" };
    let table = Said::of_table(&def, 5, false);
    let held = Field {
        label: "ProcessRef".to_owned(),
        format: "Shown;Hidden".to_owned(),
        sort_key: "0006".to_owned(),
        calendar: Some(0),
        ..field(Kind::FixedList, "Hidden", Some("STR"))
    };
    assert_eq!(Said::of_field(&held).row("BpmnProcessRef", Some(&table)), None);
    let shown = Field { value: "Shown".to_owned(), ..held };
    let found = Said::of_field(&shown).row("BpmnProcessRef", Some(&table)).unwrap();
    assert_eq!(found, Row { name: Arc::from("BpmnProcessRef"), value: text("Shown"), ..Row::default() });
}

#[test]
fn a_row_that_a_reader_fills_is_compared_with_the_word_it_puts_there() {
    let kind = |value: &str| Field { prompt: "Which".to_owned(), ..field(Kind::String, value, Some("STR")) };
    let filled = Said::of_field(&kind("Sub-Process")).with_value("Task");
    let found = Said::of_field(&kind("Sub-Process")).row("BpmnActivityType", Some(&filled)).unwrap();
    let wanted = Row { name: Arc::from("BpmnActivityType"), value: text("Sub-Process"), ..Row::default() };
    assert_eq!(found, wanted, "what its master says is not what a reader puts there");
    assert_eq!(Said::of_field(&kind("Task")).row("BpmnActivityType", Some(&filled)), None);
}
