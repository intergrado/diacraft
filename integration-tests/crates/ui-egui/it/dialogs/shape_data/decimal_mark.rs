//! A value of Shape Data with the decimal mark of the person's region (`docs/commands/window.md`): what each box shows, what it takes, and what it refuses.
//! An amount of money is where a mark read wrongly costs most: `12,50` is never 1250.

use egui::{Key, Modifiers};
use serde_json::{Value, json};

use super::shape_data::{click_on, value_of};
use crate::edit::draw::lock_ghost::{drop_at, execute, select};
use crate::edit::text::editing::{edit_window, key, type_text};
use crate::files::saving::ctrl;
use crate::panes::panes::{open, shown_in, type_in};
use crate::support::{Window, in_region, run_command};

const COUNT: &str = "pane.data.Count";
const SPAN: &str = "pane.data.Span";
const COST: &str = "pane.data.Cost";

/// A window of a person of the region `tag` with a rectangle that has a number, a duration and an amount in US dollars, each asked for on a drop.
fn window_of(tag: &'static str) -> (Window, u32) {
    let mut w = in_region(tag, || edit_window([1280.0, 900.0]));
    let id = drop_at(&mut w, "rectangle", (4.0, 5.0));
    let field = |name: &str, kind: &str| json!({"label": name, "name": name, "type": kind, "ask": true});
    let fields = [field("Count", "number"), field("Span", "duration"), field("Cost", "currency")];
    execute(&mut w, "shapedata.define", json!({"id": id, "page": 1, "fields": fields}));
    select(&mut w, &[id]);
    (w, id)
}

/// [`window_of`] with the Shape Data window open.
fn window_with_the_pane(tag: &'static str) -> (Window, u32) {
    let (mut w, id) = window_of(tag);
    open(&mut w, "shape_data");
    (w, id)
}

fn steps(w: &Window) -> u64 {
    w.state().session().revision()
}

fn fill(w: &mut Window, name: &str, text: &str) {
    click_on(w, name);
    key(w, Key::A, ctrl());
    type_text(w, text);
}

fn dialog(w: &Window, which: &str) -> Value {
    w.state().window_state()["shapeData"][which].clone()
}

#[test]
fn a_number_and_a_duration_take_both_marks_where_the_person_writes_the_comma() {
    let (mut w, id) = window_with_the_pane("de-DE");
    for (name, row, typed, held, shown) in [
        (COUNT, "Count", "4,5", "4.5", "4,5"),
        (COUNT, "Count", "4.25", "4.25", "4,25"),
        (COUNT, "Count", "1.234", "1.234", "1,234"),
        (SPAN, "Span", "1,5 h", "0.0625", "1,5 h"),
    ] {
        type_in(&mut w, name, typed);
        assert_eq!((value_of(&mut w, id, row).as_str(), shown_in(&w, name).as_str()), (held, shown), "{typed}");
    }
    let before = steps(&w);
    for (name, typed) in [(COUNT, "1.234,5"), (COUNT, "4,5x"), (SPAN, "1,5 fortnights")] {
        type_in(&mut w, name, typed);
        let words = w.state().pane_field_refusal(name).unwrap_or_default().to_owned();
        assert!(words.contains(&format!("\"{typed}\"")), "the words name what was typed: {words}");
    }
    assert_eq!((steps(&w), value_of(&mut w, id, "Count").as_str()), (before, "1.234"), "what is refused changes nothing");
}

