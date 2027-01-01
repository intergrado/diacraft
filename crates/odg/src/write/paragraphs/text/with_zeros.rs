//! The content of a paragraph written whole that holds elements or links: the spans of its runs, each element at its offset, and each link round its characters.

use std::collections::HashMap;
use std::iter::Peekable;
use std::str::CharIndices;

use super::super::runs;
use super::super::zero::{self, Zero};
use super::base::Base;
use super::{WORDS_FIELD_CUT, take};
use crate::write::elements::frame::Editor;
use crate::write::markup::scan::Fam;
use crate::write::{WriteError, splice};

/// The content as it is written: what is put, and where the writing stands.
struct Content<'z> {
    zeros: &'z [Zero],
    /// The bytes of each element, as they are written.
    texts: &'z [String],
    spaces: zero::Spaces<'z>,
    out: String,
    items: Vec<(usize, String)>,
    /// The next element to put.
    next: usize,
    /// The start tag of the run's `text:span`, when it has one, and the end tag of any.
    span: Option<String>,
    span_end: String,
    /// The span is open, a link is.
    in_span: bool,
    in_link: bool,
    /// How often the run's span was opened.
    opened: usize,
    /// No span is opened and no character written once the content holds more bytes than these: it is then refused.
    most: usize,
}

impl Content<'_> {
    /// Opens the run's span, when it has one that is not open.
    fn open_span(&mut self) {
        if let Some(tag) = self.span.as_ref().filter(|_| !self.in_span && self.out.len() <= self.most) {
            self.out.push_str(tag);
            self.in_span = true;
            self.opened = self.opened.saturating_add(1);
        }
    }

    fn close_span(&mut self) {
        if self.in_span {
            self.out.push_str(&self.span_end);
            self.in_span = false;
        }
    }

    /// Writes characters of the run, inside its span.
    fn text(&mut self, piece: &str) {
        if !piece.is_empty() {
            self.open_span();
            self.spaces.text(piece, &mut self.out);
        }
    }

    /// Writes the characters of `run` and the elements that stand among them: `chars` is the walk of the paragraph's characters `shown`, which stands where the run starts.
    fn run<'t>(&mut self, (shown, chars): (&'t str, &mut Peekable<CharIndices<'t>>), run: &runs::Run) -> Result<(), WriteError> {
        let mut pos = run.start;
        while let Some(z) = self.zeros.get(self.next).filter(|z| z.at < run.end) {
            let (at, len) = (z.at, z.len);
            self.text(take(shown, chars, at.saturating_sub(pos))?);
            // A field's characters are what its element shows, and are not written again (a mark has none).
            if at.saturating_add(len) > run.end {
                return Err(WriteError::Unsupported(WORDS_FIELD_CUT));
            }
            take(shown, chars, len)?;
            pos = at.max(pos).saturating_add(len);
            self.put()?;
        }
        self.text(take(shown, chars, run.end.saturating_sub(pos))?);
        self.close_span();
        Ok(())
    }

    /// Puts the next element. **A tag of a link stands outside every span**, so that one link goes round all the spans of its characters: the run's span is closed before it, and opened again by what
    /// follows of the run.
    fn put(&mut self) -> Result<(), WriteError> {
        let (Some(z), Some(text)) = (self.zeros.get(self.next), self.texts.get(self.next)) else {
            return Err(WriteError::Mismatch("a zero-width element is not there to put"));
        };
        if let Some(end) = z.link {
            if end.closes != self.in_link {
                return Err(WriteError::Mismatch("the ends of the links of a paragraph cross"));
            }
            self.in_link = !end.closes;
            self.close_span();
        }
        if z.len > 0 {
            self.open_span();
        }
        if z.field.is_some() {
            self.spaces.field(z.len);
        }
        self.out.push_str(text);
        self.items.push((z.at, text.clone()));
        if z.link.is_some_and(|end| end.closes) {
            self.spaces.link();
        }
        self.next = self.next.saturating_add(1);
        Ok(())
    }
}

