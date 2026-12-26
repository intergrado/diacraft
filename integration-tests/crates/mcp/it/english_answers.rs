//! An agent reads the refusal of a command in English, whatever language is set in the process.

use diacraft_i18n::{Catalogs, install, reason, set_language};
use serde_json::{Value, json};

use crate::{call, talk, tool_text};

const GERMAN: &str = "@msg\tthe page already has a layer named \"{name}\"\tauf der Seite gibt es schon ein Layer „{name}“\n\
    @msg\tnothing to redo\tnichts zu wiederholen\n";

/// The replies to a new drawing, a layer added twice and a Redo with nothing to redo.
fn replies() -> Vec<Value> {
    let layer = json!({"id": "layer.add", "params": {"name": "Pump room"}});
    talk(&[
        call(1, "command_run", json!({"id": "file.new"})),
        call(2, "command_run", layer.clone()),
        call(3, "command_run", layer),
        call(4, "command_run", json!({"id": "edit.redo"})),
    ])
}

#[test]
fn a_refusal_reaches_an_agent_in_english_in_every_language() {
    let english = replies();
    assert!(tool_text(&english[2]).contains("the page already has a layer named \"Pump room\""), "{}", english[2]);
    assert_eq!(english[3]["result"]["isError"], true, "{}", english[3]);
    let catalogs = install(Catalogs::from_owned("de", GERMAN));
    assert!(catalogs.problems().is_empty(), "{:?}", catalogs.problems());
    set_language(catalogs.lang("de").unwrap());
    assert_eq!(reason("nothing to redo"), "nichts zu wiederholen", "the language is set");
    let german = replies();
    for at in [2, 3] {
        assert_eq!(german[at], english[at]);
    }
}
