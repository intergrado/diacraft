//! What a label's attributes say: the `style` attribute's properties, the colours, the sizes of `font`, an `align`, and a link's address (S-R25).
//!
//! **Only what the table of S-R25 names is read.** In a `style` attribute that is `font-family`, `font-size` (a length, a percentage or a keyword), `color`, `font-weight` (bold
//! at 600 and above, or `bold`), `font-style` (`italic`), `text-decoration` (`underline`, `line-through`), `text-align` (on a block or a cell) and what [`BoxStyle`] reads; every
//! other property is skipped, and a value that is not understood changes nothing. Nothing is evaluated and nothing is fetched: a `url(...)` is a value no property here takes.
//!
//! **Letters that draw nothing**: a `font-size` of 0 is read as a size of 0, and a `color` of a `style` keeps its opacity, so that a label's clear letters are drawn as
//! the file says.
//!
//! **Linear.** A `style` is walked once, a piece at a time, and its pieces are read in the length they have: no piece is looked at twice. The label reader charges the bytes of a
//! style before it calls [`apply`].

mod box_style;
mod length;

pub(super) use box_style::{BoxStyle, LineValue};
pub(super) use length::{Length, Unit};

use std::sync::Arc;

use crate::read::decode::keep_char;
use crate::style::colour::{Spec, parse as parse_colour};

use super::{Align, Link, Rgb, RunFmt};

/// The longest a family name is kept, in characters: a font name is short, and a run's format is compared as often as its text changes.
pub(super) const MAX_FAMILY_CHARS: usize = 128;

/// The longest address of a link that is kept, in bytes: 32 KiB. **A choice of ours**: the address becomes a cell of the model, and a real link is a few hundred bytes.
pub(super) const MAX_LINK_BYTES: usize = 32 * 1024;

/// The sizes in px that `font size` 1 to 7 stand for, as a browser draws them (S-R62). The first six are those of `font-size`'s keywords `x-small` to `xx-large`.
const HTML_SIZES: [f64; 7] = [10.0, 13.0, 16.0, 18.0, 24.0, 32.0, 48.0];

/// The keywords of `font-size` that stand for the sizes of `font size` 1 to 6.
const SIZE_WORDS: [&str; 6] = ["x-small", "small", "medium", "large", "x-large", "xx-large"];

/// The monospace face that the words of code are drawn in (S-R25).
pub(super) const MONOSPACE: &str = "Courier New";

/// What a label's `style` attribute is read against.
pub(super) struct Ctx {
    /// The size round the element, from which `em`, `%`, `smaller` and `larger` of a `font-size` count.
    pub(super) parent_px: f64,
    /// The largest size a run is given.
    pub(super) max_px: f64,
    /// Whether the element is a block or a cell, whose `text-align` is the paragraph's.
    pub(super) block: bool,
}

/// The size in px of `font size` `size`: 10, 13, 16, 18, 24, 32 and 48 for 1 to 7, and the nearest end for a size outside them (HTML clamps a legacy size to 1 to 7).
pub(crate) fn html_font_px(size: i32) -> f64 {
    let index = usize::try_from(size.clamp(1, 7).saturating_sub(1)).unwrap_or(0);
    HTML_SIZES.get(index).copied().unwrap_or(16.0)
}

/// The number a `font size` attribute gives, by HTML's rules for a legacy font size: white space at the start is skipped; a leading `+` or `-` makes the number relative to 3; the
/// digits that follow are the number and anything after them is ignored; no digit is no size (`None`). The result is not clamped (that is [`html_font_px`]'s).
pub(crate) fn legacy_font_size(value: &str) -> Option<i32> {
    let text = value.trim_start_matches([' ', '\t', '\n', '\x0C', '\r']);
    let (sign, digits) = match text.as_bytes().first() {
        Some(b'+') => (1_i64, text.get(1..)?),
        Some(b'-') => (-1_i64, text.get(1..)?),
        _ => (0_i64, text),
    };
    let end = digits.bytes().position(|b| !b.is_ascii_digit()).unwrap_or(digits.len());
    let n = digits.get(..end).filter(|d| !d.is_empty())?;
    let number = n.bytes().fold(0_i64, |acc, b| acc.saturating_mul(10).saturating_add(i64::from(b - b'0')).min(1_000_000));
    let size = if sign == 0 { number } else { 3_i64.saturating_add(sign.saturating_mul(number)) };
    i32::try_from(size).ok()
}