/// The vector of the rule in Germany.
#[test]
fn an_amount_is_read_and_shown_with_the_marks_of_the_region_and_never_as_another_amount() {
    let (mut w, id) = window_with_the_pane("de-DE");
    for (typed, held, shown) in [
        ("12,50", "12.5000", "$12,50"),
        ("12.5", "12.5000", "$12,50"),
        ("1.234", "1234.0000", "$1.234,00"),
        ("1.234,50", "1234.5000", "$1.234,50"),
        // A sign gives the amount its code, and the row keeps it for the amounts typed after it.
        ("$1.234,60", "1234.6000USD", "$1.234,60"),
        ("12,50 \u{20ac}", "12.5000EUR", "12,50 EUR"),
        ("1.234.567,8", "1234567.8000EUR", "1.234.567,80 EUR"),
    ] {
        type_in(&mut w, COST, typed);
        assert_eq!((value_of(&mut w, id, "Cost").as_str(), shown_in(&w, COST).as_str()), (held, shown), "{typed}");
        assert!(w.state().pane_field_refusal(COST).is_none(), "{typed}");
    }
    // A box that is opened and left, and one whose own text is typed again, change nothing.
    let before = steps(&w);
    click_on(&mut w, COST);
    key(&mut w, Key::Enter, Modifiers::NONE);
    type_in(&mut w, COST, "1.234.567,80 EUR");
    assert_eq!(steps(&w), before);
    for typed in ["1,234.50", "12.34,50", "1,234,567", "0.123,50"] {
        type_in(&mut w, COST, typed);
        let words = w.state().pane_field_refusal(COST).unwrap_or_default().to_owned();
        assert!(words.contains(&format!("\"{typed}\" is not a currency amount ($1.234,50, 12,5, 12,50 EUR)")), "{words}");
    }
    assert_eq!((steps(&w), value_of(&mut w, id, "Cost").as_str()), (before, "1234567.8000EUR"), "the old amount is kept");
    type_in(&mut w, COST, "12,50 EUR");
    assert_eq!(shown_in(&w, COST), "12,50 EUR");
    assert_eq!(w.state().ui_panics(), 0);
}

/// France writes a blank between the thousands, which the box shows and takes back, and a common blank is taken too.
#[test]
fn an_amount_has_blanks_between_its_thousands_where_the_region_writes_them() {
    let (mut w, id) = window_with_the_pane("fr-FR");
    type_in(&mut w, COST, "1 234,50");
    assert_eq!(value_of(&mut w, id, "Cost"), "1234.5000");
    let shown = shown_in(&w, COST);
    assert_eq!(shown.replace(char::is_whitespace, " "), "$1 234,50");
    type_in(&mut w, COST, &shown.replace("50", "60"));
    assert_eq!(value_of(&mut w, id, "Cost"), "1234.6000USD", "the sign shown, typed back, gives its code");
    type_in(&mut w, COST, "1.234");
    assert_eq!(value_of(&mut w, id, "Cost"), "1.2340USD", "a point is the decimal mark there");
}

/// A region with the point: a comma is a mark of thousands where one can stand, and refuses the text elsewhere.
#[test]
fn a_comma_that_is_no_mark_of_thousands_is_refused_where_the_person_writes_the_point() {
    let (mut w, id) = window_with_the_pane("en-US");
    type_in(&mut w, COST, "$1,234.50");
    assert_eq!((value_of(&mut w, id, "Cost").as_str(), shown_in(&w, COST).as_str()), ("1234.5000USD", "$1,234.50"));
    let before = steps(&w);
    for (name, typed) in [(COST, "12,50"), (COST, "1.234,50"), (COST, "12,34.50"), (COUNT, "4,5"), (SPAN, "1,5 h")] {
        type_in(&mut w, name, typed);
        assert!(w.state().pane_field_refusal(name).is_some_and(|words| words.contains(typed)), "{typed}");
    }
    assert_eq!((steps(&w), value_of(&mut w, id, "Cost").as_str()), (before, "1234.5000USD"));
}

/// The rows of the page itself, with nothing selected, go the same way.
#[test]
fn an_amount_of_the_page_is_read_with_the_marks_of_the_region() {
    let (mut w, _) = window_with_the_pane("de-DE");
    run_command(&mut w, "sheet.add_section", json!({"page": 1, "section": "Prop"}));
    run_command(&mut w, "sheet.add_row", json!({"page": 1, "section": "Prop", "name": "Budget"}));
    // Type 7 is an amount of money.
    run_command(&mut w, "sheet.set_cell", json!({"page": 1, "cell": "Prop.Budget.Type", "formula": "7"}));
    select(&mut w, &[]);
    type_in(&mut w, "pane.data.Budget", "1.250,75");
    assert_eq!(shown_in(&w, "pane.data.Budget"), "$1.250,75");
}

