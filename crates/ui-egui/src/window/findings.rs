//! What the window could not draw or read as the file says, in plain words.
//!
//! The renderer counts what it left out or drew by a stand-in, by kind ([`diacraft_render::Skipped`]), and `file.open` reports what
//! was odd in the file. The window says so in one place: a small mark in the status bar that opens a list (`status_bar.rs`). Nothing
//! here is a dialog and nothing says a class name: each kind has a sentence, with the count in it.
//!
//! Two lists make the whole: what is **not shown** (a picture the renderer cannot yet draw, a shape cut for time) and what is
//! **drawn approximately** (an arrowhead at a size DiaCraft had to estimate, a gradient the rasteriser steps). A guide is an editing aid that a
//! drawing does not show, so it is no gap and is not listed.

mod words;

use diacraft_engine::shown;
use diacraft_i18n::{reason, tl, tn};
use diacraft_render::{SkipKind, Skipped};
use diacraft_sort::SharedSort as _;
use words::describe;

/// The most characters of a note a line holds.
const LINE_CHARS: usize = 200;

/// The most characters of an example a line holds.
const DETAIL_CHARS: usize = 160;

/// Where a finding belongs in the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    /// Left out, or shown as a box in the place of the real thing.
    NotShown,
    /// Drawn, by a rule that is not quite the picture's own.
    Approximate,
    /// Said by the reader of the file.
    Reading,
}

/// One line of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub group: Group,
    /// The sentence, with its count.
    pub text: String,
    /// An example, for a tooltip: the first one the renderer met.
    pub detail: Option<String>,
}

impl Group {
    /// The heading of the group in the list.
    pub fn heading(self) -> &'static str {
        match self {
            Group::NotShown => tl!("Not shown"),
            Group::Approximate => tl!("Drawn approximately"),
            Group::Reading => tl!("When the file was read"),
        }
    }
}

/// The lines for what a picture of a page left out, not shown first.
pub(crate) fn from_render(skipped: &[Skipped]) -> Vec<Finding> {
    let mut lines: Vec<Finding> = skipped
        .iter()
        .filter_map(|s| {
            let (group, text) = describe(s.kind, s.count)?;
            // The fonts a stand-in drew are in the line itself: a person reads which font is missing and what the text is drawn in without a tooltip.
            if s.kind == SkipKind::FaceStandIn && !s.first.is_empty() {
                return Some(Finding { group, text: shown(&format!("{text}: {}", s.first), LINE_CHARS), detail: None });
            }
            // i18n: A tip over a line of the list of findings. {example}: the first one met, in the renderer's words.
            let detail = (!s.first.is_empty()).then(|| tl!("For example: {example}").replace("{example}", &shown(&reason(&s.first), DETAIL_CHARS)));
            Some(Finding { group, text, detail })
        })
        .collect();
    lines.shared_sort_by_key(|f| f.group == Group::Approximate);
    lines
}

/// Takes `sentence` out of the reader's notes once it is no longer true (a stencil of the drawing has been opened after all): where it is a note of its own, the note goes and
/// `total` counts one fewer; where a note joins it to others with "; " (a drawing's list of stencils), it is taken out of that note.
pub(crate) fn forget_sentence(warnings: &mut Vec<String>, total: &mut u64, sentence: &str) {
    if sentence.is_empty() {
        return;
    }
    let (first, later) = (format!("{sentence}; "), format!("; {sentence}"));
    for warning in warnings.iter_mut() {
        if warning == sentence {
            warning.clear();
        } else if let Some(rest) = warning.strip_prefix(&first) {
            *warning = rest.to_owned();
        } else if warning.contains(&later) {
            *warning = warning.replacen(&later, "", 1);
        }
    }
    let before = warnings.len();
    warnings.retain(|warning| !warning.is_empty());
    *total = total.saturating_sub((before - warnings.len()) as u64);
}

/// The lines for what the reader of a file said: its first notes in its words, then how many more there were.
pub(crate) fn from_reading(warnings: &[String], total: u64) -> Vec<Finding> {
    let mut lines: Vec<Finding> =
        warnings.iter().map(|w| Finding { group: Group::Reading, text: shown(&reason(w), LINE_CHARS), detail: None }).collect();
    let more = total.saturating_sub(warnings.len() as u64);
    if more > 0 {
        let text = tn!(more, "and {n} more note", "and {n} more notes");
        lines.push(Finding { group: Group::Reading, text, detail: None });
    }
    lines
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/window/findings/tests.rs"]
mod tests;
