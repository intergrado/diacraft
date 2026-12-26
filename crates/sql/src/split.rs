//! The statements of a script: where each ends, and what its first words say it is.
//!
//! The commands of client programs between statements are passed over, and so are the data after `COPY` and the statements inside a routine. Only the tokens of a statement that is read are
//! kept.

mod blocks;
mod head;
mod what;

pub(crate) use head::is_property;
pub(crate) use what::What;

use blocks::Blocks;
use head::Head;

use crate::ledger::Ledger;
use crate::lex::{Kind, Lexer, Quote, Restarts, Token};
use crate::source::Source;
use crate::{Dialect, Error, ProblemCode};

/// Most words between `CREATE` and `TABLE` where a new table ends a statement with a parenthesis open.
const BEFORE_TABLE: usize = 8;

pub(crate) struct Splitter<'a> {
    source: Source<'a>,
    lexer: Lexer<'a>,
    restarts: Restarts,
    /// A token that ended a statement and starts the next.
    pending: Option<Token>,
    /// Those of the last statement, as many as are kept.
    tokens: Vec<Token>,
    /// Most tokens kept of one statement.
    most: usize,
    /// Whether nothing more is read.
    ended: bool,
}

/// A statement, whose tokens the splitter holds.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Statement {
    pub(crate) what: What,
    /// Its first token.
    pub(crate) first: Token,
    pub(crate) ending: Ending,
}

/// How a statement ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ending {
    /// At its mark, at a line that starts another, or at the end of the text.
    Whole,
    /// At a line that makes a table, with a parenthesis open.
    Interrupted,
    /// At a quote or a comment that is never closed, which is told already.
    Broken,
    /// It is longer than is read.
    TooLong,
}

/// A statement while it is read.
struct Open {
    first: Token,
    head: Head,
    what: Option<What>,
    /// How many parentheses are open.
    depth: usize,
    blocks: Blocks,
    too_long: bool,
    /// Whether the last word was `FROM`, and whether `FROM stdin` was read.
    from: bool,
    from_stdin: bool,
}

