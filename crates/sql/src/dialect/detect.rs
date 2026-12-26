//! Which dialect a script is written in, told from the marks each leaves.

use super::mark::Mark;
use crate::Dialect;
use crate::ledger::Ledger;
use crate::lex::{Kind, Lexer, Quote, Restarts, Token};
use crate::source::Source;
use crate::split::is_property;

/// Most bytes of the text that are looked at.
const LOOKED_AT: usize = 1 << 20;

/// The marks found in a script, and what stands before the next token.
struct Detector<'a> {
    source: Source<'a>,
    lexer: Lexer<'a>,
    /// The marks that were found, each once.
    found: Vec<Mark>,
    /// The three tokens before, the last one first.
    before: [Option<Token>; 3],
    /// The first token of the statement. `None` between two.
    first: Option<Token>,
}

impl Detector<'_> {
    fn mark(&mut self, mark: Mark, holds: bool) {
        if holds && !self.found.contains(&mark) {
            self.found.push(mark);
        }
    }

    /// Whether the token `back` before the next one is this word.
    fn was(&self, back: usize, word: &str) -> bool {
        self.before.get(back).copied().flatten().is_some_and(|token| self.source.is(&token, word))
    }

    /// Looks at `token`, the next one.
    fn next(&mut self, token: Token) {
        if token.first && self.is_command_line(&token) {
            self.lexer.take_line();
            self.first = None;
            self.before = [None; 3];
            return;
        }
        match token.kind {
            Kind::Word => self.word(&token),
            Kind::Name(quote) => self.name(&token, quote),
            Kind::String => {
                let touched = self.before[0].filter(|before| before.touches(&token));
                self.mark(Mark::AlternativeQuote, touched.is_some_and(|before| self.source.is(&before, "Q") || self.source.is(&before, "NQ")));
            }
            Kind::Equals => self.mark(Mark::Engine, self.was(0, "ENGINE")),
            Kind::Open => self.mark(Mark::Identity, self.was(0, "IDENTITY")),
            Kind::Mark => self.other(&token),
            _ => {}
        }
        self.first = if token.kind == Kind::Delimiter { None } else { self.first.or(Some(token)) };
        self.before = [Some(token), self.before[0], self.before[1]];
    }

    /// Whether `token`, the first of its line, makes it a line of a client program, which is a mark.
    fn is_command_line(&mut self, token: &Token) -> bool {
        let raw = self.source.raw(token);
        let between = self.first.is_none();
        let after = self.source.text.as_bytes().get(token.end);
        let mark = match raw {
            "\\" if between => Mark::BackslashLine,
            "." if between && after.is_some_and(u8::is_ascii_alphabetic) => Mark::PeriodLine,
            "/" if self.lexer.rest_of_line().trim().is_empty() => Mark::SlashLine,
            _ if self.source.is(token, "DELIMITER") => Mark::DelimiterLine,
            _ if self.source.is(token, "GO") && self.lexer.is_go_line() => Mark::GoLine,
            _ => return false,
        };
        self.mark(mark, true);
        true
    }

    fn word(&mut self, token: &Token) {
        let source = self.source;
        let is = |word: &str| source.is(token, word);
        self.mark(Mark::AutoIncrement, is("AUTO_INCREMENT"));
        self.mark(Mark::Autoincrement, is("AUTOINCREMENT"));
        self.mark(Mark::WithoutRowid, is("ROWID") && self.was(0, "WITHOUT"));
        self.mark(Mark::Pragma, is("PRAGMA") && self.first.is_none());
        self.mark(Mark::Clustered, is("CLUSTERED") || is("NONCLUSTERED"));
        self.mark(Mark::QuotedIdentifier, is("QUOTED_IDENTIFIER") && self.was(0, "SET"));
        self.mark(Mark::ExtendedProperty, is_property(&source, token));
        self.mark(Mark::Varchar2, is("VARCHAR2"));
        self.mark(Mark::AlterTableOnly, is("ONLY") && self.was(0, "TABLE") && self.was(1, "ALTER"));
        let copies = self.first.is_some_and(|first| source.is(&first, "COPY"));
        self.mark(Mark::CopyFromStdin, copies && is("STDIN") && self.was(0, "FROM"));
        self.data_type(token);
    }

    fn name(&mut self, token: &Token, quote: Quote) {
        self.mark(Mark::Backtick, quote == Quote::Back);
        let table = self.was(0, "TABLE") && (self.was(1, "CREATE") || self.was(1, "ALTER"));
        self.mark(Mark::BracketedTable, quote == Quote::Bracket && table);
        self.mark(Mark::ExtendedProperty, is_property(&self.source, token));
        self.data_type(token);
    }

    /// Looks at `token` as the type of a column, which it is after a name that starts an element of a list or a clause.
    fn data_type(&mut self, token: &Token) {
        let named = self.before[0].is_some_and(|name| name.kind.is_name());
        let starts = self.before[1].is_some_and(|before| matches!(before.kind, Kind::Open | Kind::Comma))
            || ["ADD", "COLUMN", "MODIFY"].into_iter().any(|word| self.was(1, word));
        if !named || !starts {
            return;
        }
        let source = self.source;
        let is = |word: &str| source.characters(token).map(|c| c.to_ascii_lowercase()).eq(word.chars());
        self.mark(Mark::SerialType, is("serial") || is("bigserial") || is("smallserial"));
        self.mark(Mark::Nvarchar, is("nvarchar"));
        self.mark(Mark::NumberType, is("number"));
    }

    /// Looks at a mark: the second of two colons, or the first of a dollar quote.
    fn other(&mut self, token: &Token) {
        let raw = self.source.raw(token);
        let colon = self.before[0].is_some_and(|before| before.touches(token) && self.source.raw(&before) == ":");
        self.mark(Mark::DoubleColon, raw == ":" && colon);
        if raw == "$" {
            let quote = self.lexer.tag_end(token.start).is_some();
            self.mark(Mark::DollarQuote, quote);
        }
    }

    /// The dialect with the most marks, or `other` when there are none or two dialects have as many.
    fn answer(&self) -> Dialect {
        let count = |dialect: Dialect| self.found.iter().filter(|mark| mark.dialect() == dialect).count();
        let most = Dialect::ALL.into_iter().map(count).max().unwrap_or_default();
        let mut best = Dialect::ALL.into_iter().filter(|dialect| most > 0 && count(*dialect) == most);
        match (best.next(), best.next()) {
            (Some(dialect), None) => dialect,
            _ => Dialect::Other,
        }
    }
}

/// The dialect of `text`, as the marks in its first part tell it.
pub(crate) fn detect(text: &str, ledger: &mut Ledger) -> Dialect {
    let part = text.get(..text.floor_char_boundary(LOOKED_AT)).unwrap_or(text);
    let source = Source { text: part, dialect: Dialect::Other };
    let mut detector = Detector { source, lexer: Lexer::new(source), found: Vec::new(), before: [None; 3], first: None };
    let mut restarts = Restarts::default();
    loop {
        let token = detector.lexer.next();
        match token.kind {
            Kind::End => break,
            Kind::Unclosed(quote) if !restarts.go_on(&mut detector.lexer, &token, quote) => break,
            Kind::Unclosed(_) => {}
            _ => detector.next(token),
        }
        ledger.work.looked(1);
    }
    let versioned = detector.lexer.passed_versioned();
    detector.mark(Mark::VersionedComment, versioned);
    ledger.work.passed(detector.lexer.take_work());
    detector.answer()
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sql/src/dialect/detect/tests.rs"]
mod tests;
