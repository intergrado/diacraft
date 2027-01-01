//! The hostile parameters that the sweep sends every command: junk values for each documented key, and junk inside the structure of `command.batch`.

use diacraft_engine::param_keys;
use diacraft_testkit::strategies::junk_values;
use serde_json::{Value, json};

use super::HOSTILE_TEXT;

/// Hostile parameters for a command: not an object, an unknown key, then each documented key set to each junk value, and all of them at once.
pub(super) fn junk_params(doc: &str) -> Vec<Value> {
    let keys = param_keys(doc).unwrap();
    let junk = junk_values();
    let mut out = vec![Value::Null, json!([]), json!("str"), json!(42), json!({"unknownKey": 1}), json!({"": 1})];
    // Keys made of control characters: they come back in "unknown parameter" errors.
    for key in HOSTILE_TEXT {
        out.push(json!({ *key: 1 }));
    }
    for key in &keys {
        for v in &junk {
            out.push(json!({ *key: v.clone() }));
        }
    }
    if !keys.is_empty() {
        for v in &junk {
            out.push(Value::Object(keys.iter().map(|k| ((*k).to_owned(), v.clone())).collect()));
        }
    }
    out
}

/// Junk inside `command.batch`'s structure, which the plain junk values do not reach.
pub(super) fn junk_batches() -> Vec<Value> {
    let step = |command: &str, params: Value| json!({"command": command, "params": params});
    vec![
        json!({"commands": [step("command.batch", json!({"commands": []}))]}),
        json!({"commands": [step("page.add", json!({})), step("command.batch", json!({"commands": [step("page.add", json!({}))]}))]}),
        json!({"commands": [{"command": 5}]}),
        json!({"commands": [{"command": "page.add", "params": [1]}]}),
        json!({"commands": [{"command": "page.add", "params": "x"}]}),
        json!({"commands": [{"command": "page.add", "extra": 1}]}),
        json!({"commands": [null, 1, "x", [], {}]}),
        json!({"commands": [step("page.rename", json!({"id": u64::MAX, "name": "x"}))]}),
        json!({"commands": [step("edit.undo", json!({})), step("file.new", json!({}))]}),
        json!({"commands": vec![step("app.version", json!({})); 10_000]}),
        json!({"commands": vec![step("page.add", json!({})); 300]}),
        json!({"commands": vec![step("page.add", json!({"name": "x".repeat(300)})); 3]}),
        // Control characters in a step's command, in a key of its params and in a key of the step.
        json!({"commands": [step(HOSTILE_TEXT[0], json!({}))]}),
        json!({"commands": [step("page.add", json!({}) ), step("page.add", json!({ HOSTILE_TEXT[0]: 1 }))]}),
        json!({"commands": [{"command": "page.add", HOSTILE_TEXT[3]: 1}]}),
        json!({"commands": [step(&format!("{}{}", HOSTILE_TEXT[0].repeat(50), "z".repeat(5000)), json!({}))]}),
    ]
}
