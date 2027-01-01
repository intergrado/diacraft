//! The table of the report's words: it holds what the engine lists, and the engine takes what it sends.

use diacraft_engine::process_doc::Words;
use serde_json::Value;

use super::{is_taken, table, words};

#[test]
fn the_table_holds_each_word_of_the_engine_once_with_its_english() {
    let mine: Vec<(&str, &str)> = table().iter().map(|(key, english, _)| (*key, *english)).collect();
    let mut sorted = mine.clone();
    sorted.sort_unstable();
    let mut engine: Vec<(&str, &str)> = Words::keys().collect();
    engine.sort_unstable();
    assert_eq!(sorted, engine);
}

#[test]
fn every_word_sent_is_one_the_engine_takes() {
    let sent = words();
    assert_eq!(sent.len(), table().len(), "in English every word is sent");
    assert!(Words::with(&Value::Object(sent)).is_ok());
}

#[test]
fn a_translation_the_engine_would_refuse_is_left_out() {
    assert!(is_taken("Contents", "Inhalt"));
    assert!(is_taken("Diagram of {}", "Diagramm von {}"));
    assert!(!is_taken("Diagram of {}", "Diagramm"), "a pattern keeps its place");
    assert!(is_taken("Contents", &"x".repeat(200)));
    assert!(!is_taken("Contents", &"x".repeat(201)));
}
