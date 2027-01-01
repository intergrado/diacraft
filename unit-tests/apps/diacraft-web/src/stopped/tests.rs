//! Tests of the line of a panic (`stopped.rs`): one line, at most 300 characters, and no more written than fits. Tests may unwrap and panic.

use std::cell::Cell;
use std::fmt;

use super::{MOST_CHARS, line};

/// A panic's text as Rust writes it: the place, then the words, on several lines.
#[test]
fn the_lines_of_a_panic_become_one_line() {
    let words = "panicked at src/canvas.rs:12:5:\nindex out of bounds:\r\n\tthe len is 3\n\n  but the index is 7\n";
    assert_eq!(line(&words), "panicked at src/canvas.rs:12:5: index out of bounds: the len is 3 but the index is 7");
    assert_eq!(line(&""), "");
    assert_eq!(line(&" \n\t\n"), "");
}

/// Control characters and the marks that turn the direction of text are gaps, and none begins or ends the line.
#[test]
fn no_control_character_is_left_and_none_begins_or_ends_the_line() {
    let words = "\u{1b}[31mbad\u{0}\u{7}value\u{202e}\u{2028} \n";
    let line = line(&words);
    assert_eq!(line, "[31mbad value");
    assert!(!line.chars().any(char::is_control));
}

/// Five lines of 400 characters, each of one to four bytes: one line of 300 characters, cut between two characters, with an ellipsis.
#[test]
fn a_long_panic_is_one_line_of_at_most_300_characters_with_an_ellipsis() {
    let words = vec!["é漢💥a".repeat(100); 5].join("\n");
    assert_eq!((words.lines().count(), words.chars().count()), (5, 2004));
    let line = line(&words);
    assert_eq!(MOST_CHARS, 300);
    assert_eq!(line.chars().count(), MOST_CHARS);
    assert_eq!(line, format!("{}\u{2026}", words.chars().take(MOST_CHARS - 1).collect::<String>()));
}

#[test]
fn a_text_of_the_bound_is_whole_and_one_character_more_is_cut() {
    let whole = "x".repeat(MOST_CHARS);
    assert_eq!(line(&whole), whole);
    assert_eq!(line(&format!("{whole}\n")), whole, "white space at the end is no character left over");
    assert_eq!(line(&"x".repeat(MOST_CHARS + 1)), format!("{}\u{2026}", "x".repeat(MOST_CHARS - 1)));
    // A space that stands where the cut is does not stay before the ellipsis.
    let spaced = format!("{} yy", "x".repeat(MOST_CHARS - 2));
    assert_eq!(line(&spaced), format!("{}\u{2026}", "x".repeat(MOST_CHARS - 2)));
}

/// A panic's words can be very long: only what fits is formatted, and the rest is never asked for.
#[test]
fn the_words_past_the_line_are_never_written() {
    struct Endless<'a>(&'a Cell<usize>);
    impl fmt::Display for Endless<'_> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            for _ in 0..100_000 {
                f.write_str("0123456789")?;
                self.0.set(self.0.get() + 1);
            }
            Ok(())
        }
    }
    let pieces = Cell::new(0);
    assert_eq!(line(&Endless(&pieces)).chars().count(), MOST_CHARS);
    assert_eq!(pieces.get(), MOST_CHARS / 10);
}