/// The first family of a `font-family` list or of a `face`: the name up to the first comma outside quotes, quotes removed, at most [`MAX_FAMILY_CHARS`] characters; `None` when
/// there is none.
pub(crate) fn first_family(value: &str) -> Option<Arc<str>> {
    let text = value.trim();
    let name = match text.chars().next() {
        Some(quote @ ('"' | '\'')) => {
            let inner = text.get(1..)?;
            inner.split(quote).next()?
        }
        _ => text.split(',').next()?,
    };
    // A name is kept with no character that XML cannot hold, so that what the model is given as a font is written in any file.
    let name: String = name.trim().chars().filter(|c| keep_char(*c)).take(MAX_FAMILY_CHARS).collect();
    if name.is_empty() {
        return None;
    }
    Some(Arc::from(name))
}

/// The family a `font-family` or a `face` of a label names: [`first_family`], and the monospace face for the generic `monospace`.
pub(super) fn label_family(value: &str) -> Option<Arc<str>> {
    let family = first_family(value)?;
    Some(if family.eq_ignore_ascii_case("monospace") { Arc::from(MONOSPACE) } else { family })
}

/// The value without a trailing `!important`.
fn plain_value(value: &str) -> &str {
    let v = value.trim();
    match v.rfind('!') {
        Some(at) if v.get(at.saturating_add(1)..).is_some_and(|rest| rest.trim().eq_ignore_ascii_case("important")) => {
            v.get(..at).unwrap_or(v).trim_end()
        }
        _ => v,
    }
}

/// A CSS length as the px of a letter's size, `em` and `%` of `base_px`: a unit this reader does not take, a number that is not one and a size that is not above 0 give `None`.
/// The result is at most `max_px`.
pub(super) fn length_px(value: &str, base_px: f64, max_px: f64) -> Option<f64> {
    let length = Length::parse(value)?;
    let px = match length.unit {
        Unit::Percent => base_px * length.value / 100.0,
        _ => length.px(base_px)?,
    };
    (px.is_finite() && px > 0.0).then(|| px.min(max_px))
}

/// The size a `font-size` says, counted from `parent_px`: a keyword, a length, a percentage, or 0 for letters of no size.
fn font_size(value: &str, parent_px: f64, max_px: f64) -> Option<f64> {
    let word = value.trim().to_ascii_lowercase();
    if let Some(px) = SIZE_WORDS.iter().zip(HTML_SIZES).find(|(name, _)| **name == word).map(|(_, px)| px) {
        return Some(px);
    }
    match word.as_str() {
        "smaller" => return Some((parent_px / 1.2).min(max_px)),
        "larger" => return Some((parent_px * 1.2).min(max_px)),
        _ => {}
    }
    let zero = !word.starts_with('-') && Length::parse(&word).is_some_and(|l| l.value == 0.0);
    if zero { Some(0.0) } else { length_px(&word, parent_px, max_px) }
}

/// Whether a `font-weight` is bold: `bold` and `bolder`, or a number of 600 and above; `normal`, `lighter` and a number below 600 are not; anything else is no answer.
fn weight_is_bold(value: &str) -> Option<bool> {
    match value.to_ascii_lowercase().as_str() {
        "bold" | "bolder" => Some(true),
        "normal" | "lighter" => Some(false),
        other => other.parse::<f64>().ok().filter(|w| w.is_finite()).map(|w| w >= 600.0),
    }
}

/// What a `text-align` says, for a block.
fn align_of(value: &str) -> Option<Align> {
    match value.to_ascii_lowercase().as_str() {
        "left" | "start" => Some(Align::Left),
        "center" => Some(Align::Center),
        "right" | "end" => Some(Align::Right),
        "justify" => Some(Align::Justify),
        _ => None,
    }
}

/// What the `align` attribute of a block or a cell says.
pub(super) fn align_attribute(value: &str) -> Option<Align> {
    match value.trim().to_ascii_lowercase().as_str() {
        "left" => Some(Align::Left),
        "center" | "middle" => Some(Align::Center),
        "right" => Some(Align::Right),
        "justify" => Some(Align::Justify),
        _ => None,
    }
}

/// Applies the declarations of `style` to `fmt`, to `align` for a block, and to `boxes`: the properties of S-R25, in order (a later declaration of one wins), and nothing else.
pub(super) fn apply(style: &str, ctx: &Ctx, fmt: &mut RunFmt, align: &mut Option<Align>, boxes: &mut BoxStyle) {
    for piece in style.split(';') {
        let Some((name, value)) = piece.split_once(':') else { continue };
        let value = plain_value(value);
        if value.is_empty() {
            continue;
        }
        let name = name.trim();
        declare(name, value, ctx, fmt, align);
        boxes.declare(name, value);
    }
}

