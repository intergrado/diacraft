//! Rich Text Format of the runs copied (ours): a header (`\ansi`, code page 1252, `\uc1`), the font table, the colour table, the lists
//! of the bulleted paragraphs ([`lists`]), then each paragraph (`\pard\plain`, its alignment, indents, spacing and tab stops ([`paragraph`]), `\rtlpar` for one
//! that reads right to left) with **one group for each run** (`\f`, `\fs` in half-points, `\cf`, `\b`, `\i`, `\ul`, `\strike`, `\caps`, `\super`), `\par`
//! between paragraphs and none after the last, so that a part of a line pastes into a line. **Every character past ASCII is `\uN?`** (a UTF-16 unit as a
//! signed number, with `?` for a reader that has no Unicode, and a character past the basic plane as two), so the document is all ASCII; `\`, `{` and `}` are
//! escaped, a tab is `\tab` and a break inside a paragraph `\line`. A font's name comes from a file: it is held to [`super::MAX_FONT_NAME`] characters,
//! loses its control characters and the `;` that would end it, and is escaped like the text. A form this has none for takes the nearest one: initial
//! capitals are written as the letters they show.

mod definition;
mod lists;
mod paragraph;

use super::char_look::CharLook;
use super::rich::{DEFAULT_TAB_INCHES, Rich};
use super::units::twips;
use super::{Align, FALLBACK_FONT, Out, Rgb, face};
use crate::formatting::settings::Position;
use lists::Lists;

/// The most half-points `\fs` is given: 1,638 points, the largest a word processor takes.
const MAX_HALF_POINTS: f64 = 3_276.0;

/// The font and colour tables as they are made, and the place of each run look in them.
struct Tables {
    fonts: Vec<String>,
    colours: Vec<Rgb>,
    looks: Vec<(usize, usize)>,
}

impl Tables {
    fn of(rich: &Rich) -> Tables {
        let (mut fonts, mut colours) = (Vec::new(), Vec::new());
        let looks = rich.looks.iter().map(|look| (place(&mut fonts, name_of(&look.font)), place(&mut colours, look.color))).collect();
        Tables { fonts, colours, looks }
    }

    /// Writes the header and the two tables.
    fn write(&self, out: &mut Out) -> Option<()> {
        out.push("{\\rtf1\\ansi\\ansicpg1252\\deff0\\uc1{\\fonttbl")?;
        for (at, name) in self.fonts.iter().enumerate() {
            out.push(&format!("{{\\f{at}\\fnil "))?;
            for c in name.chars() {
                character(out, c)?;
            }
            out.push(";}")?;
        }
        out.push("}{\\colortbl;")?;
        for Rgb(red, green, blue) in &self.colours {
            out.push(&format!("\\red{red}\\green{green}\\blue{blue};"))?;
        }
        out.push("}")
    }
}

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
    let flags = [
        (look.bold, "\\b"),
        (look.italic, "\\i"),
        (look.underline, "\\ul"),
        (look.double_underline, "\\uldb"),
        (look.strike, "\\strike"),
        (look.double_strike, "\\striked1"),
        (look.caps, "\\caps"),
        (look.small_caps, "\\scaps"),
        (look.position == Position::Superscript, "\\super"),
        (look.position == Position::Subscript, "\\sub"),
    ];
    for (on, word) in flags {
        if on {
            words.push_str(word);
        }
    }
    words.push(' ');
    words
}

/// A face's name as the font table holds it.
fn name_of(font: &str) -> String {
    face(font, |c| !c.is_control() && c != ';')
}

/// The RTF document of `rich`; `None` when it would be longer than `most` bytes.
pub(super) fn write(rich: &Rich, most: usize) -> Option<String> {
    let mut tables = Tables::of(rich);
    let lists = Lists::of(rich, &mut tables);
    // `\deff0` names a font even where a selection of line feeds has no run.
    if tables.fonts.is_empty() {
        tables.fonts.push(FALLBACK_FONT.to_owned());
    }
    let mut out = Out { text: String::new(), most };
    tables.write(&mut out)?;
    lists.write(&mut out)?;
    if (rich.default_tab - DEFAULT_TAB_INCHES).abs() > 1.0e-9 {
        out.push(&format!("\\deftab{}", twips(rich.default_tab)))?;
    }
    for (n, paragraph) in rich.paragraphs.iter().enumerate() {
        lists.own_mark(&mut out, rich, n)?;
        if n > 0 {
            out.push("\\par")?;
        }
        lists.item_mark(&mut out, n)?;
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
        out.push(&paragraph::words(paragraph))?;
        lists.item_words(&mut out, n)?;
        for piece in &paragraph.pieces {
            let (Some(look), Some((font, colour))) = (rich.looks.get(piece.look), tables.looks.get(piece.look)) else { continue };
            out.push(&run_words(look, *font, *colour))?;
            for c in piece.shown.as_deref().unwrap_or(&piece.text).chars() {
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
