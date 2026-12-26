//! The text actions of a metafile: which part of a string is drawn, in what letters, and where.

use std::sync::Arc;

use crate::model::{Drawn, Font, HAlign, Placement, TextItem, VAlign};

use super::cursor::Cursor;
use super::font::SvmFont;
use super::places::{self, Letter, Spacing};
use super::player::Player;
use super::strings;

/// What the runs of one text action share.
struct Style<'a> {
    font: &'a SvmFont,
    color: [u8; 4],
    basis: [f64; 4],
    v_align: VAlign,
    background: Option<[u8; 4]>,
    underline_color: Option<[u8; 4]>,
}

impl Style<'_> {
    /// Keeps one run. Control characters draw nothing and keep their place, so they leave with their places.
    fn emit(&self, p: &mut Player, letters: Vec<Letter>, placement: Placement) {
        let placement = match placement {
            Placement::Origins(at) => Placement::Origins(at.into_iter().zip(&letters).filter(|(_, l)| !l.c.is_control()).map(|(o, _)| o).collect()),
            other => other,
        };
        let text: String = letters.iter().map(|l| l.c).filter(|c| !c.is_control()).collect();
        if text.is_empty() {
            return;
        }
        let count = text.chars().count() as u64;
        let font = Font {
            family: Arc::clone(&self.font.family),
            bold: self.font.bold,
            italic: self.font.italic,
            underline: self.font.underline,
            strike_out: self.font.strike_out,
            symbol: false,
        };
        let placement = match placement {
            Placement::Flow { origin, .. } => Placement::Flow { origin, h_align: HAlign::Left },
            other => other,
        };
        let item = TextItem {
            text,
            font,
            color: self.color,
            size: self.font.height,
            cell: false,
            basis: self.basis,
            placement,
            v_align: self.v_align,
            background: self.background,
            underline_color: self.underline_color,
        };
        p.emit(Drawn::Text(Box::new(item)), count);
    }
}

/// Plays a text action; `None` for a broken one.
pub(super) fn draw(p: &mut Player, kind: u16, version: u16, c: &mut Cursor) -> Option<()> {
    if matches!(kind, 115 | 146) {
        p.skip(if kind == 115 { "a text in a rectangle" } else { "a line of a text's decoration" });
        return Some(());
    }
    let at = c.point()?;
    let narrow = strings::text(c, p.charset)?;
    let width = if kind == 114 { c.u32()? } else { 0 };
    let (index, length) = (usize::from(c.u16()?), usize::from(c.u16()?));
    let spacing = match kind {
        113 => Spacing::Places(numbers(c)?),
        114 => Spacing::Width(f64::from(width)),
        _ => Spacing::Natural,
    };
    let units = if version >= 2 { strings::wide(c)? } else { narrow };
    // A length past the end goes to the end; an index past it draws nothing.
    let part = units.get(index..units.len().min(index.saturating_add(length))).unwrap_or_default();
    write(p, at, part, &spacing);
    Some(())
}

/// The list of places: a 32-bit count and as many numbers.
fn numbers(c: &mut Cursor) -> Option<Vec<f64>> {
    let n = usize::try_from(c.u32()?).ok()?;
    let n = c.counted(n, 4)?;
    (0..n).map(|_| c.i32().map(f64::from)).collect()
}

/// Draws `units` from the point `at`, in the letters and colours of the moment.
fn write(p: &mut Player, at: [f64; 2], units: &[u16], spacing: &Spacing) {
    let Some(font) = p.state.font.clone() else { return };
    let Some(color) = p.state.text_color.and_then(|color| p.ink(color)) else { return };
    let letters = places::letters(units);
    if font.height <= 0.0 || !p.cv.budget.text_chars(letters.len()) || !p.cv.budget.work(units.len() as u64) {
        return;
    }
    let xf = p.to_frame();
    let (sin, cos) = font.turn.to_radians().sin_cos();
    let (across, down) = (xf.a.abs(), xf.d.abs());
    // The frame vectors of one unit along the baseline and up from it: the letters are never mirrored.
    let along = [cos * across, -sin * down];
    let up = [-sin * across, -cos * down];
    let ratio = if font.width > 0.0 { font.width / font.height } else { 1.0 };
    let style = Style {
        font: &font,
        color,
        basis: [along[0] * ratio, along[1] * ratio, up[0], up[1]],
        v_align: match p.state.align {
            0 => VAlign::Top,
            2 => VAlign::Bottom,
            _ => VAlign::Baseline,
        },
        background: p.state.background,
        underline_color: p.state.underline_color,
    };
    for (chars, placement) in places::place(letters, spacing, xf.apply(at), along) {
        style.emit(p, chars, placement);
    }
}
