//! The words of rich text or HTML as a reader gives them one character at a time, and the stretches their formats make.

use super::super::text::too_long;
use super::{MAX_SPANS, Span};
use crate::draw::MAX_TEXT_CHARS;
use crate::formatting::{MAX_TAB_STOPS, MAX_TEXT_INCHES, TabAlign, TabStop, TextFormat, same_place};
use diacraft_sort::SharedSort as _;

/// The words a reader gave: their text and the stretches of it that have a format.
pub(in crate::io::external) struct Made {
    pub(in crate::io::external) text: String,
    pub(in crate::io::external) spans: Vec<Span>,
    /// Whether the formats were left out for being more than [`MAX_SPANS`].
    pub(in crate::io::external) cut: bool,
    /// Whether a picture or an address among the words was left out.
    pub(in crate::io::external) left_out: bool,
}

/// The characters read so far, the format each run of them began with and the format each paragraph ended with.
#[derive(Default)]
pub(in crate::io::external) struct Builder {
    text: String,
    count: usize,
    /// The last character was a CR, whose LF is no second line end.
    cr: bool,
    /// The format of each run, from the place it begins.
    runs: Vec<(usize, TextFormat)>,
    /// The format of the run being read, and whether the next character begins a run of it.
    run: TextFormat,
    changed: bool,
    /// The start and end of each paragraph, its line end with it, and its format.
    paragraphs: Vec<(usize, usize, TextFormat)>,
    paragraph: TextFormat,
    line_start: usize,
    /// The tab stops that the paragraphs name, one list for the whole text.
    tabs: Vec<TabStop>,
    left_out: bool,
    /// A picture was left out after the last character: a blank stands there, should a word follow a word.
    gap: bool,
}

impl Builder {
    /// The characters from here on have the character format `format`.
    pub(in crate::io::external) fn run(&mut self, format: TextFormat) {
        if format != self.run {
            self.run = format;
            self.changed = true;
        }
    }

    /// The paragraph being read has the paragraph format `format`: the one in force at its end is its own.
    pub(in crate::io::external) fn paragraph(&mut self, format: TextFormat) {
        self.paragraph = format;
    }

    /// A tab stop of a paragraph: a place from the edge of the text area in inches and how text sits on it. A place past 100 inches, one the list holds
    /// already, and a stop past the most a row holds are left out.
    pub(in crate::io::external) fn tab_stop(&mut self, position: f64, align: TabAlign) {
        if position.is_finite()
            && (0.0..=MAX_TEXT_INCHES).contains(&position)
            && self.tabs.len() < MAX_TAB_STOPS
            && !self.tabs.iter().any(|stop| same_place(stop.position, position))
        {
            self.tabs.push(TabStop { position, align });
        }
    }

    /// A picture or an address among the words was left out.
    pub(in crate::io::external) fn leave_out(&mut self) {
        self.left_out = true;
    }

    /// A picture among the words was left out. One blank stands where it was, so that the words beside it do not run together, unless a blank or a line end
    /// is there already, and never at the start or the end of the text.
    pub(in crate::io::external) fn leave_out_picture(&mut self) {
        self.leave_out();
        self.gap = true;
    }

    /// Adds a character of the words. A CR and LF are one line end, and what a label cannot hold is left out.
    pub(in crate::io::external) fn push(&mut self, c: char) -> Result<(), String> {
        let after_cr = std::mem::replace(&mut self.cr, c == '\r');
        let c = match c {
            '\r' => '\n',
            '\n' if after_cr => return Ok(()),
            '\n' | '\t' => c,
            c if c.is_control() || matches!(c, '\u{FFFE}' | '\u{FFFF}' | '\u{FEFF}') => return Ok(()),
            c => c,
        };
        if std::mem::take(&mut self.gap) && !c.is_whitespace() && self.text.chars().next_back().is_some_and(|last| !last.is_whitespace()) {
            // Before the new run begins: the blank has the format of the words before the picture.
            self.keep(' ')?;
        }
        if self.changed || self.runs.is_empty() {
            self.changed = false;
            self.runs.push((self.count, self.run.clone()));
        }
        self.keep(c)
    }