impl<'a> Splitter<'a> {
    pub(crate) fn new(source: Source<'a>, most: usize) -> Splitter<'a> {
        Splitter { source, lexer: Lexer::new(source), restarts: Restarts::default(), pending: None, tokens: Vec::new(), most, ended: false }
    }

    /// The tokens of the last statement.
    pub(crate) fn tokens(&self) -> &[Token] {
        &self.tokens
    }

    /// The next statement, or `None` when there is none.
    pub(crate) fn next(&mut self, ledger: &mut Ledger) -> Result<Option<Statement>, Error> {
        self.tokens.clear();
        let statement = match self.start(ledger) {
            Some(first) => Some(self.statement(first, ledger)?),
            None => None,
        };
        ledger.work.passed(self.lexer.take_work());
        Ok(statement)
    }

    fn token(&mut self) -> Token {
        self.pending.take().unwrap_or_else(|| self.lexer.next())
    }

    /// The first token of the next statement. What stands between two is passed over.
    fn start(&mut self, ledger: &mut Ledger) -> Option<Token> {
        while !self.ended {
            let token = self.token();
            match token.kind {
                Kind::End => {
                    self.ended = true;
                    if let Some(open) = self.lexer.open_versioned() {
                        ledger.tell(open.start, ProblemCode::CommentNotClosed, None, self.source.line_from(open.start));
                    }
                }
                Kind::Delimiter => {}
                Kind::Unclosed(quote) => self.go_on(&token, quote, ledger),
                _ if token.first && self.skips_line(&token) => {
                    self.lexer.take_line();
                }
                _ => return Some(token),
            }
        }
        None
    }

    /// Whether `token`, the first of a line between two statements, makes the line a command of a client program.
    fn skips_line(&mut self, token: &Token) -> bool {
        let raw = self.source.raw(token);
        match self.source.dialect {
            Dialect::PostgreSql if raw == "\\" => true,
            Dialect::Sqlite if raw == "." || raw.starts_with('#') => true,
            Dialect::MySql if self.source.is(token, "DELIMITER") => {
                if let Some(delimiter) = self.lexer.rest_of_line().split_whitespace().next() {
                    self.lexer.set_delimiter(delimiter);
                }
                true
            }
            _ => self.is_batch_end(token),
        }
    }

    /// Whether `token`, the first of its line, makes the line one that ends a batch: `GO`, or in Oracle `/`.
    fn is_batch_end(&mut self, token: &Token) -> bool {
        if self.source.is(token, "GO") {
            return self.lexer.is_go_line();
        }
        self.source.dialect == Dialect::Oracle && self.source.raw(token) == "/" && self.lexer.rest_of_line().trim().is_empty()
    }

    fn statement(&mut self, first: Token, ledger: &mut Ledger) -> Result<Statement, Error> {
        let mut open =
            Open { first, head: Head::new(), what: None, depth: 0, blocks: Blocks::default(), too_long: false, from: false, from_stdin: false };
        let mut token = first;
        let ending = loop {
            self.take(&mut open, token, ledger)?;
            token = self.token();
            if let Some(ending) = self.ending(&open, &token, ledger) {
                break ending;
            }
        };
        let what = open.what.unwrap_or(What::Other);
        what.count(&mut ledger.passed);
        if what == What::Copy && open.from_stdin && token.kind == Kind::Delimiter && self.source.dialect == Dialect::PostgreSql {
            self.skip_data(&first, ledger);
        }
        Ok(Statement { what, first, ending: if open.too_long && ending != Ending::Broken { Ending::TooLong } else { ending } })
    }

    /// Reads `token` as the next of the statement.
    fn take(&mut self, open: &mut Open, token: Token, ledger: &mut Ledger) -> Result<(), Error> {
        ledger.work.looked(1);
        match token.kind {
            Kind::Open => open.depth = open.depth.saturating_add(1),
            Kind::Close => open.depth = open.depth.saturating_sub(1),
            _ => {}
        }
        match open.what {
            None => {
                open.what = open.head.next(&self.source, &token);
            }
            Some(What::Routine) => open.blocks.next(&self.source, &token),
            Some(What::Copy) => {
                open.from_stdin |= open.from && self.source.is(&token, "STDIN");
                open.from = self.source.is(&token, "FROM");
            }
            Some(_) => {}
        }
        let most = open.what.map_or(self.most, |what| what.tokens_kept(self.most));
        if most == 0 {
            self.tokens.clear();
        } else if self.tokens.len() < most {
            self.make_room(ledger)?;
            self.tokens.push(token);
        } else {
            open.too_long |= most == self.most;
        }
        Ok(())
    }

    /// Takes the memory of more tokens before it is needed.
    fn make_room(&mut self, ledger: &mut Ledger) -> Result<(), Error> {
        let capacity = self.tokens.capacity();
        if self.tokens.len() < capacity {
            return Ok(());
        }
        let more = capacity.max(64);
        ledger.budget.take(more.saturating_mul(size_of::<Token>()))?;
        self.tokens.try_reserve_exact(more).map_err(|_| Error::OutOfMemory)
    }

    /// How the statement ends before `token`, if it does.
    fn ending(&mut self, open: &Open, token: &Token, ledger: &mut Ledger) -> Option<Ending> {
        let routine = open.what == Some(What::Routine);
        match token.kind {
            Kind::End => {
                if routine {
                    ledger.tell(open.first.start, ProblemCode::RoutineNotEnded, None, self.source.line_from(open.first.start));
                }
                Some(Ending::Whole)
            }
            Kind::Unclosed(quote) => {
                self.go_on(token, quote, ledger);
                Some(Ending::Broken)
            }
            Kind::Delimiter if !routine || self.ends_routine(open) => Some(Ending::Whole),
            Kind::Word | Kind::Mark if token.first => self.ending_line(open, token, routine),
            _ => None,
        }
    }

    /// Whether the mark that ends a statement ends this routine.
    fn ends_routine(&self, open: &Open) -> bool {
        match self.source.dialect {
            Dialect::SqlServer | Dialect::Oracle => false,
            _ => self.lexer.delimiter_changed() || open.blocks.are_closed(),
        }
    }

    /// How the statement ends before the line that `token` starts, if it does.
    fn ending_line(&mut self, open: &Open, token: &Token, routine: bool) -> Option<Ending> {
        let between = open.depth == 0 && !routine;
        let anywhere = self.source.dialect == Dialect::SqlServer || !self.source.is(token, "GO");
        if (between || anywhere) && self.is_batch_end(token) {
            self.lexer.take_line();
            return Some(Ending::Whole);
        }
        if routine {
            return None;
        }
        let create = self.source.is(token, "CREATE");
        let ends = if open.depth > 0 {
            create && self.lexer.comes_next("TABLE", BEFORE_TABLE)
        } else {
            create
                || self.source.is(token, "GO")
                || (self.source.is(token, "ALTER") && self.lexer.comes_next("TABLE", 0))
                || (self.source.dialect == Dialect::MySql && self.source.is(token, "DELIMITER"))
        };
        if !ends {
            return None;
        }
        self.pending = Some(*token);
        Some(if open.depth > 0 { Ending::Interrupted } else { Ending::Whole })
    }

    /// Tells the quote or comment `open` that is never closed, and goes on at the next line, or ends the reading at the second of its kind.
    fn go_on(&mut self, open: &Token, quote: Quote, ledger: &mut Ledger) {
        self.ended = !self.restarts.go_on(&mut self.lexer, open, quote);
        let code = match quote {
            _ if self.ended => ProblemCode::ReadingStopped,
            Quote::Comment => ProblemCode::CommentNotClosed,
            _ => ProblemCode::QuoteNotClosed,
        };
        ledger.tell(open.start, code, None, self.source.line_from(open.start));
    }

    /// Passes over the data after `COPY … FROM stdin`, up to the line that ends it.
    fn skip_data(&mut self, first: &Token, ledger: &mut Ledger) {
        self.lexer.take_line();
        while let Some(line) = self.lexer.take_line() {
            if line == "\\." {
                return;
            }
        }
        ledger.tell(first.start, ProblemCode::CopyNotEnded, None, self.source.line_from(first.start));
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/sql/src/split/tests.rs"]
mod tests;
