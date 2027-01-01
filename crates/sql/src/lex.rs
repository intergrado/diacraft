//! The words, quoted texts and marks of a script, and the line each starts on.
//!
//! The dialect decides what is a comment and where a quoted text ends. Each byte is passed over once, and once more where its end is looked for; a quote or a comment that is never closed is
//! a token of its own, after which [`Restarts`] says where the reading goes on.

mod characters;
mod quote;
mod restarts;
mod token;

pub(crate) use characters::Characters;
pub(crate) use quote::Quote;
pub(crate) use restarts::Restarts;
pub(crate) use token::{Kind, Token};

use crate::Dialect;
use crate::source::Source;

/// Most bytes of what a `DELIMITER` line sets.
const DELIMITER_BYTES: usize = 64;

/// The words after which a name may stand with nothing between.
const BEFORE_A_NAME: [&str; 12] = ["TABLE", "REFERENCES", "COLUMN", "CONSTRAINT", "KEY", "INDEX", "ON", "ADD", "INTO", "EXISTS", "ONLY", "USE"];

#[derive(Clone)]
pub(crate) struct Lexer<'a> {
    source: Source<'a>,
    /// Where the next token is looked for, and the line that is.
    at: usize,
    line: usize,
    /// Whether the line has a token before `at`.
    begun: bool,
    /// What ends a statement in place of `;`.
    delimiter: Option<&'a str>,
    /// How many of MySQL's comments that hold text of the script are open, and where the first one is.
    versioned: usize,
    versioned_at: Option<Token>,
    passed_versioned: bool,
    previous: Option<Token>,
    /// How many bytes were gone over, a byte once for each time.
    work: usize,
}

impl<'a> Lexer<'a> {
    pub(crate) fn new(source: Source<'a>) -> Lexer<'a> {
        Lexer {
            source,
            at: 0,
            line: 1,
            begun: false,
            delimiter: None,
            versioned: 0,
            versioned_at: None,
            passed_versioned: false,
            previous: None,
            work: 0,
        }
    }

    /// The next token. At the end of the text, and at an unclosed one, the same is given again.
    pub(crate) fn next(&mut self) -> Token {
        let closed = self.skip();
        let start = self.at;
        let (kind, end) = if closed { self.scan(start) } else { (Kind::Unclosed(Quote::Comment), self.source.text.len()) };
        let token = Token { kind, first: !self.begun, line: self.line, start, end };
        if !matches!(kind, Kind::Unclosed(_) | Kind::End) {
            self.go_to(end);
            self.begun = true;
            self.previous = Some(token);
        }
        token
    }

    /// The bytes gone over since it was last asked.
    pub(crate) fn take_work(&mut self) -> usize {
        std::mem::take(&mut self.work)
    }

    /// Whether `word` comes next, after at most `most` other words.
    pub(crate) fn comes_next(&mut self, word: &str, most: usize) -> bool {
        let mut ahead = self.clone();
        let mut found = false;
        for _ in 0..=most {
            let token = ahead.next();
            found = self.source.is(&token, word);
            if found || token.kind != Kind::Word {
                break;
            }
        }
        self.work = ahead.work;
        found
    }

    /// Whether a comment written as MySQL's that hold text of the script was passed over as a plain one.
    pub(crate) fn passed_versioned(&self) -> bool {
        self.passed_versioned
    }

    /// The first of MySQL's comments that hold text of the script which is still open.
    pub(crate) fn open_versioned(&self) -> Option<Token> {
        self.versioned_at.filter(|_| self.versioned > 0)
    }

    /// Whether a `DELIMITER` line changed what ends a statement.
    pub(crate) fn delimiter_changed(&self) -> bool {
        self.delimiter.is_some()
    }

    /// Ends statements at `delimiter` from here on, or at `;`.
    pub(crate) fn set_delimiter(&mut self, delimiter: &'a str) {
        let most = delimiter.floor_char_boundary(DELIMITER_BYTES);
        self.delimiter = delimiter.get(..most).filter(|delimiter| !matches!(*delimiter, "" | ";"));
    }

    /// What is left of the line.
    pub(crate) fn rest_of_line(&mut self) -> &'a str {
        let rest = self.source.text.get(self.at..).unwrap_or_default();
        let length = rest.bytes().position(|byte| matches!(byte, b'\n' | b'\r')).unwrap_or(rest.len());
        self.work = self.work.saturating_add(length);
        rest.get(..length).unwrap_or_default()
    }