/// One declaration.
fn declare(name: &str, value: &str, ctx: &Ctx, fmt: &mut RunFmt, align: &mut Option<Align>) {
    let is = |wanted: &str| name.eq_ignore_ascii_case(wanted);
    if is("font-family") {
        if let Some(family) = label_family(value) {
            fmt.family = Some(family);
        }
    } else if is("font-size") {
        fmt.size_px = font_size(value, ctx.parent_px, ctx.max_px).or(fmt.size_px);
    } else if is("color") {
        fmt.color = colour_with_opacity(value).or(fmt.color);
    } else if is("font-weight") {
        fmt.bold = weight_is_bold(value).or(fmt.bold);
    } else if is("font-style") {
        fmt.italic = italic_of(value).or(fmt.italic);
    } else if is("text-decoration") || is("text-decoration-line") {
        decorate(value, fmt);
    } else if is("text-align") && ctx.block {
        *align = align_of(value).or(*align);
    }
}

/// `italic` and `oblique` are italic and `normal` is not; anything else is no answer.
fn italic_of(value: &str) -> Option<bool> {
    let lower = value.to_ascii_lowercase();
    match lower.split_whitespace().next()? {
        "italic" | "oblique" => Some(true),
        "normal" => Some(false),
        _ => None,
    }
}

/// `underline` and `line-through` turn their decoration on; `none` turns nothing off (a decoration an ancestor draws is drawn through its children).
fn decorate(value: &str, fmt: &mut RunFmt) {
    for word in value.split_whitespace() {
        if word.eq_ignore_ascii_case("underline") {
            fmt.underline = Some(true);
        } else if word.eq_ignore_ascii_case("line-through") {
            fmt.strike = Some(true);
        }
    }
}

/// The colour a CSS value says, by the one parser a style's colours are read with (S-R17): every form it reads, and the first colour of `light-dark()`. The opacity is not read.
/// `transparent`, a keyword that names a colour by a cell (`default`, `inherit` and the rest) and anything else are no colour.
pub(super) fn colour(value: &str) -> Option<Rgb> {
    let v = value.trim();
    if v.eq_ignore_ascii_case("transparent") {
        return None;
    }
    match parse_colour(v)? {
        Spec::Colour(c) => Some(Rgb::new(c.r, c.g, c.b)),
        _ => None,
    }
}

/// [`colour`] with the opacity the value says, for the `color` of a `style`: `transparent` and a colour of no opacity draw nothing.
pub(super) fn colour_with_opacity(value: &str) -> Option<Rgb> {
    match parse_colour(value.trim())? {
        Spec::Colour(c) => Some(Rgb { r: c.r, g: c.g, b: c.b, a: c.a }),
        _ => None,
    }
}

/// The address of a link, as S-R25 keeps it: with the white space browsers ignore taken out (the ends, and tabs and line feeds inside, so that `java<tab>script:` is what it is),
/// an `http:`, `https:` or `mailto:` address, or `data:page/id,` and a page's id. `None` for any other scheme, for no scheme, and for an address past [`MAX_LINK_BYTES`].
pub(crate) fn link_of(href: &str) -> Option<Link> {
    if href.len() > MAX_LINK_BYTES.saturating_mul(2) {
        return None;
    }
    let cleaned: String = href.trim_matches(|c: char| c <= ' ').chars().filter(|c| !matches!(c, '\t' | '\n' | '\r') && keep_char(*c)).collect();
    if cleaned.len() > MAX_LINK_BYTES {
        return None;
    }
    let scheme_end = cleaned.find(':')?;
    let scheme = cleaned.get(..scheme_end)?.to_ascii_lowercase();
    match scheme.as_str() {
        "http" | "https" | "mailto" => Some(Link::Url(cleaned)),
        "data" => {
            let rest = cleaned.get(scheme_end.saturating_add(1)..)?;
            let id = rest.get(..8).filter(|p| p.eq_ignore_ascii_case("page/id,")).and_then(|_| rest.get(8..))?;
            (!id.is_empty()).then(|| Link::Page(id.to_owned()))
        }
        _ => None,
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/mxfile/src/html/css/tests.rs"]
mod tests;
