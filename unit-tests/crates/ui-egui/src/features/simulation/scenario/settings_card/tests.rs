use serde_json::{Value, json};

use super::{Draft, changes, draft_of};

/// The boxes of a scenario as `simulation.scenario` tells of one that holds nothing of its own but its name.
fn held() -> Draft {
    draft_of(&json!({
        "name": "Today", "description": "", "author": "", "version": "", "start": null, "duration": null, "time_unit": "min",
        "currency": "USD", "seed": 1, "replications": 1, "warm_up": null,
    }))
}

/// What OK writes after `edit`, or the box that refuses.
fn written(edit: impl FnOnce(&mut Draft)) -> Result<Value, &'static str> {
    let (before, mut after) = (held(), held());
    edit(&mut after);
    changes(&before, &after, &["Peak season".to_owned()]).map(Value::Object).map_err(|(at, _)| at)
}

#[test]
fn the_start_of_a_file_fills_the_two_boxes_without_its_zero_seconds() {
    let draft = draft_of(&json!({"start": "2026-03-04T08:00:00Z"}));
    assert_eq!((draft.start_date.as_str(), draft.start_time.as_str()), ("2026-03-04", "08:00"));
    let draft = draft_of(&json!({"start": "2026-03-04T08:00:30Z"}));
    assert_eq!(draft.start_time, "08:00:30");
}

#[test]
fn nothing_changed_writes_nothing() {
    assert_eq!(written(|_| {}), Ok(json!({})));
}

#[test]
fn only_what_changed_is_written_and_a_currency_is_written_in_capital_letters() {
    let changed = written(|draft| {
        draft.name = " With a second clerk ".to_owned();
        draft.currency = "eur".to_owned();
        draft.seed = "7".to_owned();
    });
    assert_eq!(changed, Ok(json!({"name": "With a second clerk", "currency": "EUR", "seed": 7})));
}

#[test]
fn a_box_that_breaks_a_rule_is_named_and_nothing_is_written() {
    assert_eq!(written(|draft| draft.name = "  ".to_owned()), Err("name"));
    assert_eq!(written(|draft| draft.name = "PEAK SEASON".to_owned()), Err("name"));
    assert_eq!(written(|draft| draft.currency = "$".to_owned()), Err("currency"));
    assert_eq!(written(|draft| draft.seed = "1.5".to_owned()), Err("seed"));
    assert_eq!(written(|draft| draft.replications = "1001".to_owned()), Err("replications"));
    assert_eq!(written(|draft| draft.duration.number = "0".to_owned()), Err("duration"));
    assert_eq!(written(|draft| draft.duration.number = "60000000".to_owned()), Err("duration"));
    assert_eq!(written(|draft| draft.warm_up.number = "-1".to_owned()), Err("warmUp"));
    assert_eq!(written(|draft| draft.start_time = "08:00".to_owned()), Err("startDate"));
    assert_eq!(written(|draft| draft.start_date = "4 March".to_owned()), Err("startDate"));
}

#[test]
fn a_warm_up_as_long_as_the_duration_is_refused_under_the_warm_up() {
    let both = |run: &'static str, warm: &'static str| {
        written(move |draft| {
            draft.duration.number = run.to_owned();
            draft.warm_up.number = warm.to_owned();
        })
    };
    assert_eq!(both("60", "60"), Err("warmUp"));
    assert_eq!(both("60", "59"), Ok(json!({"duration": {"constant": 60.0, "unit": "min"}, "warm_up": {"constant": 59.0, "unit": "min"}})));
}

#[test]
fn an_empty_duration_takes_the_duration_of_the_scenario_out() {
    let before = draft_of(&json!({"duration": {"constant": 8.0, "unit": "hour"}, "time_unit": "min", "currency": "USD"}));
    let mut after = before.clone();
    after.duration.number.clear();
    assert_eq!(changes(&before, &after, &[]).map(Value::Object), Ok(json!({"duration": null})));
}

#[test]
fn a_start_is_a_date_and_a_time_and_midnight_without_a_time() {
    let with = |date: &'static str, time: &'static str| {
        written(move |draft| {
            draft.start_date = date.to_owned();
            draft.start_time = time.to_owned();
        })
    };
    assert_eq!(with("2026-03-04", ""), Ok(json!({"start": "2026-03-04T00:00:00"})));
    assert_eq!(with("2026-03-04", "08:30"), Ok(json!({"start": "2026-03-04T08:30:00"})));
    assert_eq!(with("2026-03-04", "25:00"), Err("startTime"));
}