    /// Keeps `c` as the next character of the text.
    fn keep(&mut self, c: char) -> Result<(), String> {
        if self.count >= MAX_TEXT_CHARS {
            return Err(too_long());
        }
        self.text.push(c);
        self.count = self.count.saturating_add(1);
        if c == '\n' {
            self.paragraphs.push((self.line_start, self.count, self.paragraph.clone()));
            self.line_start = self.count;
        }
        Ok(())
    }

    /// The words read, with the white space at both ends taken off where `trim`; `None` when there are only white space characters.
    pub(in crate::io::external) fn finish(mut self, trim: bool) -> Option<Made> {
        if self.text.trim().is_empty() {
            return None;
        }
        if self.line_start < self.count {
            self.paragraphs.push((self.line_start, self.count, self.paragraph.clone()));
        }
        let (from, to) = if trim {
            let from = self.text.chars().take_while(|c| c.is_whitespace()).count();
            let after = self.text.chars().rev().take_while(|c| c.is_whitespace()).count();
            (from, self.count.saturating_sub(after))
        } else {
            (0, self.count)
        };
        let text = self.text.chars().skip(from).take(to.saturating_sub(from)).collect();
        let clip = |start: usize, end: usize| {
            let (start, end) = (start.max(from), end.min(to));
            (start < end).then(|| (start.saturating_sub(from), end.saturating_sub(from)))
        };
        let characters = character_spans(&self.runs, self.count, clip);
        let paragraphs = paragraph_spans(&self.paragraphs, clip);
        let cut = characters.len().saturating_add(paragraphs.len()) > MAX_SPANS;
        let mut spans: Vec<Span> = if cut { Vec::new() } else { characters.into_iter().chain(paragraphs).collect() };
        let length = to.saturating_sub(from);
        if !cut && !self.tabs.is_empty() && length > 0 {
            self.tabs.shared_sort_by(|a, b| a.position.total_cmp(&b.position));
            spans.push(Span::new(0, length, TextFormat { tabs: Some(self.tabs), ..TextFormat::default() }));
        }
        Some(Made { text, spans, cut, left_out: self.left_out })
    }
}

/// The span of `format` over what `clip` keeps of `start..end`, none where the format sets nothing.
fn span_of(start: usize, end: usize, format: &TextFormat, clip: &impl Fn(usize, usize) -> Option<(usize, usize)>) -> Option<Span> {
    if format.is_empty() {
        return None;
    }
    clip(start, end).map(|(start, end)| Span::new(start, end, format.clone()))
}

/// The spans of the runs, each from the place it begins to the next. At most one more than [`MAX_SPANS`] is made.
fn character_spans(runs: &[(usize, TextFormat)], count: usize, clip: impl Fn(usize, usize) -> Option<(usize, usize)>) -> Vec<Span> {
    let ends = runs.iter().skip(1).map(|run| run.0).chain(std::iter::once(count));
    let spans = runs.iter().zip(ends).filter_map(|((start, format), end)| span_of(*start, end, format, &clip));
    spans.take(MAX_SPANS.saturating_add(1)).collect()
}

/// The spans of the paragraphs, adjacent ones with one format as one. At most one more than [`MAX_SPANS`] is made.
fn paragraph_spans(paragraphs: &[(usize, usize, TextFormat)], clip: impl Fn(usize, usize) -> Option<(usize, usize)>) -> Vec<Span> {
    let mut joined: Vec<(usize, usize, &TextFormat)> = Vec::new();
    for (start, end, format) in paragraphs {
        match joined.last_mut() {
            Some(last) if last.1 == *start && last.2 == format => last.1 = *end,
            _ => joined.push((*start, *end, format)),
        }
    }
    let spans = joined.into_iter().filter_map(|(start, end, format)| span_of(start, end, format, &clip));
    spans.take(MAX_SPANS.saturating_add(1)).collect()
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/external/words/builder/tests.rs"]
mod tests;
