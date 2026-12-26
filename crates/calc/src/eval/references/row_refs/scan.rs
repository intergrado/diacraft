//! The one pass over a text.

use diacraft_doc::MAX_NAME_BYTES;
use diacraft_formula::{digits_value, ends_degrees_literal, follows_underscored_operator, starts_name};

use super::{Form, Found, RowName, RowRef, RowRefError, spend};

/// The cells a row of the `Connections` section holds, which a reference names exactly. A name that is none of these is no reference to a row
/// (`Connections.Row_3` with no cell is not one: the name has a digit at its end and no cell is called `Row_`).
const CONNECTION_CELLS: [&str; 11] = ["X", "Y", "DirX", "DirY", "Type", "A", "B", "C", "D", "AutoGen", "Prompt"];

/// The segments of one path that are kept. A target is ours with two or three (`Connections.X1`, `Connections.Row_3.X`) and a qualifier with two (`Sheet.5`):
/// a path with more is none of them, and only its count is kept.
const MAX_KEPT_SEGMENTS: usize = 4;

/// The comparisons written as words, in any case.
const WORD_OPERATORS: [&[u8]; 12] = [b"LT", b"LE", b"GT", b"GE", b"EQ", b"NE", b"_LT_", b"_LE_", b"_GT_", b"_GE_", b"_EQ_", b"_NE_"];

/// How long an operator in underscores is, the longest of [`WORD_OPERATORS`].
const OPERATOR_BYTES: usize = 4;

/// The one pass over a text.
pub(super) struct Scan<'a> {
    pub(super) text: &'a str,
    pub(super) bytes: &'a [u8],
    pub(super) section: &'a str,
    pub(super) at: usize,
    /// The last byte passed over that is not white space: 0 at the start. A name right after a `!` is qualified by what came before it.
    pub(super) last: u8,
    pub(super) budget: &'a mut usize,
    pub(super) found: Vec<Found>,
}

/// What the qualifiers before a target say about its sheet.
#[derive(Clone, Copy)]
enum Quals {
    /// None: the sheet the formula is on.
    None,
    /// Just `Sheet.<id>`.
    Sheet(u32),
    /// Anything else: another qualifier, a second one, a name, a call.
    Other,
}

/// One segment of a path: a name or a quoted name, and the row number in brackets after it if there is one.
struct Seg {
    start: usize,
    end: usize,
    quoted: bool,
    index: Option<Index>,
}

/// `[7]`: where the digits are, and the byte after the closing bracket.
struct Index {
    digits: (usize, usize),
    end: usize,
}

/// A path: its first segments, and how many it had.
struct Part {
    segs: Vec<Seg>,
    count: usize,
}

