//! A page written out: its pieces laid out at their indents and columns, broken and painted as a [`Look`] says.

use unicode_width::UnicodeWidthStr;

use crate::join::paragraph;
use crate::spans::{Role, Spans, prose, usage_spans};
use crate::wrap::{as_written, wrapped};
use crate::{Entry, Lookup, Palette};

/// The columns a page in another language is broken at when it goes to no terminal.
pub const PIPED_WIDTH: usize = 100;

/// The narrowest and the widest a page is broken at, however narrow or wide the terminal.
const NARROWEST_AND_WIDEST: (usize, usize) = (40, 120);

/// The page as far as it is written, and how it is laid out, painted and worded.
struct Out {
    text: String,
    look: Look,
    lookup: Lookup,
}

/// How a page is laid out and painted.
#[derive(Clone, Copy, Debug, Default)]
pub struct Look {
    /// Wrap to this many columns; `None`: the page as it is written.
    pub width: Option<usize>,
    /// Paint headings, names and places to fill in.
    pub colour: bool,
}

impl Out {
    /// Writes the piece that begins `page`, with those a paragraph goes on into, and says how many pieces that was.
    fn pieces(&mut self, page: &[Entry]) -> usize {
        let Some(entry) = page.first() else { return 0 };
        match *entry {
            Entry::Blank => self.text.push('\n'),
            Entry::Heading { key, text } => {
                let words = (self.lookup)(key, text);
                self.line(0, &[(Role::Heading, words.as_ref())]);
            }
            Entry::Lead { key, label, text, usage } => self.lead(key, label, text, usage),
            Entry::Synopsis { text } => {
                let spans = usage_spans(text, 2);
                let lines = self.lines(&spans, 2, 6, true);
                self.block(2, 6, &lines);
            }
            Entry::Para { indent, .. } => {
                let (words, taken) = paragraph(page, self.lookup);
                self.para(usize::from(indent), &words);
                return taken;
            }
            Entry::Row { key, indent, label, col, text, names } => self.row(key, usize::from(indent), label, usize::from(col), text, names),
        }
        1
    }

    fn para(&mut self, indent: usize, words: &str) {
        let spans = prose(words);
        let lines = self.lines(&spans, indent, indent, false);
        self.block(indent, indent, &lines);
    }

    fn lead(&mut self, key: &'static str, label: &'static str, text: &'static str, usage: bool) {
        let heading = (self.lookup)(key, label);
        let words = if usage { text.into() } else { (self.lookup)(key, text) };
        let spans = if usage { usage_spans(&words, 1) } else { prose(&words) };
        let used = heading.width() + 1;
        let lines = self.lines(&spans, used, 0, false);
        for (n, line) in lines.iter().enumerate() {
            if n == 0 {
                self.span(Role::Heading, &heading);
                self.text.push(' ');
            }
            self.spans(line);
            self.text.push('\n');
        }
    }

    fn row(&mut self, key: &'static str, indent: usize, label: &str, col: usize, text: &'static str, names: bool) {
        let label_spans = usage_spans(label, if names { usize::MAX } else { 0 });
        let label_width = label.width();
        let words = (self.lookup)(key, text);
        let spans = prose(&words);
        let lines = self.lines(&spans, col, col, false);
        let beside = indent + label_width < col;
        self.pad(indent);
        self.spans(&label_spans);
        for (n, line) in lines.iter().enumerate() {
            if n == 0 && beside {
                self.pad(col - indent - label_width);
            } else {
                // The label is too long to leave room for the words beside it: they begin on the next line, at the column.
                if n == 0 {
                    self.text.push('\n');
                }
                self.pad(col);
            }
            self.spans(line);
            self.text.push('\n');
        }
    }

    /// `lines` after `first` spaces and then `rest` spaces each.
    fn block(&mut self, first: usize, rest: usize, lines: &[Spans<'_>]) {
        for (n, line) in lines.iter().enumerate() {
            self.pad(if n == 0 { first } else { rest });
            self.spans(line);
            self.text.push('\n');
        }
    }

    /// One line at `indent`.
    fn line(&mut self, indent: usize, spans: &[(Role, &str)]) {
        self.pad(indent);
        self.spans(spans);
        self.text.push('\n');
    }

    /// `spans` as lines: those of the text as it is written, or wrapped to the width the look has.
    fn lines<'a>(&self, spans: &[(Role, &'a str)], first_used: usize, rest_start: usize, keep_groups: bool) -> Vec<Spans<'a>> {
        match self.look.width {
            None => as_written(spans),
            Some(width) => wrapped(spans, first_used, rest_start, width, keep_groups),
        }
    }

    fn pad(&mut self, columns: usize) {
        self.text.extend(std::iter::repeat_n(' ', columns));
    }

    fn spans(&mut self, spans: &[(Role, &str)]) {
        for &(role, text) in spans {
            self.span(role, text);
        }
    }

    fn span(&mut self, role: Role, text: &str) {
        let style = match role {
            Role::Plain => None,
            Role::Heading => Some(Palette::HEADING),
            Role::Literal => Some(Palette::LITERAL),
            Role::Placeholder => Some(Palette::PLACEHOLDER),
        };
        match style {
            Some(style) if self.look.colour => self.text.push_str(&format!("{style}{text}{style:#}")),
            _ => self.text.push_str(text),
        }
    }
}

/// The columns a page in another language is broken at for a terminal of `terminal` columns (`None`: not a terminal).
pub fn width_for(terminal: Option<usize>) -> usize {
    let (narrowest, widest) = NARROWEST_AND_WIDEST;
    terminal.map_or(PIPED_WIDTH, |columns| columns.clamp(narrowest, widest))
}

/// The page, laid out and painted as `look` says, its pieces worded by `lookup`.
pub fn render(page: &[Entry], look: Look, lookup: Lookup) -> String {
    let mut out = Out { text: String::new(), look, lookup };
    let mut rest = page;
    while !rest.is_empty() {
        let taken = out.pieces(rest).max(1);
        rest = rest.get(taken..).unwrap_or_default();
    }
    out.text
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/usage/src/writer/tests.rs"]
mod tests;
