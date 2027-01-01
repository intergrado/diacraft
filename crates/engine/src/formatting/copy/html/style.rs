//! The inline style of a paragraph: its margins, side, first line, line spacing and tab stops, each written only where it is not the default.

use super::super::para::Para;
use super::super::rich::DEFAULT_TAB_INCHES;
use super::super::units::{css_length, points};
use super::Align;
use crate::formatting::settings::{LineSpacing, TabAlign};

/// The `margin` of a box with these margins in inches: `0` when all are.
pub(super) fn margin(top: f64, right: f64, bottom: f64, left: f64) -> String {
    let sides = [top, right, bottom, left].map(css_length);
    if sides.iter().all(|side| side == "0") { "0".to_owned() } else { sides.join(" ") }
}

/// The word of CSS for the side of `paragraph`.
fn side(paragraph: &Para) -> &'static str {
    match paragraph.side() {
        Align::Left => "left",
        Align::Center => "center",
        Align::Right => "right",
        Align::Justify | Align::Distributed => "justify",
    }
}

/// The tab stops of `paragraph`, in the form a word processor reads: a word for a stop that is not to the left, then its place.
fn tab_stops(paragraph: &Para) -> Option<String> {
    let stops: Vec<String> = paragraph
        .tabs
        .iter()
        .filter(|stop| points(stop.position) > 0.0)
        .map(|stop| {
            let word = match stop.align {
                TabAlign::Left => "",
                TabAlign::Center => "center ",
                TabAlign::Right => "right ",
                TabAlign::Decimal => "decimal ",
            };
            format!("{word}{}pt", points(stop.position))
        })
        .collect();
    (!stops.is_empty()).then(|| stops.join(" "))
}

/// Adds what both a paragraph and a list item say of their lines: the side, the line spacing and the tab stops. `indent` is the first line's, where there is one.
pub(super) fn add_lines(style: &mut String, paragraph: &Para, default_tab: f64, indent: Option<f64>) {
    style.push_str(";text-align:");
    style.push_str(side(paragraph));
    if let Some(indent) = indent.filter(|indent| points(*indent) != 0.0) {
        style.push_str(&format!(";text-indent:{}", css_length(indent)));
    }
    match paragraph.own_line() {
        // A share of the size, as CSS multiplies it, to a hundredth.
        Some(LineSpacing::Percent(percent)) => style.push_str(&format!(";line-height:{}", percent.round() / 100.0)),
        Some(LineSpacing::Points(height)) => style.push_str(&format!(";line-height:{}pt", (height * 100.0).round() / 100.0)),
        None => {}
    }
    if let Some(stops) = tab_stops(paragraph) {
        style.push_str(&format!(";tab-stops:{stops}"));
    }
    if paragraph.has_tab() && (default_tab - DEFAULT_TAB_INCHES).abs() > 1.0e-9 {
        style.push_str(&format!(";tab-size:{}", css_length(default_tab)));
    }
}

/// The style of a `p` or `pre` for `paragraph`, `kept` saying that its white space is.
pub(super) fn of_paragraph(paragraph: &Para, default_tab: f64, kept: bool) -> String {
    let (left, right) = paragraph.sides();
    let mut style = format!("margin:{}", margin(paragraph.before, right, paragraph.after, left));
    add_lines(&mut style, paragraph, default_tab, Some(paragraph.indent_first));
    if kept {
        style.push_str(";white-space:pre-wrap");
    }
    style
}
