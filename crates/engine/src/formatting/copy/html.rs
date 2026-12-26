//! The HTML fragment of the runs copied (ours): a `p` for each paragraph with its side and, for one that reads right to left, `dir="rtl"`;
//! a `span` for each run with its face, size, colour, bold, italic and underline as **inline styles alone** (no sheet, no class, no script, no address); `br`
//! for a break inside a paragraph and for an empty one. **A paragraph whose spaces or tabs a paste would lose is a `pre`** ([`white_space`]): DiaCraft's own
//! paste reads HTML before rich text, and keeps white space in a `pre` alone. Every character is escaped, and a face's name keeps its letters, digits, spaces,
//! `-`, `_` and `.` only, so that it cannot leave its quotation marks.

use super::{Align, CharLook, Out, Para, Rgb, Rich, face};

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

/// The opening tag of a run.
fn span(look: &CharLook) -> String {
    let Rgb(red, green, blue) = look.color;
    let name = face(&look.font, |c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.'));
    let mut tag = format!("<span style=\"font-family:'{name}';font-size:{}pt;color:#{red:02x}{green:02x}{blue:02x}", points(look.size));
    for (on, style) in [
        (look.bold, ";font-weight:bold"),
        (look.italic, ";font-style:italic"),
        (look.underline, ";text-decoration:underline"),
        (look.double_underline, ";text-decoration:underline double"),
    ] {
        if on {
            tag.push_str(style);
        }
    }
    tag.push_str("\">");
    tag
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

/// The fragment of `rich`; `None` when it would be longer than `most` bytes.
pub(super) fn write(rich: &Rich, most: usize) -> Option<String> {
    let spans: Vec<String> = rich.looks.iter().map(span).collect();
    let mut out = Out { text: String::new(), most };
    let last = rich.paragraphs.len().saturating_sub(1);
    for (n, paragraph) in rich.paragraphs.iter().enumerate() {
        let (pre, kept) = white_space(paragraph, n == 0, n == last);
        let tag = if pre { "pre" } else { "p" };
        let direction = if paragraph.rtl { " dir=\"rtl\"" } else { "" };
        let side = match paragraph.side() {
            Align::Left => "left",
            Align::Center => "center",
            Align::Right => "right",
            Align::Justify | Align::Distributed => "justify",
        };
        let space = if kept { ";white-space:pre-wrap" } else { "" };
        out.push(&format!("<{tag}{direction} style=\"margin:0;text-align:{side}{space}\">"))?;
        if paragraph.pieces.is_empty() {
            out.push("<br>")?;
        }
        for piece in &paragraph.pieces {
            let Some(span) = spans.get(piece.look) else { continue };
            out.push(span)?;
            for c in piece.text.chars() {
                character(&mut out, c)?;
            }
            out.push("</span>")?;
        }
        out.push(&format!("</{tag}>"))?;
    }
    Some(out.text)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/formatting/copy/html/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/formatting/copy/html/kani_proofs.rs"]
mod kani_proofs;
