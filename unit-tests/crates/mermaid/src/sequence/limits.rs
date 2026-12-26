//! The limits: what is at one is read, and what is past it is refused or cut.

use super::{noted, refused, sequence, texts};
use crate::{ErrorKind, MAX_FILE_BYTES, MAX_LABEL_CHARS, MAX_MESSAGES, MAX_NOTES, MAX_PARTICIPANTS, read_sequence};

/// Reads `at`, and is refused `past` in words that hold `words`.
fn holds(at: &str, past: &str, words: &str) {
    sequence(at);
    let error = refused(past);
    assert_eq!((error.kind.clone(), error.line), (ErrorKind::TooLarge, None), "{error}");
    assert!(error.words.contains(words), "{error}");
}

fn lines(count: usize, line: impl Fn(usize) -> String) -> String {
    (0..count).map(line).collect::<Vec<_>>().join("\n")
}

#[test]
fn blocks_have_a_depth_and_a_most() {
    let nested = |count: usize| lines(count, |_| "loop".to_owned()) + &"\nend".repeat(count);
    holds(&nested(32), &nested(33), "32 levels");
    let many = |count| lines(count, |_| "loop\nend".to_owned());
    holds(&many(2_000), &many(2_001), "2000 blocks");
    let sections = |count| "alt\n".to_owned() + &lines(count, |_| "else".to_owned()) + "\nend";
    holds(&sections(5_000), &sections(5_001), "5000 sections");
}

#[test]
fn participants_messages_notes_and_activations_have_a_most() {
    let participants = |count| lines(count, |at| format!("participant p{at}"));
    holds(&participants(MAX_PARTICIPANTS), &participants(MAX_PARTICIPANTS + 1), "500 participants");
    let messages = |count| lines(count, |_| "A->>B: x".to_owned());
    holds(&messages(MAX_MESSAGES), &messages(MAX_MESSAGES + 1), "5000 messages");
    let notes = |count| lines(count, |_| "note over A: x".to_owned());
    holds(&notes(MAX_NOTES), &notes(MAX_NOTES + 1), "5000 notes");
    let bars = |count| lines(count, |_| "activate A".to_owned());
    holds(&bars(5_000), &bars(5_001), "5000 activations");
    let statements = |count| lines(count, |_| "autonumber".to_owned());
    holds(&statements(65_536), &statements(65_537), "65536 statements");
}

#[test]
fn an_id_a_label_and_the_text_have_a_most() {
    let id = |count| format!("participant {}", "a".repeat(count));
    holds(&id(1_024), &id(2_000), "1024 characters");
    let found = sequence(&format!("A->>B: {}", "y".repeat(20_000)));
    assert_eq!(texts(&found)[0].len(), MAX_LABEL_CHARS);
    assert_eq!(noted(&found, "mermaid_label_cut").0, 1);
    let body = "A->>A:\n".repeat((MAX_FILE_BYTES - 16) / 7);
    let error = refused(&body);
    assert!(error.words.contains("5000 messages"), "{error}");
    let too_long = format!("sequenceDiagram\n{}", " ".repeat(MAX_FILE_BYTES));
    assert_eq!(read_sequence(too_long.as_bytes()).unwrap_err().kind, ErrorKind::TooLarge);
}
