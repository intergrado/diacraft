//! Which part of a file of the help tree is held to American spelling.
//!
//! A person may type "colour" in the search, so the keywords of a topic and of a tip hold both spellings, and pass.

use std::collections::BTreeSet;

use diacraft_help::{header, host};

use super::{British, of_line};
use crate::pages::docs_check::style::inline;

/// The keys of a topic's header whose value a reader sees.
const HEADER_WORDS: [&str; 5] = ["title", "summary", "description", "seo_title", "h1"];

/// The words of built-in shapes that a topic names, each with the topic: an item of a shape's menu, and fields of its Shape Data. Drawings hold them, so they stay as they are.
const SHAPE_WORDS: [(&str, &str); 3] = [
    ("help/topics/shapes/garden-and-panel-artwork.md", "**Licence**"),
    ("help/topics/shapes/garden-and-panel-artwork.md", "**Licence URL**"),
    ("help/topics/shapes/kubernetes.md", "**Labelled/Unlabelled**"),
];

/// How a file of the help tree is read.
#[derive(Clone, Copy)]
enum Shape {
    /// Markdown under a header.
    Topic,
    /// Markdown.
    Page,
    /// A table, whose column of this place a reader sees.
    Table(usize),
}

/// The British words of the file `path` (from the repository's root) of the help tree, whose text is `text`: none in a file that no reader sees.
pub fn british(path: &str, text: &str, names: &BTreeSet<String>) -> Vec<British> {
    let Some(shape) = shape_of(path) else { return Vec::new() };
    match shape {
        Shape::Topic => {
            // The body starts in the line after the header. A topic with no header is refused by the check of its format.
            let Ok((_, body, first)) = header::read(text, &mut Vec::new()) else { return Vec::new() };
            let body = SHAPE_WORDS.iter().filter(|(topic, _)| *topic == path).fold(body.to_owned(), |body, (_, words)| body.replace(words, ""));
            let mut found = header_words(text, first, names);
            found.extend(markdown(&body, first, names));
            found
        }
        Shape::Page => markdown(text, 1, names),
        Shape::Table(column) => {
            let rows = (1..).zip(text.lines()).filter(|(_, line)| !line.starts_with('#'));
            // `\n` and `\t` are a line break and a tab of the cell.
            let cells = rows.filter_map(|(n, line)| Some((n, line.split('\t').nth(column)?.replace("\\n", " ").replace("\\t", " "))));
            cells.flat_map(|(n, cell)| of_line(n, &cell, names)).collect()
        }
    }
}

/// How the file `path` is read; `None` for a file whose words no reader sees.
fn shape_of(path: &str) -> Option<Shape> {
    let name = path.strip_prefix(host::HELP_TREE)?.strip_prefix('/')?;
    match name {
        _ if name == host::TIPS_FILE => Some(Shape::Table(1)),
        _ if name == host::SECTIONS_FILE => Some(Shape::Table(0)),
        "README.md" => Some(Shape::Page),
        _ if name.strip_prefix(host::TOPICS_DIR).is_some_and(|rest| rest.starts_with('/')) && name.ends_with(".md") => Some(Shape::Topic),
        _ => None,
    }
}

/// The British words of the header, which ends before the line `body`.
fn header_words(text: &str, body: usize, names: &BTreeSet<String>) -> Vec<British> {
    let lines = (1..body).zip(text.lines());
    let values =
        lines.filter_map(|(n, line)| line.split_once(':').filter(|(key, _)| HEADER_WORDS.contains(&key.trim())).map(|(_, value)| (n, value)));
    values.flat_map(|(n, value)| of_line(n, value, names)).collect()
}

/// The British words of Markdown that starts in the line `first`, outside its code, the targets of its links and its anchors.
fn markdown(text: &str, first: usize, names: &BTreeSet<String>) -> Vec<British> {
    let mut found = Vec::new();
    let mut fenced = false;
    for (n, line) in (first..).zip(text.lines()) {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
        } else if !fenced {
            found.extend(of_line(n, &words_of(line), names));
        }
    }
    found
}

/// What a reader sees of a line of Markdown, without its code spans.
fn words_of(line: &str) -> String {
    let line = match line.rsplit_once("{#") {
        Some((heading, anchor)) if anchor.trim_end().ends_with('}') => heading,
        _ => line,
    };
    // The words of a picture are read as those of a link.
    inline::without_code(&line.replace("![", "["))
}