#[test]
fn define_shape_data_reads_and_shows_a_value_with_the_marks_of_the_region() {
    let (mut w, id) = window_of("de-DE");
    execute(&mut w, "shapedata.set", json!({"id": id, "page": 1, "row": "Count", "value": 4.5}));
    run_command(&mut w, "window.defineShapeData", json!({}));
    let texts: Vec<String> = crate::window::i18n::audit::every_text(&w).into_iter().map(|(text, _)| text).collect();
    assert!(texts.iter().any(|text| text == "4,5"), "{texts:?}");
    assert_eq!(dialog(&w, "define")["fields"][0]["value"], "4.5", "a program reads the point");
    fill(&mut w, "data.value", "5,25");
    click_on(&mut w, "data.new");
    fill(&mut w, "data.label", "Price");
    click_on(&mut w, "data.type");
    click_on(&mut w, "data.type.currency");
    fill(&mut w, "data.value", "1,234.50");
    let before = steps(&w);
    click_on(&mut w, "data.ok");
    let error = dialog(&w, "define")["error"].as_str().unwrap_or_default().to_owned();
    assert!(error.contains("\"Price\"") && error.contains("\"1,234.50\" is not a currency amount"), "{error}");
    assert_eq!(steps(&w), before);
    fill(&mut w, "data.value", "1.234,50");
    assert_eq!(dialog(&w, "define")["fields"][3]["value"], "1,234.50");
    click_on(&mut w, "data.ok");
    assert_eq!(dialog(&w, "define"), Value::Null, "OK takes both values");
    assert_eq!((value_of(&mut w, id, "Count").as_str(), value_of(&mut w, id, "Price").as_str()), ("5.25", "1234.5000"));
}

#[test]
fn the_question_a_drop_asks_reads_its_values_with_the_marks_of_the_region() {
    let (mut w, id) = window_of("de-DE");
    execute(&mut w, "shapedata.set", json!({"id": id, "page": 1, "row": "Cost", "value": "1,234.5"}));
    let before = steps(&w);
    run_command(&mut w, "window.askShapeData", json!({"id": id}));
    assert_eq!(dialog(&w, "ask")["fields"][2]["value"], "$1,234.50", "a program reads the marks of the engine");
    click_on(&mut w, "ask.ok");
    assert_eq!((dialog(&w, "ask"), steps(&w)), (Value::Null, before), "nothing typed is no step");
    run_command(&mut w, "window.askShapeData", json!({"id": id}));
    fill(&mut w, "ask.Cost", "1,234.60");
    click_on(&mut w, "ask.ok");
    let error = dialog(&w, "ask")["error"].as_str().unwrap_or_default().to_owned();
    assert!(error.contains("\"1,234.60\" is not a currency amount"), "{error}");
    fill(&mut w, "ask.Cost", "$1.234,60");
    fill(&mut w, "ask.Count", "4,5");
    click_on(&mut w, "ask.ok");
    assert_eq!(dialog(&w, "ask"), Value::Null);
    assert_eq!((value_of(&mut w, id, "Cost").as_str(), value_of(&mut w, id, "Count").as_str()), ("1234.6000USD", "4.5"));
}

/// A program is not of the person's region: its comma is a mark of thousands or refuses the text, in every region.
#[test]
fn a_program_gives_an_amount_with_the_point_in_every_region() {
    for tag in ["de-DE", "en-US"] {
        let (mut w, id) = window_of(tag);
        let set = |w: &mut Window, value: &str| w.state_mut().execute("shapedata.set", &json!({"id": id, "page": 1, "row": "Cost", "value": value}));
        assert!(set(&mut w, "1,234.50").is_ok(), "{tag}");
        let refused = set(&mut w, "12,50").unwrap_err().to_string();
        assert!(refused.contains("\"12,50\" is not a currency amount ($1,234.50, 12.5, 12.50 EUR)"), "{tag}: {refused}");
        assert_eq!(value_of(&mut w, id, "Cost"), "1234.5000", "{tag}");
    }
}

/// The pane takes back what it shows: an amount in US dollars that shows with a dollar sign, typed over in a Canadian system, stays in US dollars.
#[test]
fn an_amount_typed_over_with_the_sign_the_pane_shows_keeps_its_currency() {
    diacraft_engine::money::set_system_region(Some("en_CA"));
    let (mut w, id) = window_with_the_pane("en-US");
    execute(&mut w, "shapedata.set", json!({"id": id, "page": 1, "row": "Cost", "value": "12.5 USD"}));
    assert_eq!(shown_in(&w, COST), "$12.50");
    type_in(&mut w, COST, "$13.50");
    assert_eq!(value_of(&mut w, id, "Cost"), "13.5000USD");
}