impl Editor<'_, '_> {
    /// The content that reads as the paragraph of the characters `shown` and the runs `runs` and holds the elements `zeros` (R10 item 5 and 6): each run with a style as a `text:span` of its automatic
    /// text style, the others raw text, and each element at the offset it has: **at the paragraph's top level** when the offset is the paragraph's start or end, or
    /// lies between two runs (before the next run's span), **inside a run's `text:span`**, splitting its text there, when the characters on both sides belong to
    /// the one run, and a field inside the run whose characters it shows (a field the new runs cut is refused). **A tag of a link always stands at the top level**: a run it stands in is written as a
    /// span on each side of it. The characters are written in one pass ([`zero::Spaces`]): a space is `text:s` where a plain one would not read back, so both forms of the collapsing algorithm read the spaces the model holds.
    /// No `text:span` of the file is kept as its bytes here (a span that held an element has none of it to keep). Gives the content and, for the check of the
    /// bytes made, each element as `(offset, its bytes)` in the order written.
    pub(super) fn content_with_zeros(
        &mut self,
        (shown, runs): (&str, &[runs::Run]),
        zeros: &mut [Zero],
        (text_prefix, declare): (&str, &str),
        (reuse, base): (&[&HashMap<String, String>], Option<&Base<'_>>),
        scope: u32,
    ) -> Result<(String, Vec<(usize, String)>), WriteError> {
        let total = shown.chars().count();
        if zero::arrange(zeros, total).is_some() {
            return Err(WriteError::Mismatch("a zero-width element is put past the end of its paragraph"));
        }
        let (_, texts) = self.zero_bytes(zeros, scope)?;
        let mut items: Vec<(usize, String)> = Vec::new();
        items.try_reserve_exact(zeros.len()).map_err(|_| WriteError::Limit { what: zero::MEMORY_WORDS, max: 0 })?;
        // One stretch of characters for each run: the whole paragraph, with no span, when it has none.
        let whole = [runs::Run { start: 0, end: total, row: 0, props: None }];
        let stretches: &[runs::Run] = if runs.is_empty() { &whole } else { runs };
        let most = self.markup_left();
        let spaces = zero::Spaces::new(shown, text_prefix, declare).within(most);
        let span_end = format!("</{text_prefix}:span>");
        let mut content = Content {
            zeros,
            texts: &texts,
            spaces,
            out: String::new(),
            items,
            next: 0,
            span: None,
            span_end,
            in_span: false,
            in_link: false,
            opened: 0,
            most,
        };
        self.work.order_steps = self.work.order_steps.saturating_add(content.zeros.len() as u64);
        let mut chars = shown.char_indices().peekable();
        for run in stretches {
            // Elements at the run's start that are no field's characters go before its span.
            while content.zeros.get(content.next).is_some_and(|z| z.at <= run.start && z.len == 0) {
                content.put()?;
            }
            let style = match run.props.as_deref().filter(|p| p.writes()) {
                Some(props) => Some(self.run_style(props, reuse, base.map(|b| (b, run.start)))?),
                None => None,
            };
            if let Some(style) = &style {
                self.work.charge_attribute(self.limits)?;
                content.span = Some(format!("<{text_prefix}:span{declare} {text_prefix}:style-name=\"{}\">", splice::escape_value(style, b'"')));
                content.open_span();
            }
            content.run((shown, &mut chars), run)?;
            self.markup_fits(content.out.len())?;
            if let Some(style) = style {
                self.spans_again(&style, content.opened)?;
            }
            (content.span, content.opened) = (None, 0);
        }
        // What is left stands at the paragraph's end.
        while content.next < content.zeros.len() {
            content.put()?;
        }
        if content.in_link {
            return Err(WriteError::Mismatch("a link of a paragraph is not closed"));
        }
        self.markup_fits(content.out.len())?;
        Ok((content.out, content.items))
    }

    /// Counts the spans of one run beside its first, `opened` in all, which name its style `style` as well.
    fn spans_again(&mut self, style: &str, opened: usize) -> Result<(), WriteError> {
        for _ in 1..opened {
            self.work.charge_attribute(self.limits)?;
            if let Some(book) = self.book.as_mut()
                && let Some(i) = book.find_def(style, Fam::Text)
            {
                book.add_reference(i);
            }
        }
        Ok(())
    }
}
