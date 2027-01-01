//! Where the reading goes on after a quote or a comment that is never closed.

use super::{Lexer, Quote, Token};

/// Which quotes and comments were found open. After the first of a kind the reading goes on at the next line; a second one ends it, so that no script is gone over more than a few times.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Restarts {
    seen: [bool; Quote::COUNT],
}

impl Restarts {
    /// Puts `lexer` at the line after the one `open` stands on, or answers false when one of its kind was open before.
    pub(crate) fn go_on(&mut self, lexer: &mut Lexer<'_>, open: &Token, quote: Quote) -> bool {
        let Some(seen) = self.seen.get_mut(quote.place()) else { return false };
        let again = !std::mem::replace(seen, true);
        if again {
            lexer.go_on_after_line_of(open);
        }
        again
    }
}
