//! The table of contents: a contents field over the levels 1 to 4 whose stored result is the list of the headings, without page numbers.
//!
//! Page numbers are known only to the program that lays the pages out: it brings the field up to date when its user asks. Nothing in the file asks for it on opening, because
//! that puts a question before the person.

use craft_flow::{FBlock, Fmt, Inline, Para};
use craft_wordmodel::ParaProps;
use diacraft_report::{Outline, Report};

use crate::bookmarks::Bookmarks;
use crate::runs::clean;

/// The deepest heading level the contents list.
const LEVELS: u8 = 4;

/// The contents field: levels 1 to 4, each entry a link, no page numbers for a web view.
const FIELD: &str = "TOC \\o \"1-4\" \\h \\z \\u";

/// The paragraph style of the heading of the contents, and the start of those of the entries.
const HEADING_STYLE: &str = "TOCHeading";
const ENTRY_STYLE: &str = "TOC";

/// The heading of the contents and an entry for each listed heading of level 1 to 4; nothing for a report that asks for none, or has no such heading.
pub(crate) fn blocks(report: &Report, outline: &Outline, bookmarks: &Bookmarks) -> Vec<FBlock> {
    let listed: Vec<_> = outline.entries().iter().filter(|entry| entry.level <= LEVELS).collect();
    if report.without_contents || listed.is_empty() {
        return Vec::new();
    }
    let field = Inline::Field { instr: FIELD.to_owned(), result: String::new(), fmt: Fmt::default(), locked: false };
    let mut blocks = vec![styled(HEADING_STYLE.to_owned(), vec![Inline::Text(clean(&report.contents_title), Fmt::default()), field])];
    for entry in listed {
        let link = bookmarks.name(&entry.anchor).map(|name| format!("#{name}").into());
        let words = clean(&format!("{} {}", entry.number, entry.text));
        let entry_fmt = Fmt { link, ..Fmt::default() };
        blocks.push(styled(format!("{ENTRY_STYLE}{}", entry.level), vec![Inline::Text(words, entry_fmt)]));
    }
    blocks
}

/// Whether `paragraph` is part of the contents, which a section may not end at.
pub(crate) fn is_contents(paragraph: &Para) -> bool {
    let style = paragraph.extra.as_ref().and_then(|props| props.style.as_deref());
    style.is_some_and(|style| style.starts_with(ENTRY_STYLE))
}

fn styled(style: String, inlines: Vec<Inline>) -> FBlock {
    let extra = Some(Box::new(ParaProps { style: Some(style), ..ParaProps::default() }));
    FBlock::Para(Para { inlines, extra, ..Para::default() })
}
