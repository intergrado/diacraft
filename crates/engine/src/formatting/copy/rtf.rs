//! Rich Text Format of the runs copied (ours): a header (`\ansi`, code page 1252, `\uc1`), the font table, the colour table, then each
//! paragraph (`\pard\plain`, its alignment, `\rtlpar` for one that reads right to left) with **one group for each run** (`\f`, `\fs` in half-points, `\cf`,
//! `\b`, `\i`, `\ul`), `\par` between paragraphs and none after the last, so that a part of a line pastes into a line. **Every character past ASCII is `\uN?`**
//! (a UTF-16 unit as a signed number, with `?` for a reader that has no Unicode, and a character past the basic plane as two), so the document is all
//! ASCII; `\`, `{` and `}` are escaped, a tab is `\tab` and a break inside a paragraph `\line`. A font's name comes from a file: it is held to
//! [`super::MAX_FONT_NAME`] characters, loses its control characters and the `;` that would end it, and is escaped like the text.

use super::{Align, CharLook, FALLBACK_FONT, Out, Rgb, Rich, face};

/// The most half-points `\fs` is given: 1,638 points, the largest a word processor takes.
const MAX_HALF_POINTS: f64 = 3_276.0;

/// The place of `value` in `table`, added when it is not there.
fn place<T: PartialEq>(table: &mut Vec<T>, value: T) -> usize {
    table.iter().position(|held| *held == value).unwrap_or_else(|| {
        table.push(value);
        table.len().saturating_sub(1)
    })
}

/// `\fs` of a size in points.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the half-point size is clamped to 1 to MAX_HALF_POINTS")]
fn half_points(points: f64) -> u32 {
    let half = points * 2.0;
    // 12 points is the size a run no cell sets has.
    if half.is_finite() { half.round().clamp(1.0, MAX_HALF_POINTS) as u32 } else { 24 }
}

/// Adds a character of the document's text or of a name.
fn character(out: &mut Out, c: char) -> Option<()> {
    match c {
        '\\' => out.push("\\\\"),
        '{' => out.push("\\{"),
        '}' => out.push("\\}"),
        '\t' => out.push("\\tab "),
        '\n' | '\u{2028}' => out.push("\\line "),
        ' '..='~' => out.push(c.encode_utf8(&mut [0; 4])),
        // A control character draws nothing.
        c if c.is_control() => Some(()),
        c => {
            let mut units = [0_u16; 2];
            for unit in c.encode_utf16(&mut units) {
                out.push(&format!("\\u{}?", unit.cast_signed()))?;
            }
            Some(())
        }
    }
}

/// The control words of a run, up to the delimiter of its text. `font` and `colour` are places in the tables; colour 0 of the table is the automatic one.
fn run_words(look: &CharLook, font: usize, colour: usize) -> String {
    let mut words = format!("{{\\f{font}\\fs{}\\cf{}", half_points(look.size), colour.saturating_add(1));
    for (on, word) in [(look.bold, "\\b"), (look.italic, "\\i"), (look.underline, "\\ul"), (look.double_underline, "\\uldb")] {
        if on {
            words.push_str(word);
        }
    }
    words.push(' ');
    words
}

/// The RTF document of `rich`; `None` when it would be longer than `most` bytes.
pub(super) fn write(rich: &Rich, most: usize) -> Option<String> {
    let mut fonts: Vec<String> = Vec::new();
    let mut colours: Vec<Rgb> = Vec::new();
    let places: Vec<(usize, usize)> = rich
        .looks
        .iter()
        .map(|look| (place(&mut fonts, face(&look.font, |c| !c.is_control() && c != ';')), place(&mut colours, look.color)))
        .collect();
    // `\deff0` names a font even where a selection of line feeds has no run.
    if fonts.is_empty() {
        fonts.push(FALLBACK_FONT.to_owned());
    }
    let mut out = Out { text: String::new(), most };
    out.push("{\\rtf1\\ansi\\ansicpg1252\\deff0\\uc1{\\fonttbl")?;
    for (at, name) in fonts.iter().enumerate() {
        out.push(&format!("{{\\f{at}\\fnil "))?;
        for c in name.chars() {
            character(&mut out, c)?;
        }
        out.push(";}")?;
    }
    out.push("}{\\colortbl;")?;
    for Rgb(red, green, blue) in &colours {
        out.push(&format!("\\red{red}\\green{green}\\blue{blue};"))?;
    }
    out.push("}")?;
    for (n, paragraph) in rich.paragraphs.iter().enumerate() {
        if n > 0 {
            out.push("\\par")?;
        }
        out.push("\\pard\\plain")?;
        if paragraph.rtl {
            out.push("\\rtlpar")?;
        }
        out.push(match paragraph.side() {
            Align::Left => "\\ql",
            Align::Center => "\\qc",
            Align::Right => "\\qr",
            Align::Justify => "\\qj",
            Align::Distributed => "\\qd",
        })?;
        for piece in &paragraph.pieces {
            let (Some(look), Some((font, colour))) = (rich.looks.get(piece.look), places.get(piece.look)) else { continue };
            out.push(&run_words(look, *font, *colour))?;
            for c in piece.text.chars() {
                character(&mut out, c)?;
            }
            out.push("}")?;
        }
    }
    out.push("}")?;
    Some(out.text)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/formatting/copy/rtf/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/formatting/copy/rtf/kani_proofs.rs"]
mod kani_proofs;
