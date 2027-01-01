//! The HTML fragment of the runs copied (ours): a `p` for each paragraph with its side, indents, spacing and tab stops and, for one that reads
//! right to left, `dir="rtl"`; a `ul` of `li` for bulleted paragraphs ([`list`]); a `span` for each run with its face, size, colour, bold, italic, lines under
//! and through, and letter case as **inline styles alone** (no sheet, no class, no script, no address), with `sup` or `sub` for a raised or lowered run; `br`
//! for a break inside a paragraph and for an empty one. **A paragraph whose spaces or tabs a paste would lose is a `pre`** ([`white_space`]): DiaCraft's own
//! paste reads HTML before rich text, and keeps white space in a `pre` alone. Every character is escaped, and a face's name keeps its letters, digits, spaces,
//! `-`, `_` and `.` only, so that it cannot leave its quotation marks.

mod list;
mod run;
mod style;

use super::char_look::CharLook;
use super::para::Para;
use super::rich::Rich;
use super::{Align, Out, Rgb, face};
use list::OpenList;

/// Adds a character of the text.
fn character(out: &mut Out, c: char) -> Option<()> {
    match c {
        '&' => out.push("&amp;"),
        '<' => out.push("&lt;"),
        '>' => out.push("&gt;"),
        '"' => out.push("&quot;"),
        '\'' => out.push("&#39;"),
        '\n' | '\u{2028}' => out.push("<br>"),
        c if c.is_control() && c != '\t' => Some(()),
        c => out.push(c.encode_utf8(&mut [0; 4])),
    }
}

/// A size in points, to a hundredth.
fn points(size: f64) -> f64 {
    // 12 points is the size a run no cell sets has.
    if size.is_finite() { (size.clamp(0.5, 1_638.0) * 100.0).round() / 100.0 } else { 12.0 }
}

/// A face's name as a style holds it.
fn name_of(font: &str) -> String {
    face(font, |c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.'))
}

/// The declarations of a face, a size and a colour.
fn face_style(font: &str, size: f64, color: Rgb) -> String {
    let Rgb(red, green, blue) = color;
    format!("font-family:'{}';font-size:{}pt;color:#{red:02x}{green:02x}{blue:02x}", name_of(font), points(size))
}

/// The pieces of `paragraph`, or `br` for one with none.
fn pieces(out: &mut Out, paragraph: &Para, runs: &[(String, String)]) -> Option<()> {
    if paragraph.pieces.is_empty() {
        out.push("<br>")?;
    }
    for piece in &paragraph.pieces {
        let Some((opening, closing)) = runs.get(piece.look) else { continue };
        out.push(opening)?;
        for c in piece.text.chars() {
            character(out, c)?;
        }
        out.push(closing)?;
    }
    Some(())
}

/// What the white space of a paragraph asks of its tag: whether it is a `pre`, and whether its style keeps white space. `first` and `last` say that the
/// paragraph begins and ends the copy. A `pre` is where a paste would lose something: a tab, two spaces together, or a space at an end of a line **inside**
/// the copy. A single space at an end of the copy only asks that white space be kept, as DiaCraft's paste trims the two ends of what it reads and many
/// programs show a `pre` as a block of code.
fn white_space(paragraph: &Para, first: bool, last: bool) -> (bool, bool) {
    let (mut pre, mut starts, mut before) = (false, false, None);
    for c in paragraph.pieces.iter().flat_map(|piece| piece.text.chars()) {
        match (before, c) {
            (None, ' ') => {
                starts = true;
                pre = !first;
            }
            (_, '\t') | (Some(' '), ' ' | '\u{2028}') | (Some('\u{2028}'), ' ') => pre = true,
            _ => {}
        }
        before = Some(c);
    }
    let ends = before == Some(' ');
    pre = pre || (ends && !last);
    (pre, pre || starts || ends)
}

/// The paragraph `paragraph` as a `p`, or a `pre`.
fn plain_paragraph(out: &mut Out, paragraph: &Para, default_tab: f64, (first, last): (bool, bool), runs: &[(String, String)]) -> Option<()> {
    let (pre, kept) = white_space(paragraph, first, last);
    let tag = if pre { "pre" } else { "p" };
    let direction = if paragraph.rtl { " dir=\"rtl\"" } else { "" };
    let style = style::of_paragraph(paragraph, default_tab, kept);
    out.push(&format!("<{tag}{direction} style=\"{style}\">"))?;
    pieces(out, paragraph, runs)?;
    out.push(&format!("</{tag}>"))
}

/// The fragment of `rich`; `None` when it would be longer than `most` bytes.
pub(super) fn write(rich: &Rich, most: usize) -> Option<String> {
    let runs: Vec<(String, String)> = rich.looks.iter().map(run::tags).collect();
    let mut out = Out { text: String::new(), most };
    let last = rich.paragraphs.len().saturating_sub(1);
    let mut open = OpenList::default();
    for (n, paragraph) in rich.paragraphs.iter().enumerate() {
        let ends = (n == 0, n == last);
        match &paragraph.mark {
            Some(mark) => {
                let (_, kept) = white_space(paragraph, ends.0, ends.1);
                open.item(&mut out, mark, paragraph, rich.default_tab, kept)?;
                pieces(&mut out, paragraph, &runs)?;
                out.push("</li>")?;
            }
            None => {
                open.close(&mut out)?;
                plain_paragraph(&mut out, paragraph, rich.default_tab, ends, &runs)?;
            }
        }
    }
    open.close(&mut out)?;
    Some(out.text)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/formatting/copy/html/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/formatting/copy/html/kani_proofs.rs"]
mod kani_proofs;
