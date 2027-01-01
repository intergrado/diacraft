//! Tests of the card's check of `cargo xtask web-dpr` (`dpr/card.rs`): what the page says is read and judged, and the scripts name what the page has. The run in a browser is what the command is
//! for. Tests may unwrap and panic.

use std::fs;

use super::{CARD_ID, Card, RELOAD_ID, judge_running, judge_stopped, parse_card, probe_script, throw_script};

fn card(shown: bool, focus: &str, inert: bool, said: &str) -> Card {
    Card { shown, focus: focus.to_owned(), inert, said: said.to_owned() }
}

/// A page whose program runs shows no card, and its canvas takes the pointer.
#[test]
fn a_running_page_with_a_card_or_an_inert_canvas_fails() {
    assert!(judge_running(&card(false, "diacraft_canvas", false, "")).is_ok());
    let shown = judge_running(&card(true, RELOAD_ID, false, "")).unwrap_err();
    assert!(shown.contains("the card shows"), "{shown}");
    let inert = judge_running(&card(false, "", true, "")).unwrap_err();
    assert!(inert.contains("inert"), "{inert}");
}

/// A stopped program's page shows the card, with the keyboard on Reload, the canvas inert and the words of the panic: each thing that is missing is named.
#[test]
fn a_stopped_page_needs_the_card_the_focus_the_inert_canvas_and_the_words() {
    assert!(judge_stopped(&card(true, RELOAD_ID, true, "panicked at a.rs:1:1: boom"), "panicked at a.rs:1:1: boom").is_ok());
    for (wrong, needle) in [
        (card(false, RELOAD_ID, true, "w"), "the card does not show"),
        (card(true, "diacraft_canvas", true, "w"), "focus"),
        (card(true, RELOAD_ID, false, "w"), "inert"),
        (card(true, RELOAD_ID, true, ""), "words"),
        (card(true, RELOAD_ID, true, "other words"), "words"),
    ] {
        let error = judge_stopped(&wrong, "w").unwrap_err();
        assert!(error.contains(needle), "{wrong:?}: {error}");
    }
}

#[test]
fn the_page_answer_is_read_and_a_bad_one_is_refused() {
    let text = r#"{"shown":true,"focus":"diacraft_reload","inert":true,"said":"boom"}"#;
    assert_eq!(parse_card(text).unwrap(), card(true, "diacraft_reload", true, "boom"));
    for bad in ["", "null", "[]", "{}", r#"{"shown":1,"focus":"","inert":true,"said":""}"#, r#"{"shown":true,"focus":"","inert":true}"#] {
        assert!(parse_card(bad).is_err(), "{bad:?}");
    }
}

/// The error goes to the window as the browser reports one that nobody caught.
#[test]
fn the_error_is_thrown_at_the_window() {
    let trap = throw_script("WebAssembly.RuntimeError");
    assert!(trap.contains("window.dispatchEvent(new ErrorEvent('error'") && trap.contains("error: new WebAssembly.RuntimeError("), "{trap}");
    assert!(throw_script("Error").contains("error: new Error("));
}

#[test]
fn the_ids_of_the_scripts_are_the_pages() {
    let html = fs::read_to_string(xtask::root().join("apps/diacraft-web/index.html")).unwrap();
    for id in [CARD_ID, RELOAD_ID, super::super::CANVAS_ID] {
        assert_eq!(html.matches(&format!("id=\"{id}\"")).count(), 1, "the page has one #{id}");
    }
    let script = probe_script();
    assert!(script.contains(CARD_ID) && script.contains(super::super::CANVAS_ID), "{script}");
}
