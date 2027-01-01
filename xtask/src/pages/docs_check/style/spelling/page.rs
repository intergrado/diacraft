//! Which part of a page of the website is held to American spelling.
//!
//! The pages written by hand are. A page of Help is made from its topic, which [`super::help`] holds, and a page in another language has no English words.

use std::collections::BTreeSet;

use roxmltree::{Document, Node, ParsingOptions};

use super::{British, of_line};
use crate::pages::help::site::MARK;

/// The elements whose text is code, a name that stays as it is, or the words of a person.
const AS_WRITTEN: [&str; 11] = ["blockquote", "cite", "code", "kbd", "pre", "q", "samp", "script", "style", "svg", "var"];
/// The attributes a reader hears or sees.
const ATTRIBUTES: [&str; 3] = ["alt", "aria-label", "title"];
/// The `<meta>` elements whose `content` a reader of a search result or of a card sees.
const METAS: [&str; 7] = ["description", "og:title", "og:description", "og:image:alt", "twitter:title", "twitter:description", "twitter:image:alt"];

/// The British words of the page whose text is `source`: none in a page that Help makes and in a page of another language.
pub fn british(source: &str, names: &BTreeSet<String>) -> Result<Vec<British>, String> {
    if source.contains(MARK) {
        return Ok(Vec::new());
    }
    let options = ParsingOptions { allow_dtd: true, ..ParsingOptions::default() };
    let doc = Document::parse_with_options(source, options).map_err(|e| e.to_string())?;
    let root = doc.root_element();
    if root.attribute("lang").is_some_and(|lang| lang != "en") {
        return Ok(Vec::new());
    }
    // An id that is shown as text, such as that of a row of a table, stays as it is. An id of one word is a word too.
    let ids = root.descendants().filter_map(|node| node.attribute("id")).filter(|id| id.contains('-') && super::holds_british(id));
    let pass: BTreeSet<String> = names.iter().cloned().chain(ids.map(str::to_owned)).collect();
    let mut found = Vec::new();
    let mut left = vec![root];
    while let Some(node) = left.pop() {
        if node.is_text() {
            read(&doc, node.range(), &pass, &mut found);
        } else if node.is_element() {
            for attribute in node.attributes().filter(|attribute| is_read(node, attribute.name())) {
                read(&doc, attribute.range_value(), &pass, &mut found);
            }
            if !AS_WRITTEN.contains(&node.tag_name().name()) && node.attribute("translate") != Some("no") {
                left.extend(node.children().rev());
            }
        }
    }
    found.sort_by_key(|british| british.line);
    Ok(found)
}

/// Whether a reader sees or hears the value of the attribute `name` of `node`.
fn is_read(node: Node<'_, '_>, name: &str) -> bool {
    let key = || node.attribute("name").or_else(|| node.attribute("property")).unwrap_or_default();
    ATTRIBUTES.contains(&name) || (name == "content" && node.has_tag_name("meta") && METAS.contains(&key()))
}

/// Adds the British words of a part of the page, each with its line.
fn read(doc: &Document<'_>, range: std::ops::Range<usize>, names: &BTreeSet<String>, found: &mut Vec<British>) {
    let first = doc.text_pos_at(range.start).row as usize;
    let text = doc.input_text().get(range).unwrap_or_default();
    for (line, words) in (first..).zip(text.lines()) {
        found.extend(of_line(line, words, names));
    }
}
