//! The one line of a panic that the card of a stopped program shows.
//!
//! The program is built with `panic = "abort"`: when it panics it ends, and its own code cannot be trusted to draw. The page's script (`loader.js`, part 5) shows the card, and
//! the hook in `web` leaves it the words. They are cut here, away from the browser, so that they are tested on every target.

#[cfg(target_arch = "wasm32")]
pub(crate) mod web;

use std::fmt::{self, Write as _};

/// The most characters of the line, the ellipsis counted.
pub const MOST_CHARS: usize = 300;

/// What a line that was cut ends with.
const ELLIPSIS: char = '\u{2026}';

/// The line as it is written: its text, whether a space is owed before the next character, and whether words were left out.
#[derive(Default)]
struct Line {
    text: String,
    chars: usize,
    gap: bool,
    cut: bool,
}

impl Line {
    /// The line, an ellipsis at its end when words were left out.
    fn finish(mut self) -> String {
        if self.cut {
            if self.chars >= MOST_CHARS {
                self.text.pop();
            }
            while self.text.ends_with(' ') {
                self.text.pop();
            }
            self.text.push(ELLIPSIS);
        }
        self.text
    }
}

impl fmt::Write for Line {
    /// Takes `words` as far as they fit. A full line answers `Err`, which ends the formatting before the rest of the words is made.
    fn write_str(&mut self, words: &str) -> fmt::Result {
        for c in words.chars() {
            if is_gap(c) {
                self.gap = !self.text.is_empty();
                continue;
            }
            let room = 1 + usize::from(self.gap);
            if self.chars + room > MOST_CHARS {
                self.cut = true;
                return Err(fmt::Error);
            }
            if self.gap {
                self.text.push(' ');
                self.gap = false;
            }
            self.text.push(c);
            self.chars += room;
        }
        Ok(())
    }
}

/// `words` as one line of at most [`MOST_CHARS`] characters: every run of white space, control characters and marks of text direction is one space, with none at either end.
/// A text that is cut ends with an ellipsis, and what lies past the cut is never formatted.
pub fn line(words: &dyn fmt::Display) -> String {
    let mut line = Line::default();
    // An `Err` is the line saying that it is full, which is how the formatting of a long text stops early.
    let _ = write!(line, "{words}");
    line.finish()
}

/// Whether `c` is no part of the line: white space, a control character, or a mark that turns the direction of the text around it.
fn is_gap(c: char) -> bool {
    c.is_whitespace() || c.is_control() || matches!(c, '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

#[cfg(test)]
#[path = "../../../unit-tests/apps/diacraft-web/src/stopped/tests.rs"]
mod tests;
