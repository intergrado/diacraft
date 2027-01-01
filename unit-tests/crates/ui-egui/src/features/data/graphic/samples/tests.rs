use super::*;

fn item(kind: &str, field: &str) -> Value {
    json!({"type": kind, "field": field})
}

#[test]
fn an_expression_is_drawn_as_the_literal_of_what_it_gives_and_a_label_stays() {
    let graphic = json!({"name": "G", "items": [item("text", "{Cost}"), item("text", "\"a\"&Width"), item("data_bar", "Width*2")]});
    let (drawn, samples) = with_worked_samples(&graphic, |field| Some(if field.starts_with('"') { "say \"hi\"".to_owned() } else { "4".to_owned() }));
    let fields: Vec<&str> = drawn["items"].as_array().unwrap().iter().map(|i| i["field"].as_str().unwrap()).collect();
    assert_eq!(fields, ["{Cost}", "\"say \"\"hi\"\"\"", "4"]);
    assert_eq!(samples, ["say \"hi\"", "4"]);
}

#[test]
fn an_expression_that_gives_nothing_is_the_word_text_or_the_sample_number() {
    let graphic = json!({"items": [item("text", "Width"), item("icon_set", "Width")]});
    let (drawn, samples) = with_worked_samples(&graphic, |_| None);
    assert_eq!(samples, ["Text", SAMPLE_NUMBER]);
    assert_eq!(drawn["items"][0]["field"], "\"Text\"");
}

#[test]
fn a_formula_that_ends_in_an_error_gives_no_text() {
    let answer = |value: Value, unit: Value, shown: &str, error: Value| json!({"value": value, "unit": unit, "shown": shown, "error": error, "parse_error": null});
    assert_eq!(worked_text(&answer(json!("Job On"), Value::Null, "Job On", Value::Null)), Some("Job On".to_owned()));
    assert_eq!(worked_text(&answer(json!(4.5), Value::Null, "4.5000", Value::Null)), Some("4.5".to_owned()));
    assert_eq!(worked_text(&answer(json!(2.0), json!("IN"), "2 in", Value::Null)), Some("2 in".to_owned()));
    assert_eq!(worked_text(&answer(Value::Null, Value::Null, "#REF!", json!("#REF!"))), None);
}
