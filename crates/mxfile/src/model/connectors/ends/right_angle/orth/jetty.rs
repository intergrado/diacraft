//! The jetty of an end: how far, in px, its leg runs straight out of its shape at the least (S-R64 point 1).

use crate::style::keys::parse_decimal;
use crate::style::{Key, Style};

/// The jetty with no key, and the step of an `auto` one.
const STEP: f64 = 10.0;

/// The length of a line mark with no `startSize` or `endSize`.
const MARK: f64 = 6.0;

/// The jetty of the source (`source`) or the target of the connector of `style`: its own key, else `jettySize`. `None` for a value that is no number, with which draw.io draws no
/// line.
pub(in crate::model::connectors::ends::right_angle) fn jetty(style: &Style, source: bool) -> Option<f64> {
    let (own, arrow, size) =
        if source { (Key::SourceJettySize, Key::StartArrow, Key::StartSize) } else { (Key::TargetJettySize, Key::EndArrow, Key::EndSize) };
    let value = style.text(own).or_else(|| style.text(Key::JettySize));
    match value {
        None => Some(STEP),
        Some("auto") if style.text(arrow).unwrap_or("none") == "none" => Some(2.0 * STEP),
        Some("auto") => Some(((style.num(size).unwrap_or(MARK) + STEP) / STEP).ceil().max(2.0) * STEP),
        Some(text) => parse_decimal(text),
    }
}
