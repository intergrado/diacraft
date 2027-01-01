//! The runs of a block: the shared reader's text with the links that are safe to follow, and with what is held back counted.

use std::sync::Arc;

use craft_flow::{Fmt, Inline};

use super::lines;
use crate::link::Link;
use crate::run::{Run, Style};

/// What was held back of the texts turned into runs so far.
#[derive(Default)]
pub(super) struct Held {
    pub(super) links_dropped: u32,
    pub(super) pictures: u32,
}

impl Held {
    /// The runs of `inlines`, set as `base` at the least.
    pub(super) fn runs(&mut self, inlines: &[Inline], base: Style) -> Vec<Run> {
        let mut runs: Vec<Run> = Vec::new();
        let mut address: Option<&Arc<str>> = None;
        let mut link = None;
        for inline in inlines {
            let (text, format) = match inline {
                Inline::Text(text, format) => (text.as_str(), Some(format)),
                Inline::Image(picture) => (picture.alt.as_str(), None),
                // The name of a place shows nothing.
                _ => continue,
            };
            let next = format.and_then(|format| format.link.as_ref());
            // The words of one link share its address: a link of several runs is judged and counted once.
            if !matches!((address, next), (Some(a), Some(b)) if Arc::ptr_eq(a, b)) {
                link = next.and_then(|next| self.link(next));
                address = next;
            }
            self.pictures = self.pictures.saturating_add(u32::try_from(lines::pictures(text)).unwrap_or(u32::MAX));
            push(&mut runs, &lines::unmarked(text), style(format, base), link.as_ref());
        }
        trim_line_ends(&mut runs, base);
        runs
    }

    /// The link to `address`, or none for one that is not safe to follow, which is counted.
    fn link(&mut self, address: &str) -> Option<Link> {
        let link = Link::address(&lines::unmarked(address));
        if link.is_none() {
            self.links_dropped = self.links_dropped.saturating_add(1);
        }
        link
    }
}

fn style(format: Option<&Fmt>, base: Style) -> Style {
    format.map_or(base, |format| Style {
        bold: format.bold || base.bold,
        italic: format.italic || base.italic,
        strike: format.strike || base.strike,
        code: format.code || base.code,
    })
}

/// Adds `text`, to the last run when that is set alike and goes to the same place.
fn push(runs: &mut Vec<Run>, text: &str, style: Style, link: Option<&Link>) {
    if text.is_empty() {
        return;
    }
    match runs.last_mut() {
        Some(last) if last.style == style && last.link.as_ref() == link => last.text.push_str(text),
        _ => runs.push(Run { text: text.to_owned(), style, link: link.cloned() }),
    }
}

/// Takes off the blanks at the start and before each line break, and the blanks and line breaks at the end. The reader joins the lines of a code block in a list item to the item's text, with the blanks
/// that [`lines::marked`] wrote after them. A code span keeps its blanks.
fn trim_line_ends(runs: &mut Vec<Run>, base: Style) {
    let is_span = |run: &Run| run.style.code && !base.code;
    if let Some(first) = runs.first_mut().filter(|first| !is_span(first) && first.text.starts_with(' ')) {
        first.text = first.text.trim_start_matches(' ').to_owned();
    }
    while let Some(last) = runs.last_mut().filter(|last| !is_span(last)) {
        let kept = last.text.trim_end_matches([' ', '\n']).len();
        last.text.truncate(kept);
        if kept > 0 {
            break;
        }
        runs.pop();
    }
    let mut breaks_after = false;
    for run in runs.iter_mut().rev() {
        if !is_span(run) && (run.text.contains(" \n") || (breaks_after && run.text.ends_with(' '))) {
            let last_line = run.text.matches('\n').count();
            let kept =
                run.text.split('\n').enumerate().map(|(at, line)| if at < last_line || breaks_after { line.trim_end_matches(' ') } else { line });
            run.text = kept.collect::<Vec<_>>().join("\n");
        }
        // A run left with no text stands between its neighbours as if it were not there.
        breaks_after = run.text.starts_with('\n') || (breaks_after && run.text.is_empty());
    }
    runs.retain(|run| !run.text.is_empty());
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/report/src/markdown/runs/tests.rs"]
mod tests;