impl Scan<'_> {
    /// The text that is not read yet.
    fn rest(&self) -> &str {
        self.text.get(self.at..).unwrap_or_default()
    }

    fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    /// How many bytes the characters from here on that satisfy `keep` take: a look, which the caller takes at once.
    fn run_of(&self, keep: impl Fn(char) -> bool) -> usize {
        let rest = self.rest();
        rest.find(|c| !keep(c)).unwrap_or(rest.len())
    }

    /// Passes over `n` bytes, which end between two characters, charging one step each.
    fn take(&mut self, n: usize) -> Result<(), RowRefError> {
        spend(self.budget, n)?;
        let end = self.at.saturating_add(n).min(self.bytes.len());
        if let Some(b) = self.text.get(self.at..end).and_then(|taken| taken.trim_end().bytes().next_back()) {
            self.last = b;
        }
        self.at = end;
        Ok(())
    }

    /// Passes over white space of any script, as the parser does.
    fn skip_white(&mut self) -> Result<(), RowRefError> {
        let n = self.run_of(char::is_whitespace);
        self.take(n)
    }

    /// The whole text, one character at a time outside a string or a quoted name, a path at a time where one starts.
    pub(super) fn run(&mut self) -> Result<(), RowRefError> {
        let (mut in_text, mut in_name) = (false, false);
        while let Some(c) = self.peek() {
            match c {
                '"' if !in_name => {
                    if in_text || !ends_degrees_literal(self.bytes, self.at) {
                        in_text = !in_text;
                    }
                    self.take(1)?;
                }
                '\'' if !in_text => {
                    if in_name || !ends_degrees_literal(self.bytes, self.at) {
                        in_name = !in_name;
                    }
                    self.take(1)?;
                }
                _ if in_text || in_name => self.take(c.len_utf8())?,
                '[' => {
                    self.index()?;
                }
                '_' if follows_underscored_operator(self.text, self.at.saturating_add(OPERATOR_BYTES)) => self.take(OPERATOR_BYTES)?,
                _ if is_ident_start(c) && starts_name(self.text, self.at) => match self.unit_before_operator() {
                    Some(unit) => self.take(unit)?,
                    None => self.chain()?,
                },
                _ => self.take(c.len_utf8())?,
            }
        }
        Ok(())
    }

    /// How many bytes the unit of a number takes that starts here and that an operator in underscores follows with no blank (`5 IN_GT_X`, `5 HA._GT_X`): a name would run on through
    /// the operator.
    fn unit_before_operator(&self) -> Option<usize> {
        let letters = self.run_of(|c| c.is_ascii_alphabetic());
        let unit = letters.saturating_add(usize::from(self.rest().as_bytes().get(letters) == Some(&b'.')));
        let after = self.at.saturating_add(unit).saturating_add(OPERATOR_BYTES);
        (letters > 0 && follows_underscored_operator(self.text, after)).then_some(unit)
    }

    /// Whether the path that starts here is the rest of a name written bare: a character of a name that may hold blanks stands before it, or before the
    /// blanks before it, and no operator written as a word ends there.
    fn follows_a_name(&self) -> bool {
        let before = self.text.get(..self.at).unwrap_or_default();
        let head = before.trim_end_matches(' ');
        if !head.ends_with(|c: char| is_ident(c) || matches!(c, '.' | '?' | '~' | '@' | '#' | '$'))
            || follows_underscored_operator(self.text, head.len())
        {
            return false;
        }
        // One character more than the longest operator is enough to tell a longer word from it.
        let word: usize = head.chars().rev().take(OPERATOR_BYTES + 1).take_while(|c| is_ident(*c)).map(char::len_utf8).sum();
        head.len() == before.len() || !head.as_bytes().get(head.len().saturating_sub(word)..).is_some_and(is_word_operator)
    }

    /// A chain of paths joined by `!`, from a name: the last is the target, the others qualify it. A call, a path that is no path or a name that is not followed by
    /// what a name is stops the chain; the bytes it passed over are never read again.
    fn chain(&mut self) -> Result<(), RowRefError> {
        // A name right after a `!` that this chain did not read (the arguments of a call, a bracket, a quoted name came between) has a qualifier we know nothing of. One
        // that a name runs on into (`Data Sheet.2!`) is the rest of that name, which says nothing of which sheet it is.
        let mut quals = if self.last == b'!' || self.follows_a_name() { Quals::Other } else { Quals::None };
        loop {
            let Some(part) = self.part()? else { return Ok(()) };
            self.skip_white()?;
            match self.peek() {
                // A call: its arguments are scanned on their own, and a path after its `!` is read as qualified by a call.
                Some('(') => return Ok(()),
                Some('!') => {
                    self.take(1)?;
                    quals = match (quals, self.sheet_id(&part)) {
                        (Quals::None, Some(id)) => Quals::Sheet(id),
                        _ => Quals::Other,
                    };
                    self.skip_white()?;
                    if !matches!(self.peek(), Some(c) if is_ident_start(c) || c == '\'') {
                        return Ok(());
                    }
                }
                _ => {
                    self.record(quals, &part);
                    return Ok(());
                }
            }
        }
    }

    /// A path: segments joined by dots, each a name or a quoted name with a row number in brackets after it if it has one. `None` where the text stops being
    /// one (a dot with no name after it, brackets that hold more than a number).
    fn part(&mut self) -> Result<Option<Part>, RowRefError> {
        let mut part = Part { segs: Vec::new(), count: 0 };
        loop {
            let Some(seg) = self.seg(part.count == 0)? else { return Ok(None) };
            part.count = part.count.saturating_add(1);
            if part.segs.len() < MAX_KEPT_SEGMENTS {
                part.segs.push(seg);
            }
            if self.peek() != Some('.') {
                return Ok(Some(part));
            }
            self.take(1)?;
            if !matches!(self.peek(), Some(c) if is_ident(c) || c == '\'') {
                return Ok(None);
            }
        }
    }

    fn seg(&mut self, first: bool) -> Result<Option<Seg>, RowRefError> {
        let start = self.at;
        let quoted = self.peek() == Some('\'');
        if quoted {
            if !self.quoted_name()? {
                return Ok(None);
            }
        } else {
            let n = self.run_of(is_ident);
            if n == 0 || (first && self.peek().is_some_and(|c| !is_ident_start(c))) {
                return Ok(None);
            }
            self.take(n)?;
        }
        let end = self.at;
        let index = if self.peek() == Some('[') {
            match self.index()? {
                Some(index) => Some(index),
                None => return Ok(None),
            }
        } else {
            None
        };
        Ok(Some(Seg { start, end, quoted, index }))
    }

    /// A quoted name, from its opening quote: a doubled quote in it is one. `false` when it never closes (the rest of the text is passed over).
    fn quoted_name(&mut self) -> Result<bool, RowRefError> {
        self.take(1)?;
        loop {
            let to_quote = self.bytes.get(self.at..).and_then(|rest| rest.iter().position(|b| *b == b'\''));
            let Some(n) = to_quote else {
                let rest = self.bytes.len().saturating_sub(self.at);
                self.take(rest)?;
                return Ok(false);
            };
            self.take(n.saturating_add(1))?;
            if self.peek() == Some('\'') {
                self.take(1)?;
            } else {
                return Ok(true);
            }
        }
    }

    /// `[`, white space, digits, white space, `]`: the row number of a cell written as `DirX[7]`. `None` for anything else. An index by a name written bare is passed over whole, as a
    /// quote in it opens nothing (`Pages[Bob's]`); one by a name in quotes up to its quote, which the pass reads as it reads any quoted name.
    fn index(&mut self) -> Result<Option<Index>, RowRefError> {
        self.take(1)?;
        self.skip_white()?;
        if self.peek() == Some('\'') {
            return Ok(None);
        }
        let first = self.at;
        let n = self.run_of(|c| c != ']');
        let digits = self.text.get(first..first.saturating_add(n)).unwrap_or_default().trim_end().len();
        self.take(n)?;
        if self.peek().is_none() {
            return Ok(None);
        }
        self.take(1)?;
        let digits = (first, first.saturating_add(digits));
        let is_number = self.bytes.get(digits.0..digits.1).is_some_and(|text| !text.is_empty() && text.iter().all(u8::is_ascii_digit));
        Ok(is_number.then_some(Index { digits, end: self.at }))
    }

    /// The `ID` that a path `Sheet.<id>` names: the word `Sheet` in any case, one name of digits that fit an `ID`, and nothing else.
    fn sheet_id(&self, part: &Part) -> Option<u32> {
        let [word, id] = part.segs.as_slice() else { return None };
        if part.count != 2 || word.quoted || id.quoted || word.index.is_some() || id.index.is_some() {
            return None;
        }
        if !self.text.get(word.start..word.end)?.eq_ignore_ascii_case("sheet") {
            return None;
        }
        digits_value(self.bytes.get(id.start..id.end)?)
    }

    /// Keeps the target if it is a reference to a row of the section on the sheet the qualifiers name.
    fn record(&mut self, quals: Quals, part: &Part) {
        let sheet = match quals {
            Quals::None => None,
            Quals::Sheet(id) => Some(id),
            Quals::Other => return,
        };
        if let Some(found) = self.reference(sheet, part) {
            self.found.push(found);
        }
    }

    fn reference(&self, sheet: Option<u32>, part: &Part) -> Option<Found> {
        let first = part.segs.first()?;
        if first.quoted || first.index.is_some() || !self.text.get(first.start..first.end)?.eq_ignore_ascii_case(self.section) {
            return None;
        }
        match (part.count, part.segs.as_slice()) {
            (2, [_, one]) => self.numbered(sheet, one),
            (3, [_, row, cell]) => self.named(sheet, row, cell),
            _ => None,
        }
    }

    /// `X12`, `X` and `DirX[7]`: a cell and the row's number, a missing number being row 1.
    fn numbered(&self, sheet: Option<u32>, seg: &Seg) -> Option<Found> {
        if seg.quoted {
            return None;
        }
        let name = self.text.get(seg.start..seg.end)?;
        let (cell, digits, form, end) = match &seg.index {
            Some(index) => (name, self.text.get(index.digits.0..index.digits.1)?, Form::Bracket, index.end),
            None => {
                let cut = name.trim_end_matches(|c: char| c.is_ascii_digit()).len();
                let (cell, digits) = (name.get(..cut)?, name.get(cut..)?);
                (cell, digits, if digits.is_empty() { Form::Bare } else { Form::Attached }, seg.end)
            }
        };
        if !CONNECTION_CELLS.contains(&cell) {
            return None;
        }
        let (row, overflow) = if form == Form::Bare {
            (RowName::Default, None)
        } else {
            match digits_value(digits.as_bytes()) {
                Some(n) => (RowName::Number(n), None),
                None => (RowName::Number(0), Some(self.digits_at(seg, digits.len()))),
            }
        };
        Some(Found { reference: RowRef { start: seg.start, end, sheet, row, cell: cell.to_owned() }, form, overflow })
    }

    /// Where the digits of a row number start: in the brackets, or at the end of the name that has them last.
    fn digits_at(&self, seg: &Seg, digits: usize) -> usize {
        match &seg.index {
            Some(index) => index.digits.0,
            None => seg.end.saturating_sub(digits),
        }
    }

    /// `Row_3.X` and `'Row 3'.X`: a row by name and a cell.
    fn named(&self, sheet: Option<u32>, row: &Seg, cell: &Seg) -> Option<Found> {
        if row.index.is_some() || cell.index.is_some() || cell.quoted {
            return None;
        }
        let cell_name = self.text.get(cell.start..cell.end)?;
        if !CONNECTION_CELLS.contains(&cell_name) {
            return None;
        }
        let name = if row.quoted {
            self.text.get(row.start.checked_add(1)?..row.end.checked_sub(1)?)?.replace("''", "'")
        } else {
            self.text.get(row.start..row.end)?.to_owned()
        };
        if name.is_empty() || name.len() > MAX_NAME_BYTES {
            return None;
        }
        let reference = RowRef { start: row.start, end: cell.end, sheet, row: RowName::Name(name), cell: cell_name.to_owned() };
        Some(Found { reference, form: Form::Named, overflow: None })
    }
}

/// Whether a word is a comparison written as a word (`GT`, `_GE_`), which ends an operand and is no part of a name.
fn is_word_operator(word: &[u8]) -> bool {
    WORD_OPERATORS.iter().any(|op| op.eq_ignore_ascii_case(word))
}

/// A character of a name: a letter, a digit, `_` or one that is not ASCII and no white space (a name may hold any letter).
fn is_ident(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || (!c.is_ascii() && !c.is_whitespace())
}

/// A character a name may start with, in the first part of a path.
fn is_ident_start(c: char) -> bool {
    is_ident(c) && !c.is_ascii_digit()
}
