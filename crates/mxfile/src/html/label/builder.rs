//! The label being built.

use std::borrow::Cow;

use diacraft_container::entity;
use diacraft_container::text::turns_text_round;

use super::classify::{Class, Dropping, Mode, classify};
use super::el::{EL_COUNT, El};
use super::gap::Gap;
use super::ground::Ground;
use super::list_look::ListLook;
use super::paragraph::Measure;
use super::pasting::Pasting;
use super::room::{Room, Space};
use crate::error::DrawioError;
use crate::html::lexer::{Lexer, Tag, Tok};
use crate::html::{
    Align, LINE_BREAK, Label, Link, Options, PARA_STEPS, Para, PastedLabel, RUN_STEPS, Rgb, Run, RunExtra, RunFmt, draws_nothing, warn,
};
use crate::read::decode::keep_char;
use crate::report::{Reading, Unit};

/// An element that is open: its kind, the format and alignment it gives what is inside it, whether white space is kept there, the room its paragraphs have, the space it takes
/// above and below them, and the ground of its words.
pub(super) struct Frame {
    pub(super) el: El,
    pub(super) fmt: RunFmt,
    pub(super) align: Option<Align>,
    pub(super) pre: bool,
    pub(super) room: Room,
    pub(super) space: Space,
    /// The background color behind its words: its own, or the one of the element round it.
    pub(super) ground: Option<Rgb>,
    /// For a paste: the format of its runs that a label has no place for, and whether it reads right to left.
    pub(super) extra: RunExtra,
    pub(super) rtl: bool,
}

/// A list that is open: whether it counts its items, and the number the next one gets.
pub(super) struct ListState {
    pub(super) ordered: bool,
    pub(super) next: u32,
    /// For a paste: the list's sign and DiaCraft's own mark.
    pub(super) look: ListLook,
}

/// The label being built.
pub(super) struct Builder<'r, 'l, 'o> {
    reading: &'r mut Reading<'l>,
    pub(super) opts: &'o Options<'o>,
    /// The cell's font size, which the sizes in the label count from.
    pub(super) base_px: f64,
    /// The largest size a run is given.
    pub(super) max_px: f64,
    /// The most elements kept open.
    pub(super) depth_cap: usize,
    pub(super) paras: Vec<Para>,
    /// The paragraph being built.
    pub(super) cur: Para,
    /// Whether it holds anything yet (a paragraph with only a line break is an empty line, and is one).
    pub(super) started: bool,
    /// What it is measured by.
    pub(super) measure: Measure,
    /// The space since the last words.
    pub(super) gap: Gap,
    /// What the characters that show stand on.
    ground: Ground,
    /// White space is not kept here: at the start of a paragraph or a line or a cell.
    pub(super) at_start: bool,
    /// The last character of the paragraph is a space that collapsing made, which an end of a line takes back.
    pub(super) trailing_space: bool,
    /// The last run of the paragraph is the one the open elements' format writes into.
    pub(super) run_ready: bool,
    pub(super) stack: Vec<Frame>,
    /// How many elements of each kind are open, so that an end tag for one that is not is no walk of the stack.
    pub(super) open: [u32; EL_COUNT],
    pub(super) lists: Vec<ListState>,
    pub(super) cells_in_row: bool,
    /// The next character is the first of a `pre`, whose line feed is not text.
    pub(super) skip_lf: bool,
    /// The last character in a `pre` was a carriage return, so that a line feed after it is the same break.
    pub(super) last_cr: bool,
    /// A break at the very end is a line: a plain label's line feeds are all breaks (S-R26), where an HTML block's last `br` makes no line.
    pub(super) keeps_end_break: bool,
    /// The format of text with no element open.
    pub(super) root: RunFmt,
    /// The room of text with no element open.
    pub(super) root_room: Room,
    pub(super) link: Option<Link>,
    pub(super) link_seen: bool,
    /// The steps owed for the paragraphs and runs built since the last token: charged when the token is done ([`Builder::flush`]).
    pub(super) owed: u64,
    /// What is gathered for a paste, `None` for the label of a drawing.
    pub(super) pasting: Option<Pasting>,
}

