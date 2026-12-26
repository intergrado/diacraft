//! The text of several tokens in a row, as the script writes them.

use crate::clean::is_kept;
use crate::lex::{Kind, Token};
use crate::source::Source;

/// How a phrase is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Style {
    /// A type: no space before or after a bracket where none may stand, and no quotes round its names.
    Type,
    /// A value or an expression.
    Value,
}

/// The text of tokens in a row. White space and comments between two are one space, and so is a run of white space with a line end or a tab inside quotes.
#[derive(Debug)]
pub(crate) struct Phrase {
    text: String,
    style: Style,
    /// How many more characters it may have.
    room: usize,
    cut: bool,
    /// Where the token before ended, and whether no space may follow it.
    end: Option<usize>,
    tight: bool,
    /// How many parentheses are open.
    depth: usize,
    /// Whether the space at its end stands for a line end or a tab.
    broken: bool,
}

impl Phrase {
    /// An empty one that keeps `most` characters.
    pub(crate) fn new(style: Style, most: usize) -> Phrase {
        Phrase { text: String::new(), style, room: most, cut: false, end: None, tight: false, depth: 0, broken: false }
    }

    /// The text of `tokens`, and whether some of it was cut.
    pub(crate) fn of(style: Style, most: usize, source: &Source<'_>, tokens: &[Token]) -> (String, bool) {
        let mut phrase = Phrase::new(style, most);
        for token in tokens {
            if phrase.cut {
                break;
            }
            phrase.add(source, token);
        }
        phrase.finish()
    }

    fn add(&mut self, source: &Source<'_>, token: &Token) {
        let bracket = |mark: &str| token.kind == Kind::Mark && source.raw(token) == mark;
        let is_type = self.style == Style::Type;
        let joined =
            is_type && (self.tight || matches!(token.kind, Kind::Open | Kind::Close | Kind::Comma | Kind::Period) || bracket("[") || bracket("]"));
        if self.end.is_some_and(|end| end < token.start) && !joined {
            self.push(' ');
        }
        if is_type && self.depth == 0 && matches!(token.kind, Kind::Name(_)) {
            self.push_all(source.characters(token));
        } else {
            self.push_all(source.raw(token).chars());
        }
        match token.kind {
            Kind::Open => self.depth = self.depth.saturating_add(1),
            Kind::Close => self.depth = self.depth.saturating_sub(1),
            _ => {}
        }
        self.tight = matches!(token.kind, Kind::Open | Kind::Period) || bracket("[");
        self.end = Some(token.end);
    }

    fn push_all(&mut self, characters: impl Iterator<Item = char>) {
        for c in characters {
            if self.cut {
                return;
            }
            self.push(c);
        }
    }

    fn push(&mut self, c: char) {
        let breaks = matches!(c, '\t' | '\n' | '\u{b}' | '\u{c}' | '\r');
        self.broken = breaks || (self.broken && c == ' ');
        if self.broken && self.text.ends_with(' ') || !(breaks || is_kept(c)) {
            return;
        }
        if self.room == 0 {
            self.cut = true;
            return;
        }
        self.room = self.room.saturating_sub(1);
        self.text.push(if breaks { ' ' } else { c });
    }

    fn finish(mut self) -> (String, bool) {
        self.text.truncate(self.text.trim_end().len());
        (self.text, self.cut)
    }
}
