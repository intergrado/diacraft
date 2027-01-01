use std::collections::BTreeSet;

use serde_json::json;

use super::*;

#[test]
fn every_word_has_a_key_of_its_own_and_a_text() {
    let keys: Vec<(&str, &str)> = Words::keys().collect();
    assert_eq!(keys.len(), Label::ALL.len());
    assert_eq!(keys.iter().map(|(key, _)| *key).collect::<BTreeSet<_>>().len(), keys.len(), "two words of one key");
    for (key, english) in keys {
        assert!(key.bytes().all(|byte| byte.is_ascii_lowercase() || byte == b'_'), "{key}");
        assert!(!english.trim().is_empty() && english.len() <= MAX_CHARS && english.matches(PLACE).count() <= 1, "{key}: {english}");
    }
}

#[test]
fn a_text_given_stands_for_the_english_and_the_others_stay() {
    let words = Words::with(&json!({"contents": "Inhalt", "lane": "  ", "start_event_of": "Startereignis: {}"})).unwrap();
    assert_eq!((words.of(Label::Contents), words.of(Label::Lane), words.of(Label::Otherwise)), ("Inhalt", "Lane", "Otherwise"));
    assert_eq!(words.filled(Label::StartEventOf, "Nachricht {}"), "Startereignis: Nachricht {}", "the text put in is no pattern");
    assert_eq!(Words::with(&json!({})).unwrap(), Words::default());
    let every: serde_json::Map<String, Value> = Words::keys().map(|(key, english)| (key.to_owned(), Value::from(english))).collect();
    let words = Words::with(&Value::Object(every)).unwrap();
    assert!(Label::ALL.iter().all(|label| words.of(*label) == label.english()), "what is given out is taken");
}

#[test]
fn a_key_a_length_and_a_pattern_that_do_not_fit_are_refused_in_words() {
    assert!(Words::with(&json!({"contents": "ä".repeat(200)})).is_ok());
    for (texts, words) in [
        (json!({"inhalt": "Inhalt"}), "A process document has no word \"inhalt\"."),
        (json!({"contents": "ä".repeat(201)}), "The word \"contents\" takes a text of at most 200 characters."),
        (json!({"contents": 7}), "The word \"contents\" takes a text of at most 200 characters."),
        (json!({"end_event_of": "Ende"}), "The word \"end_event_of\" takes a text with {} in it, as in \"{} End Event\"."),
        (json!(["Inhalt"]), "The words of a process document are an object of texts by key."),
    ] {
        let refused = Words::with(&texts).unwrap_err();
        assert!(refused.bad_params);
        assert_eq!(refused.message, words);
    }
}
