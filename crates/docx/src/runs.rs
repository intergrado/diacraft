//! The runs of a report as the spans of the flow: their styles, their links and the characters a document takes.

use craft_flow::{Fmt, Inline};
use craft_wordmodel::Rgb;
use diacraft_report::{Run, Target};

use crate::bookmarks::Bookmarks;

/// The colour of a link, which is underlined too, so that its colour is not the only sign.
const LINK: Rgb = Rgb(0x0b, 0x57, 0xd0);

/// What a place adds to the style of its runs: bold, and a size in points.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Look {
    pub(crate) bold: bool,
    pub(crate) size: Option<f32>,
}

/// The spans of `runs`, each with its own style and what `look` adds. A run whose link names no heading keeps its words and no link.
pub(crate) fn inlines(runs: &[Run], look: Look, bookmarks: &Bookmarks) -> Vec<Inline> {
    runs.iter()
        .filter(|run| !run.text.is_empty())
        .map(|run| {
            let link = run.link.as_ref().and_then(|link| match link.target() {
                Target::Address(address) => Some(address.to_owned()),
                Target::Anchor(anchor) => bookmarks.name(anchor).map(|name| format!("#{name}")),
            });
            let fmt = Fmt {
                bold: run.style.bold || look.bold,
                italic: run.style.italic,
                strike: run.style.strike,
                code: run.style.code,
                underline: link.is_some(),
                color: link.is_some().then_some(LINK),
                size: look.size,
                link: link.map(Into::into),
                ..Fmt::default()
            };
            Inline::Text(clean(&run.text), fmt)
        })
        .collect()
}

/// `text` as a document takes it: one line feed for each line end, and no control character but it and the tab. A form feed or a shift out would be a page or column break.
pub(crate) fn clean(text: &str) -> String {
    let lines = text.replace("\r\n", "\n").replace('\r', "\n");
    lines.chars().filter(|c| matches!(c, '\n' | '\t') || !c.is_control()).collect()
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/docx/src/runs/tests.rs"]
mod tests;
