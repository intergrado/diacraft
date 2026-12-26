//! A line of Compare Drawings in the window's language. The engine's answer keeps its English for programs; the window looks the words up from the parts the answer names.

use diacraft_i18n::{context_text, filled, nc_, tl};

/// The words of the engine's kinds of change in lower case, as a line holds them where it names no cell: the heads a line can have.
pub(super) const HEADS: [&str; 38] = [
    nc_!("compare.item", "page added"),
    nc_!("compare.item", "page removed"),
    nc_!("compare.item", "page renamed"),
    nc_!("compare.item", "page order"),
    nc_!("compare.item", "page setup"),
    nc_!("compare.item", "shape added"),
    nc_!("compare.item", "shape removed"),
    nc_!("compare.item", "moved"),
    nc_!("compare.item", "resized"),
    nc_!("compare.item", "rotated"),
    nc_!("compare.item", "flipped"),
    nc_!("compare.item", "text"),
    nc_!("compare.item", "text format"),
    nc_!("compare.item", "format"),
    nc_!("compare.item", "geometry"),
    nc_!("compare.item", "shape data"),
    nc_!("compare.item", "user cells"),
    nc_!("compare.item", "connections"),
    nc_!("compare.item", "hyperlinks"),
    nc_!("compare.item", "layers"),
    nc_!("compare.item", "master"),
    nc_!("compare.item", "order"),
    nc_!("compare.item", "protection"),
    nc_!("compare.item", "comments"),
    nc_!("compare.item", "other"),
    nc_!("compare.item", "masters"),
    nc_!("compare.item", "styles"),
    nc_!("compare.item", "layer list"),
    nc_!("compare.item", "document properties"),
    nc_!("compare.item", "macro project"),
    nc_!("compare.item", "pictures"),
    nc_!("compare.item", "formula"),
    nc_!("compare.item", "position added"),
    nc_!("compare.item", "position removed"),
    nc_!("compare.item", "name"),
    nc_!("compare.item", "title"),
    nc_!("compare.item", "reports to"),
    nc_!("compare.item", "position type"),
];

/// The line `words` of a change, whose `item`, `was` and `now` the answer names too, in the window's language.
pub(super) fn line(words: &str, item: Option<&str>, was: Option<&str>, now: Option<&str>) -> String {
    let Some((subject, tail)) = words.split_once(" \u{b7} ") else { return words.to_owned() };
    let head = match item.filter(|item| !item.is_empty()) {
        Some(item) => item,
        None => {
            let kind = tail.split_once(": ").map_or(tail, |(kind, _)| kind);
            HEADS.iter().find(|head| **head == kind).map_or(kind, |head| context_text("compare.item", head))
        }
    };
    let said = match (was, now) {
        // i18n: A change of Compare Drawings. {head}: the cell or the kind of change; {was} and {now}: the value before and after.
        (Some(was), Some(now)) => filled(tl!("{head}: was {was}, now {now}"), &[("head", head), ("was", was), ("now", now)]),
        // i18n: A change of Compare Drawings: something that was taken out. {head}: the cell or the kind of change.
        (Some(was), None) => filled(tl!("{head}: removed, was {was}"), &[("head", head), ("was", was)]),
        // i18n: A change of Compare Drawings: something that was added. {head}: the cell or the kind of change.
        (None, Some(now)) => filled(tl!("{head}: added, now {now}"), &[("head", head), ("now", now)]),
        (None, None) => head.to_owned(),
    };
    format!("{subject} \u{b7} {said}")
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/features/compare/said/tests.rs"]
mod tests;
