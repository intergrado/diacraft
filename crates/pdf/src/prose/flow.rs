//! A text of a report laid out to a width: its lines, its characters, and where its links lie.

use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::Arc;

use diacraft_fonts::script::script_of;
use diacraft_report::{Align, Link, Target};
use diacraft_text::{BlockFormat, Laid, ParaFormat, Run, cut_to, lay_out};
use kurbo::{Rect, Size};

use super::pieces::Span;
use super::sheet::LinkTo;
use super::style::{Role, Style, inches, line};

/// What breaks a line inside a paragraph, for the layout.
const LINE_SEPARATOR: char = '\u{2028}';

/// What a text that is cut ends with.
const ELLIPSIS: char = '\u{2026}';

/// The most characters that a text of one line is made from: more than any sheet is wide.
const MOST_IN_LINE: usize = 512;

/// The most times a line that is still too wide is made shorter. The first cut fits but where letters join.
const MOST_CUTS: usize = 8;

/// A text laid out.
pub(super) struct Words {
    pub(super) laid: Laid,
    /// The characters that the lines and glyphs of `laid` count.
    pub(super) source: String,
    /// The characters of each link, in order.
    links: Vec<(Range<usize>, LinkTo)>,
}

/// How a text is set.
#[derive(Clone, Copy, Debug)]
pub(super) struct Setting {
    pub(super) role: Role,
    pub(super) align: Align,
    /// Whether the text reads from right to left.
    pub(super) leftward: bool,
}

impl Words {
    /// How many lines there are.
    pub(super) fn lines(&self) -> u32 {
        u32::try_from(self.laid.lines.len()).unwrap_or(u32::MAX)
    }

    /// The width of the widest line, in inches.
    pub(super) fn width(&self) -> f64 {
        self.laid.size.width
    }

    /// The lines `lines` in the frame of the whole layout; none when there is no such line. What the layout has to say goes with the first line.
    pub(super) fn part(&self, lines: Range<usize>) -> Option<Laid> {
        let end = lines.end.min(self.laid.lines.len());
        let part = self.laid.lines.get(lines.start..end).filter(|part| !part.is_empty())?;
        let widest = part.iter().map(|line| line.width).fold(0.0, f64::max);
        Some(Laid {
            lines: part.to_vec(),
            size: Size::new(widest, part.iter().map(|line| line.height).sum()),
            // The paragraphs of this prose have no indent and no bullet: a part reaches as far as its widest line is wide.
            reach: widest,
            // What stands behind the words of a line draws nothing, and a part is only drawn.
            behind: 0.0,
            drawn_reach: widest,
            overflow: self.laid.overflow,
            lack: self.laid.lack,
            background: None,
            notes: if lines.start == 0 { self.laid.notes.clone() } else { Vec::new() },
        })
    }

    /// The links in the lines of `part`, each with one rectangle for each line, in the frame of the layout.
    pub(super) fn links(&self, part: &Laid) -> Vec<(LinkTo, Vec<Rect>)> {
        let mut found: BTreeMap<usize, Vec<(usize, Rect)>> = BTreeMap::new();
        for (at, line) in part.lines.iter().enumerate() {
            for glyph in line.runs.iter().flat_map(|run| &run.glyphs) {
                let link = self.links.partition_point(|(chars, _)| chars.end <= glyph.chars.start);
                if self.links.get(link).is_none_or(|(chars, _)| glyph.chars.start < chars.start) {
                    continue;
                }
                let rect = Rect::new(glyph.x, line.bottom, glyph.x + glyph.advance, line.top);
                let rects = found.entry(link).or_default();
                match rects.last_mut() {
                    Some((of, last)) if *of == at => *last = last.union(rect),
                    _ => rects.push((at, rect)),
                }
            }
        }
        let rects = |rects: Vec<(usize, Rect)>| rects.into_iter().map(|(_, rect)| rect).collect();
        found.into_iter().filter_map(|(link, lines)| Some((self.links.get(link)?.1.clone(), rects(lines)))).collect()
    }
}