impl<'r, 'l, 'o> Builder<'r, 'l, 'o> {
    pub(super) fn new(reading: &'r mut Reading<'l>, opts: &'o Options<'o>) -> Builder<'r, 'l, 'o> {
        let sane = |v: f64, fallback: f64| if v.is_finite() && v > 0.0 { v } else { fallback };
        let base_px = sane(opts.font_px, 12.0);
        Builder {
            base_px,
            max_px: sane(reading.limits.max_coord_px, 10_000_000.0),
            depth_cap: reading.limits.max_label_depth,
            reading,
            opts,
            paras: Vec::new(),
            cur: Para::default(),
            started: false,
            measure: Measure { room: Room::root(base_px), before: 0.0, mark: None, largest: 0.0, tallest: 0.0, factor: 0.0 },
            gap: Gap::default(),
            ground: Ground::default(),
            at_start: true,
            trailing_space: false,
            run_ready: false,
            stack: Vec::new(),
            open: [0; EL_COUNT],
            lists: Vec::new(),
            cells_in_row: false,
            skip_lf: false,
            last_cr: false,
            keeps_end_break: false,
            root: RunFmt::default(),
            root_room: Room::root(base_px),
            link: None,
            link_seen: false,
            owed: 0,
            pasting: None,
        }
    }

    /// Charges the steps owed for what the last token built: a paragraph and a run each cost more than a byte of text (an allocation, a format to compare), so that the work counted
    /// is the work done, and a label of a million paragraphs is not as cheap as a million bytes.
    pub(super) fn flush(&mut self) -> Result<(), DrawioError> {
        let owed = std::mem::take(&mut self.owed);
        if owed == 0 { Ok(()) } else { self.reading.charge(Unit::LabelSteps, owed) }
    }

    pub(super) fn charge(&mut self, steps: usize) -> Result<(), DrawioError> {
        self.reading.charge(Unit::LabelSteps, u64::try_from(steps).unwrap_or(u64::MAX))
    }

    pub(super) fn into_label(self) -> Label {
        Label { paras: self.paras, link: self.link, ground: self.ground.color() }
    }

    /// The label with what was gathered for its paste.
    pub(super) fn into_pasted(mut self) -> PastedLabel {
        let pasting = self.pasting.take().unwrap_or_default();
        let (runs, paras, tabs, dropped) = (pasting.runs, pasting.paras, pasting.tabs, pasting.dropped);
        PastedLabel { label: self.into_label(), runs, paras, tabs, dropped }
    }

    // ---------------------------------------------------------------------------------------------------------------------------------------- the walk

    /// Walks the tokens of `text`.
    pub(super) fn run(&mut self, text: &str) -> Result<(), DrawioError> {
        let mut lexer = Lexer::new(text);
        while let Some(tok) = lexer.next() {
            self.charge(1)?;
            match tok {
                Tok::Text(raw) => self.token_text(raw)?,
                Tok::Start => self.start(&mut lexer)?,
                Tok::End(name) => self.end(name),
                Tok::Skip => {}
            }
            self.flush()?;
        }
        Ok(())
    }

    /// A piece of text: its references decoded, then each character as the paragraph takes it.
    pub(super) fn text(&mut self, raw: &str) -> Result<(), DrawioError> {
        self.reading.charge(Unit::LabelSteps, entity::cost(raw))?;
        for c in entity::unescape_html(raw).chars() {
            self.html_char(c);
        }
        Ok(())
    }

    /// The value of the attribute `name` of `tag`, its references decoded, its steps charged.
    pub(super) fn attribute<'t>(&mut self, tag: &Tag<'t>, name: &str) -> Result<Option<Cow<'t, str>>, DrawioError> {
        let Some(raw) = tag.attr(name) else { return Ok(None) };
        self.reading.charge(Unit::LabelSteps, entity::cost(raw))?;
        Ok(Some(entity::unescape_html(raw)))
    }

    /// A start tag, which the lexer holds.
    fn start(&mut self, lexer: &mut Lexer<'_>) -> Result<(), DrawioError> {
        match classify(lexer.tag().name) {
            Class::Kept(el) => {
                if self.push_frame(el, lexer.tag())? && lexer.tag().self_close {
                    self.close(el);
                }
            }
            Class::Br => self.line_break(),
            Class::Hr => self.rule(lexer.tag())?,
            Class::Drop(dropping) => self.drop_element(dropping, lexer)?,
            Class::Other if self.pasting.is_some() && lexer.tag().name.eq_ignore_ascii_case("body") => {
                if self.push_frame(El::Block, lexer.tag())? && lexer.tag().self_close {
                    self.close(El::Block);
                }
            }
            Class::Other => {}
        }
        Ok(())
    }

    /// An end tag: it closes the element of its kind that is open nearest the top, and what is open above it; one for a kind that is not open is nothing.
    fn end(&mut self, name: &str) {
        if let Class::Kept(el) = classify(name) {
            self.close(el);
        }
    }

    /// Notes an element that is dropped, and skips what it holds.
    fn drop_element(&mut self, dropping: Dropping, lexer: &mut Lexer<'_>) -> Result<(), DrawioError> {
        if dropping.counted {
            if let Some(pasting) = self.pasting.as_mut() {
                pasting.dropped = true;
                if dropping.is_picture() {
                    // The next character begins a run, which says that the picture stood before it.
                    pasting.picture = true;
                    self.run_ready = false;
                }
            }
            let case = self.case(&format!("<{}>", dropping.name));
            self.reading.note(warn::LABEL_CONTENT_DROPPED, &case);
        }
        match dropping.mode {
            Mode::Void => {}
            Mode::Raw => lexer.skip_raw_text(dropping.name),
            Mode::Nested if lexer.tag().self_close => {}
            Mode::Nested => self.skip_nested(lexer, dropping.name)?,
        }
        Ok(())
    }

    /// Skips the content of an element of markup: to the end tag that closes it, one for each token on the way.
    fn skip_nested(&mut self, lexer: &mut Lexer<'_>, name: &str) -> Result<(), DrawioError> {
        let mut depth = 1usize;
        while depth > 0 {
            let Some(tok) = lexer.next() else { break };
            self.charge(1)?;
            match tok {
                Tok::Start if lexer.tag().name.eq_ignore_ascii_case(name) && !lexer.tag().self_close => depth = depth.saturating_add(1),
                Tok::End(end) if end.eq_ignore_ascii_case(name) => depth = depth.saturating_sub(1),
                _ => {}
            }
        }
        Ok(())
    }

    /// `what`, with the cell's id in front of it when the label has one.
    fn case(&self, what: &str) -> String {
        if self.opts.cell.is_empty() { what.to_owned() } else { format!("{}: {what}", self.opts.cell) }
    }

    // ---------------------------------------------------------------------------------------------------------------------------------------- paragraphs

    /// The room of the block the text is in.
    pub(super) fn room(&self) -> Room {
        self.stack.last().map_or(self.root_room, |f| f.room)
    }

    /// The alignment of the block the text is in.
    fn top_align(&self) -> Option<Align> {
        self.stack.last().and_then(|f| f.align)
    }

    /// Writes `c` into the paragraph, in the format of the elements that are open.
    pub(super) fn emit(&mut self, c: char) {
        if !self.started {
            self.cur.align = self.top_align();
            let room = self.room();
            self.measure = Measure { room, before: self.gap.take(), mark: None, largest: 0.0, tallest: 0.0, factor: 0.0 };
            self.started = true;
            let rtl = self.stack.last().is_some_and(|f| f.rtl);
            if let Some(pasting) = self.pasting.as_mut() {
                pasting.para.rtl = rtl;
            }
        }
        if !self.run_ready {
            self.open_run();
        }
        if let Some(pasting) = self.pasting.as_mut() {
            pasting.sign_only = false;
        }
        if let Some(run) = self.cur.runs.last_mut() {
            run.text.push(c);
            if !c.is_whitespace() && !draws_nothing(&run.fmt) {
                self.ground.see(self.stack.last().and_then(|f| f.ground));
            }
        }
    }

    /// Makes the last run of the paragraph the one for the format now in force: it is the last run when its format is equal, else a new one.
    fn open_run(&mut self) {
        let fmt = self.stack.last().map_or(&self.root, |f| &f.fmt);
        let after_picture = self.pasting.as_mut().is_some_and(|pasting| std::mem::take(&mut pasting.picture));
        let extra = RunExtra { after_picture, ..self.stack.last().map_or_else(RunExtra::default, |f| f.extra) };
        // A picture begins a run of its own, also after one that began at another picture.
        let kept = !after_picture && self.pasting.as_ref().is_none_or(|pasting| pasting.current.last() == Some(&extra));
        if self.cur.runs.last().is_none_or(|last| last.fmt != *fmt || !kept) {
            self.cur.runs.push(Run { text: String::new(), fmt: fmt.clone() });
            if let Some(pasting) = self.pasting.as_mut() {
                pasting.current.push(extra);
            }
            self.owed = self.owed.saturating_add(RUN_STEPS);
        }
        self.run_ready = true;
        self.measure_run();
    }

    /// Takes back the space that collapsing wrote at the end of the paragraph, if that is the last thing in it.
    pub(super) fn trim_trailing_space(&mut self) {
        if !self.trailing_space {
            return;
        }
        self.trailing_space = false;
        self.run_ready = false;
        if let Some(run) = self.cur.runs.last_mut()
            && run.text.ends_with(' ')
        {
            run.text.pop();
            if run.text.is_empty() {
                self.drop_last_run();
            }
        }
    }

    /// Takes the last run of the paragraph away, with what was gathered of it for a paste.
    fn drop_last_run(&mut self) {
        self.cur.runs.pop();
        if let Some(pasting) = self.pasting.as_mut() {
            pasting.current.truncate(self.cur.runs.len());
        }
    }

    /// A line break inside the paragraph, taking back the space before it.
    pub(super) fn line_break(&mut self) {
        self.trim_trailing_space();
        self.emit(LINE_BREAK);
        self.at_start = true;
        self.trailing_space = false;
    }

    /// Ends the paragraph, if it holds anything. A break at the very end of an HTML block makes no line of its own, and the paragraph that is left with nothing is an empty line.
    pub(super) fn finish_paragraph(&mut self) {
        if !self.started {
            return;
        }
        self.trim_trailing_space();
        if !self.keeps_end_break
            && let Some(run) = self.cur.runs.last_mut()
            && run.text.ends_with(LINE_BREAK)
        {
            run.text.pop();
            if run.text.is_empty() {
                self.drop_last_run();
            }
        }
        self.cur.space = self.space_of_paragraph();
        let para = std::mem::take(&mut self.cur);
        if let Some(pasting) = self.pasting.as_mut() {
            pasting.end_paragraph(para.runs.len());
        }
        self.paras.push(para);
        self.owed = self.owed.saturating_add(PARA_STEPS);
        self.started = false;
        self.at_start = true;
        self.trailing_space = false;
        self.run_ready = false;
    }

    // ------------------------------------------------------------------------------------------------------------------------------------------ text

    /// One character of the text of an HTML label.
    fn html_char(&mut self, c: char) {
        let first_of_pre = std::mem::take(&mut self.skip_lf);
        if first_of_pre && (c == '\n' || c == '\r') {
            self.last_cr = c == '\r';
            return;
        }
        if !keep_char(c) || turns_text_round(c) {
            return;
        }
        if self.stack.last().is_some_and(|f| f.pre) {
            self.pre_char(c);
        } else if is_html_ws(c) {
            if !self.at_start && !self.trailing_space {
                self.emit(' ');
                self.trailing_space = true;
            }
        } else {
            self.emit(c);
            self.at_start = false;
            self.trailing_space = false;
        }
    }

    /// One character inside a `pre`: kept as it is, and a line feed (or a carriage return, or both) is a line break.
    fn pre_char(&mut self, c: char) {
        match c {
            '\n' if self.last_cr => self.last_cr = false,
            '\r' | '\n' => {
                self.last_cr = c == '\r';
                self.emit(LINE_BREAK);
            }
            _ => {
                self.last_cr = false;
                self.emit(c);
            }
        }
        self.at_start = false;
        self.trailing_space = false;
    }

    /// The text of a plain label: as it stands, each line feed (a carriage return, or a pair) a line break, a character XML cannot hold or that turns text round
    /// left out.
    pub(super) fn plain(&mut self, text: &str) {
        let mut chars = text.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                '\r' => {
                    if chars.peek() == Some(&'\n') {
                        chars.next();
                    }
                    self.emit(LINE_BREAK);
                }
                '\n' => self.emit(LINE_BREAK),
                c if keep_char(c) && !turns_text_round(c) => self.emit(c),
                _ => {}
            }
        }
    }
}

/// HTML's white space as text collapses it: space, tab, line feed, form feed and carriage return.
fn is_html_ws(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\x0C' | '\r')
}
