//! A font of a metafile, as far as a text needs it.

use std::sync::Arc;

use super::cursor::Cursor;
use super::strings;

/// The weight from which letters are bold: semi-bold.
const BOLD_FROM: u16 = 7;

/// What a font action says about the letters.
pub(super) struct SvmFont {
    pub family: Arc<str>,
    /// The em, in the units of the map mode.
    pub height: f64,
    /// The width of the letters against their natural one: 0 is natural.
    pub width: f64,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike_out: bool,
    /// The turn of the text in degrees, counter-clockwise on the screen.
    pub turn: f64,
}

impl SvmFont {
    /// Reads the block, and with it the character set that says how the texts after it are stored.
    pub fn read(c: &mut Cursor) -> Option<(SvmFont, u16)> {
        let (_, mut body) = c.block()?;
        let family = strings::name(&mut body)?;
        strings::name(&mut body)?;
        let [width, height] = body.point()?;
        let charset = body.u16()?;
        // Kind and pitch.
        body.take(4)?;
        let weight = body.u16()?;
        let underline = body.u16()?;
        let strikeout = body.u16()?;
        let italic = body.u16()?;
        // Language and width type.
        body.take(4)?;
        let turn = f64::from(body.i16()?) / 10.0;
        let family = family.split(';').next().unwrap_or_default().trim();
        let font = SvmFont {
            family: Arc::from(family),
            height,
            width,
            bold: weight >= BOLD_FROM,
            italic: matches!(italic, 1 | 2),
            underline: matches!(underline, 1..=18) && underline != 4,
            strike_out: matches!(strikeout, 1 | 2 | 4..=6),
            turn,
        };
        Some((font, charset))
    }
}