/// Lays `spans` out as one paragraph, in lines of at most `width` inches or in one line. A line feed breaks a line, and one at the very end does nothing.
pub(super) fn lay(style: &Style<'_>, spans: &[Span<'_>], setting: Setting, width: Option<f64>) -> Words {
    let mut texts: Vec<String> = spans.iter().map(|span| with_separators(span.text)).collect();
    if let Some(last) = texts.iter_mut().rfind(|text| !text.is_empty())
        && last.ends_with(LINE_SEPARATOR)
    {
        last.pop();
    }
    let para = Arc::new(paragraph(setting));
    let (mut runs, mut links) = (Vec::new(), Vec::new());
    let mut at = 0usize;
    for (span, text) in spans.iter().zip(&texts).filter(|(_, text)| !text.is_empty()) {
        let start = at;
        at = at.saturating_add(text.chars().count());
        if let Some(link) = span.link {
            add_link(&mut links, start..at, link);
        }
        runs.push(Run::new(text.as_str(), Arc::new(style.letters(setting.role, span.marks, span.link.is_some())), Arc::clone(&para)));
    }
    if runs.is_empty() {
        // An empty text still takes one line.
        runs.push(Run::new("", Arc::new(style.letters(setting.role, diacraft_report::Style::default(), false)), para));
    }
    let block = BlockFormat { vertical_align: 0, ..BlockFormat::default() };
    Words { laid: lay_out(&runs, &block, width, style.db), source: texts.concat(), links }
}

/// Lays `text` out in one line of at most `width` inches. A longer one is cut and ends with an ellipsis.
pub(super) fn one_line(style: &Style<'_>, text: &str, role: Role, width: f64) -> Words {
    let short = cut_to(text, MOST_IN_LINE);
    let flat: String = short.chars().map(|c| if matches!(c, '\n' | '\r' | LINE_SEPARATOR) { ' ' } else { c }).collect();
    let set = |text: &str| {
        let span = Span { text, marks: diacraft_report::Style::default(), link: None };
        lay(style, &[span], Setting { role, align: Align::Left, leftward: false }, None)
    };
    let whole = set(&flat);
    if short.len() == text.len() && whole.width() <= width {
        return whole;
    }
    let mut kept = chars_within(&whole.laid, width - set(&ELLIPSIS.to_string()).width());
    let mut words = set(&cut_with_ellipsis(&flat, kept));
    for _ in 0..MOST_CUTS {
        if words.width() <= width || kept == 0 {
            break;
        }
        kept = kept.saturating_sub(kept.div_ceil(8));
        words = set(&cut_with_ellipsis(&flat, kept));
    }
    words
}

/// Whether `spans` read from right to left: whether their first letter does.
pub(super) fn reads_leftward(spans: &[Span<'_>]) -> bool {
    let script = spans.iter().flat_map(|span| span.text.chars()).find_map(script_of);
    script.is_some_and(|script| matches!(&script, b"Arab" | b"Hebr" | b"Syrc" | b"Thaa"))
}

/// `text` with every line break as a line separator, so that it stays one paragraph.
fn with_separators(text: &str) -> String {
    text.replace("\r\n", "\u{2028}").replace(['\n', '\r'], "\u{2028}")
}

/// Adds the link of the characters `chars`, as a part of the link before it when that ends there and goes to the same place.
fn add_link(links: &mut Vec<(Range<usize>, LinkTo)>, chars: Range<usize>, link: &Link) {
    let to = match link.target() {
        Target::Address(address) => LinkTo::Address(address.to_owned()),
        Target::Anchor(anchor) => LinkTo::Anchor(anchor.clone()),
    };
    match links.last_mut() {
        Some((last, same)) if last.end == chars.start && *same == to => last.end = chars.end,
        _ => links.push((chars, to)),
    }
}

/// The paragraph of a text set as `setting` says. A left side is where the text begins, which is on the right in a text that reads from right to left.
fn paragraph(setting: Setting) -> ParaFormat {
    let halign = match (setting.align, setting.leftward) {
        (Align::Left, _) | (Align::Right, true) => 0,
        (Align::Center, _) => 1,
        (Align::Right, false) => 2,
    };
    ParaFormat { halign, flags: u8::from(setting.leftward), sp_line: inches(line(setting.role)), ..ParaFormat::default() }
}

/// How many characters of the one line of `laid`, from the first on, are at most `width` inches wide together.
fn chars_within(laid: &Laid, width: f64) -> usize {
    let glyphs = laid.lines.iter().flat_map(|line| &line.runs).flat_map(|run| &run.glyphs);
    let mut glyphs: Vec<(usize, usize, f64)> = glyphs.map(|glyph| (glyph.chars.start, glyph.chars.end, glyph.advance)).collect();
    glyphs.sort_by_key(|(start, ..)| *start);
    let (mut taken, mut kept) = (0.0, 0);
    for (_, end, advance) in glyphs {
        taken += advance;
        if taken > width {
            break;
        }
        kept = end;
    }
    kept
}

/// The first `kept` characters of `text` and an ellipsis.
fn cut_with_ellipsis(text: &str, kept: usize) -> String {
    let mut cut = cut_to(text, kept).trim_end().to_owned();
    cut.push(ELLIPSIS);
    cut
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/pdf/src/prose/flow/tests.rs"]
mod tests;
