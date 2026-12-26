use super::*;
use crate::commands::refusal::refusal_reason;
use diacraft_engine::EngineError;

#[test]
fn a_title_is_one_line_and_a_description_keeps_its_line_feeds() {
    assert_eq!(normalise("Pump\nP-101", true), "Pump P-101");
    assert_eq!(normalise("Pump\r\nP-101\rx", true), "Pump P-101 x");
    assert_eq!(normalise("a\r\nb\rc\nd", false), "a\nb\nc\nd");
    assert_eq!(normalise("  spaced  ", true), "  spaced  ", "no trimming");
    assert_eq!(normalise("", false), "");
}

#[test]
fn the_first_characters_are_characters_and_not_bytes() {
    assert_eq!(first_chars("\u{e9}\u{e9}\u{e9}", 2), "\u{e9}\u{e9}");
    assert_eq!(first_chars("e\u{301}x", 2), "e\u{301}", "a combining mark is a character of its own, as the engine counts");
    assert_eq!(first_chars("abc", 10), "abc");
    assert_eq!(first_chars("abc", 0), "");
}

#[test]
fn the_words_of_a_refusal_have_no_command_or_batch_step_in_front() {
    let bad = EngineError::BadParams { cmd: "shape.alt_text".to_owned(), msg: "the title must be at most 32768 characters".to_owned() };
    assert_eq!(refusal_reason(&bad), "the title must be at most 32768 characters");
    let batch = EngineError::Failed {
        cmd: "command.batch".to_owned(),
        msg: "batch step 2 (`shape.alt_text`) failed: invalid parameters for `shape.alt_text`: shape 4 is on layer 1 (\"Held\"), which is locked"
            .to_owned(),
    };
    assert_eq!(refusal_reason(&batch), "shape 4 is on layer 1 (\"Held\"), which is locked");
    let failed =
        EngineError::Failed { cmd: "shape.alt_text".to_owned(), msg: "the title is protected by GUARD and cannot be changed here".to_owned() };
    assert_eq!(refusal_reason(&failed), "the title is protected by GUARD and cannot be changed here");
}

fn entry_of(boxed: &str, ghost: Option<&str>) -> Entry {
    Entry {
        id: 1,
        boxed: boxed.to_owned(),
        ghost: ghost.map(str::to_owned),
        length: boxed.chars().count(),
        long: false,
        protected: false,
        own: !boxed.is_empty(),
        has_text: !boxed.is_empty() || ghost.is_some(),
        master_text: false,
        from_master: ghost.map(|_| String::new()),
        formula: false,
    }
}

#[test]
fn shapes_that_agree_show_their_text_and_shapes_that_differ_say_so() {
    let one = side_of(&[entry_of("Pump", None)], true);
    assert_eq!((one.shown.as_str(), one.mixed, one.hint.as_deref()), ("Pump", false, None));
    let agree = side_of(&[entry_of("Same", None), entry_of("Same", None)], false);
    assert_eq!((agree.shown.as_str(), agree.mixed), ("Same", false));
    let differ = side_of(&[entry_of("A", None), entry_of("B", None)], false);
    assert_eq!((differ.shown.as_str(), differ.mixed, differ.hint.as_deref()), ("", true, Some("(multiple values)")));
    // An own text and an inherited one that read alike differ: one is typed in the box, the other is ghost text.
    let own_and_inherited = side_of(&[entry_of("Valve", None), entry_of("", Some("Valve"))], false);
    assert!(own_and_inherited.mixed);
    let inherited = side_of(&[entry_of("", Some("Valve"))], true);
    assert_eq!((inherited.shown.as_str(), inherited.hint.as_deref()), ("", Some("Valve")));
    assert!(inherited.note.as_deref().is_some_and(|n| n.contains("master")));
    assert_eq!(side_of(&[], false), Side::default());
}

#[test]
fn a_protected_or_a_long_text_takes_no_typing_and_says_why() {
    let mut guarded = entry_of("Long note", None);
    guarded.protected = true;
    let side = side_of(&[guarded], true);
    assert!(side.read_only.as_deref().is_some_and(|w| w.contains("GUARD") && w.contains("protected")) && side.protected);
    let mut long = entry_of("x", None);
    long.long = true;
    long.length = 300;
    let side = side_of(&[long], true);
    let words = side.read_only.unwrap();
    assert!(words.contains("300") && words.contains("255"), "{words}");
}
