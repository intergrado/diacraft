//! What a refused command answers does not follow the language of the window: a program compares the words.

use diacraft_engine::{EngineError, Session};
use diacraft_i18n::{Catalogs, install, reason, set_language};
use serde_json::{Value, json};

/// Ten commands that a new drawing refuses.
fn refused_commands() -> [(&'static str, Value); 10] {
    [
        ("edit.redo", json!({})),
        ("layer.add", json!({"name": ""})),
        ("layer.set", json!({"layer": "Pump room", "lock": true})),
        ("page.rename", json!({"id": 99, "name": "Ground floor"})),
        ("shape.delete", json!({"ids": [99], "page": 1})),
        ("shape.drop", json!({"master": "rectangle", "page": 99, "x": 1.0, "y": 1.0})),
        ("shape.move", json!({"ids": [99], "dx": 1.0, "dy": 0.0, "page": 1})),
        ("shape.set_text", json!({"id": 99, "page": 1, "text": "Pump 3"})),
        ("sheet.set_cell", json!({"id": 99, "page": 1, "cell": "PinX", "formula": "1"})),
        ("drawing.compare", json!({"other": "/no such folder/plan.vsdx"})),
    ]
}

/// The refusals of the ten commands, each in a session of its own.
fn refusals() -> Vec<EngineError> {
    let mut found = Vec::new();
    for (id, params) in refused_commands() {
        let mut session = Session::isolated();
        session.execute("file.new", &json!({})).unwrap();
        found.push(session.execute(id, &params).expect_err(id));
    }
    found
}

/// The reason alone, as the window looks it up.
fn reason_in(error: &EngineError) -> String {
    match error {
        EngineError::BadParams { msg, .. } | EngineError::Failed { msg, .. } | EngineError::Disabled { reason: msg, .. } => msg.clone(),
        other => panic!("another kind of refusal: {other:?}"),
    }
}

#[test]
fn a_refused_command_answers_the_same_words_in_every_language() {
    let english = refusals();
    let reasons: std::collections::BTreeSet<String> = english.iter().map(reason_in).collect();
    let rows: String = reasons.iter().map(|said| format!("@msg\t{}\tabgelehnt\n", said.replace('\\', "\\\\"))).collect();
    let catalogs = install(Catalogs::from_owned("de", &rows));
    assert!(catalogs.problems().is_empty(), "{:?}", catalogs.problems());
    set_language(catalogs.lang("de").unwrap());
    for said in &reasons {
        assert_eq!(reason(said), "abgelehnt", "the window would translate it");
    }
    let said = |errors: &[EngineError]| errors.iter().map(ToString::to_string).collect::<Vec<_>>();
    assert_eq!(said(&refusals()), said(&english));
}