    /// Goes to the start of the next line, and gives what was left of this one. `None` at the end of the text.
    pub(crate) fn take_line(&mut self) -> Option<&'a str> {
        if self.at >= self.source.text.len() {
            return None;
        }
        let rest = self.rest_of_line();
        let end = self.at.saturating_add(rest.len());
        let ends = if self.starts_with_at(end, "\r\n") { 2 } else { usize::from(end < self.source.text.len()) };
        self.go_to(end.saturating_add(ends));
        self.previous = None;
        Some(rest)
    }

    /// Goes to the line after the one `open` starts on. MySQL's comments that were open are forgotten.
    fn go_on_after_line_of(&mut self, open: &Token) {
        self.at = open.start;
        self.line = open.line;
        self.versioned = 0;
        self.take_line();
    }

    /// Whether the line holds nothing but the word before `at`, which is `GO`: a whole number and a comment may follow it.
    pub(crate) fn is_go_line(&mut self) -> bool {
        let rest = self.rest_of_line().trim_start();
        let rest = rest.trim_start_matches(|c: char| c.is_ascii_digit()).trim_start();
        match rest.strip_prefix("/*") {
            Some(comment) => comment.split_once("*/").is_none_or(|(_, after)| after.trim_start().is_empty()),
            None => rest.is_empty() || rest.starts_with("--"),
        }
    }

    fn byte(&self, at: usize) -> Option<u8> {
        self.source.text.as_bytes().get(at).copied()
    }

    fn starts_with_at(&self, at: usize, wanted: &str) -> bool {
        self.source.text.as_bytes().get(at..).is_some_and(|rest| rest.starts_with(wanted.as_bytes()))
    }

    /// Goes on to `end`, and counts the line ends between.
    fn go_to(&mut self, end: usize) {
        for at in self.at..end {
            if self.ends_line(at) {
                self.line = self.line.saturating_add(1);
                self.begun = false;
            }
        }
        self.work = self.work.saturating_add(end.saturating_sub(self.at));
        self.at = end;
    }

    /// Whether a line ends with the byte at `at`: a line feed, or a carriage return with none after it.
    fn ends_line(&self, at: usize) -> bool {
        match self.byte(at) {
            Some(b'\n') => true,
            Some(b'\r') => self.byte(at.saturating_add(1)) != Some(b'\n'),
            _ => false,
        }
    }

    /// Passes over white space and comments. False at a comment that is never closed.
    fn skip(&mut self) -> bool {
        loop {
            let at = self.at;
            let Some(byte) = self.byte(at) else { return true };
            let comment_to_line_end = match byte {
                b'-' => {
                    self.starts_with_at(at, "--") && (self.source.dialect != Dialect::MySql || self.byte(at.saturating_add(2)).is_none_or(is_space))
                }
                b'#' => self.source.dialect == Dialect::MySql,
                _ => false,
            };
            if comment_to_line_end {
                let length = self.rest_of_line().len();
                self.go_to(at.saturating_add(length));
            } else if is_space(byte) {
                self.go_to(at.saturating_add(1));
            } else if self.versioned > 0 && self.starts_with_at(at, "*/") {
                self.versioned = self.versioned.saturating_sub(1);
                self.go_to(at.saturating_add(2));
            } else if !self.starts_with_at(at, "/*") {
                return true;
            } else if !self.skip_comment(at) {
                return false;
            }
        }
    }

    /// Passes over the comment that opens at `at`, or, in MySQL, over the marks of one that holds text of the script. False when it is never closed.
    fn skip_comment(&mut self, at: usize) -> bool {
        let mark = ["/*!", "/*M!"].into_iter().find(|mark| self.starts_with_at(at, mark));
        if let Some(mark) = mark.filter(|_| self.source.dialect == Dialect::MySql) {
            let digits = at.saturating_add(mark.len());
            let count = (0..6).take_while(|digit| self.byte(digits.saturating_add(*digit)).is_some_and(|byte| byte.is_ascii_digit())).count();
            if self.versioned == 0 {
                self.versioned_at =
                    Some(Token { kind: Kind::Unclosed(Quote::Comment), first: !self.begun, line: self.line, start: at, end: self.source.text.len() });
            }
            self.versioned = self.versioned.saturating_add(1);
            self.go_to(digits.saturating_add(count));
            return true;
        }
        self.passed_versioned |= mark.is_some();
        let Some(end) = self.comment_end(at) else { return false };
        self.go_to(end);
        true
    }

    /// Where the comment that opens at `at` ends. In two dialects one may stand in another.
    fn comment_end(&mut self, at: usize) -> Option<usize> {
        let nests = matches!(self.source.dialect, Dialect::PostgreSql | Dialect::SqlServer);
        let mut open = 1_usize;
        let mut place = at.saturating_add(2);
        while open > 0 && place < self.source.text.len() {
            let step = if self.starts_with_at(place, "*/") {
                open = open.saturating_sub(1);
                2
            } else if nests && self.starts_with_at(place, "/*") {
                open = open.saturating_add(1);
                2
            } else {
                1
            };
            place = place.saturating_add(step);
        }
        self.work = self.work.saturating_add(place.saturating_sub(at));
        (open == 0).then_some(place)
    }

    /// What starts at `at`, which is no white space, and where it ends.
    fn scan(&mut self, at: usize) -> (Kind, usize) {
        let Some(byte) = self.byte(at) else { return (Kind::End, at) };
        if let Some(delimiter) = self.delimiter.filter(|delimiter| self.starts_with_at(at, delimiter)) {
            return (Kind::Delimiter, at.saturating_add(delimiter.len()));
        }
        let mysql = self.source.dialect == Dialect::MySql;
        let mark = match byte {
            b'\'' => return self.string(at, mysql),
            b'"' => return self.quoted(at, Quote::Double, b'"', mysql),
            b'`' => return self.quoted(at, Quote::Back, b'`', false),
            b'[' if self.opens_a_name(at) => return self.quoted(at, Quote::Bracket, b']', false),
            b'$' if self.source.dialect == Dialect::PostgreSql => return self.dollar(at),
            b'$' => Kind::Mark,
            byte if self.is_in_word(byte) => return self.word(at),
            b';' if self.delimiter.is_none() => Kind::Delimiter,
            b'(' => Kind::Open,
            b')' => Kind::Close,
            b',' => Kind::Comma,
            b'.' => Kind::Period,
            b'=' => Kind::Equals,
            _ => Kind::Mark,
        };
        (mark, at.saturating_add(1))
    }

    /// Whether a word may hold `byte`.
    fn is_in_word(&self, byte: u8) -> bool {
        byte.is_ascii_alphanumeric() || byte >= 0x80 || matches!(byte, b'_' | b'$' | b'@') || (byte == b'#' && self.source.dialect != Dialect::MySql)
    }

    /// The word that starts at `at`, or the quoted text it is the prefix of.
    fn word(&mut self, at: usize) -> (Kind, usize) {
        let mut end = at;
        while self.byte(end).is_some_and(|byte| self.is_in_word(byte)) && !self.delimiter.is_some_and(|delimiter| self.starts_with_at(end, delimiter))
        {
            end = end.saturating_add(1);
        }
        self.work = self.work.saturating_add(end.saturating_sub(at));
        let word = self.source.text.get(at..end).unwrap_or_default();
        let is = |prefix: &str| word.eq_ignore_ascii_case(prefix);
        let mysql = self.source.dialect == Dialect::MySql;
        if self.byte(end) == Some(b'\'') {
            if self.source.dialect == Dialect::Oracle && (is("q") || is("nq")) {
                if let Some(quoted) = self.alternative(end) {
                    return quoted;
                }
            } else if is("n") || is("e") || is("b") || is("x") || word.starts_with('_') {
                return self.string(end, mysql || (self.source.dialect == Dialect::PostgreSql && is("e")));
            }
        } else if is("u") && self.starts_with_at(end, "&'") {
            return self.string(end.saturating_add(1), mysql);
        } else if is("u") && self.starts_with_at(end, "&\"") {
            return self.quoted(end.saturating_add(1), Quote::Double, b'"', mysql);
        }
        let kind = if word.bytes().all(|byte| byte.is_ascii_digit()) { Kind::Number } else { Kind::Word };
        (kind, end)
    }

    /// The string whose quote opens at `open`.
    fn string(&mut self, open: usize, escapes: bool) -> (Kind, usize) {
        let Some(mut end) = self.quote_end(open, b'\'', escapes) else { return (Kind::Unclosed(Quote::Single), self.source.text.len()) };
        while self.source.dialect == Dialect::PostgreSql {
            let Some(next) = self.goes_on_at(end) else { break };
            // One that is never closed is found again on its own.
            let Some(more) = self.quote_end(next, b'\'', escapes) else { break };
            end = more;
        }
        (Kind::String, end)
    }

    /// Where a string that closed before `end` goes on: at a quote with nothing before it but white space that holds a line end.
    fn goes_on_at(&mut self, end: usize) -> Option<usize> {
        let mut at = end;
        let mut line_ended = false;
        while self.byte(at).is_some_and(is_space) {
            line_ended |= self.ends_line(at);
            at = at.saturating_add(1);
        }
        self.work = self.work.saturating_add(at.saturating_sub(end));
        (line_ended && self.byte(at) == Some(b'\'')).then_some(at)
    }

    /// The name whose quote opens at `open`.
    fn quoted(&mut self, open: usize, quote: Quote, close: u8, escapes: bool) -> (Kind, usize) {
        match self.quote_end(open, close, escapes) {
            Some(end) => (Kind::Name(quote), end),
            None => (Kind::Unclosed(quote), self.source.text.len()),
        }
    }

    /// Where the text that opens at `open` ends: after a `close` that is not written twice, nor escaped.
    fn quote_end(&mut self, open: usize, close: u8, escapes: bool) -> Option<usize> {
        let mut at = open.saturating_add(1);
        let end = loop {
            match self.byte(at) {
                None => break None,
                Some(b'\\') if escapes => at = at.saturating_add(2),
                Some(byte) if byte != close => at = at.saturating_add(1),
                Some(_) if self.byte(at.saturating_add(1)) == Some(close) => at = at.saturating_add(2),
                Some(_) => break Some(at.saturating_add(1)),
            }
        };
        self.work = self.work.saturating_add(at.saturating_sub(open));
        end
    }

    /// Oracle's string with a mark of its own on both sides, whose quote opens at `open`. `None` when no mark follows it.
    fn alternative(&mut self, open: usize) -> Option<(Kind, usize)> {
        let from = open.saturating_add(1);
        let rest = self.source.text.get(from..)?;
        let mark = rest.chars().next().filter(|mark| !mark.is_whitespace())?;
        let close = match mark {
            '[' => ']',
            '{' => '}',
            '<' => '>',
            '(' => ')',
            other => other,
        };
        let inside = rest.get(mark.len_utf8()..)?;
        let end = inside.find(&*format!("{close}'"));
        self.work = self.work.saturating_add(end.unwrap_or(inside.len()));
        let whole = [from, mark.len_utf8(), close.len_utf8(), 1].into_iter().fold(0_usize, usize::saturating_add);
        Some(end.map_or((Kind::Unclosed(Quote::Single), self.source.text.len()), |end| (Kind::Verbatim, whole.saturating_add(end))))
    }

    /// PostgreSQL's string between two equal tags, or the mark that starts none.
    fn dollar(&mut self, at: usize) -> (Kind, usize) {
        let Some(inside) = self.tag_end(at) else { return (Kind::Mark, at.saturating_add(1)) };
        let tag = self.source.text.get(at..inside).unwrap_or_default();
        let rest = self.source.text.get(inside..).unwrap_or_default();
        let end = rest.find(tag);
        self.work = self.work.saturating_add(end.unwrap_or(rest.len()));
        end.map_or((Kind::Unclosed(Quote::Dollar), self.source.text.len()), |end| {
            (Kind::Verbatim, inside.saturating_add(end).saturating_add(tag.len()))
        })
    }

    /// Where the dollar tag that opens at `at` ends: `$$`, or a word with no `$` between two.
    pub(crate) fn tag_end(&mut self, at: usize) -> Option<usize> {
        let from = at.saturating_add(1);
        let mut end = from;
        while self.byte(end).is_some_and(|byte| byte != b'$' && self.is_in_word(byte)) {
            end = end.saturating_add(1);
        }
        self.work = self.work.saturating_add(end.saturating_sub(at));
        let closed = self.byte(end) == Some(b'$') && !self.byte(from).is_some_and(|byte| byte.is_ascii_digit());
        closed.then_some(end.saturating_add(1))
    }

    /// Whether the `[` at `at` opens a name: always in two dialects, and in `other` where a name may stand. `[]` never does.
    fn opens_a_name(&self, at: usize) -> bool {
        let inside = self.byte(at.saturating_add(1));
        match self.source.dialect {
            Dialect::SqlServer | Dialect::Sqlite => inside != Some(b']'),
            Dialect::Other => {
                let touched = self.previous.filter(|previous| previous.end == at);
                let after_a_value = touched.is_some_and(|before| match before.kind {
                    Kind::Word => !BEFORE_A_NAME.iter().any(|word| self.source.is(&before, word)),
                    Kind::Name(_) | Kind::Close => true,
                    Kind::Mark => self.source.raw(&before) == "]",
                    _ => false,
                });
                !after_a_value && inside.is_some_and(|byte| byte.is_ascii_alphabetic() || matches!(byte, b'_' | b'#' | b'@') || byte >= 0x80)
            }
            Dialect::PostgreSql | Dialect::MySql | Dialect::Oracle => false,
        }
    }
}

/// Whether `byte` is white space. Every control character is.
fn is_space(byte: u8) -> bool {
    byte <= b' '
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/sql/src/lex/tests.rs"]
mod tests;
