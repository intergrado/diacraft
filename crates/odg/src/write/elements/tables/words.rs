//! Whether a paragraph or a list under a span holds words, and so is drawn with the cell that covers it, from the bytes of the part. The read asks the same of its tree
//! ([`content::holds_words`](crate::read::elements::table::content::holds_words)), and the two have to agree: a save changes the paragraphs that were drawn.

use crate::package::unescape;
use crate::read::elements::table::content::MOST_DEPTH;

/// Whether `unit`, the bytes of a paragraph or a list from before its start tag to its end, holds a character that is no white space, or a mark that stands for one.
pub(super) fn holds_words(unit: &[u8]) -> bool {
    let Ok(mut rest) = std::str::from_utf8(unit) else { return false };
    // How many elements are open, the unit's own among them.
    let mut depth = 0_usize;
    while let Some((before, tag)) = rest.split_once('<') {
        let is_looked_at = (1..=MOST_DEPTH.saturating_add(1)).contains(&depth);
        if is_looked_at && !unescape(before.as_bytes()).trim().is_empty() {
            return true;
        }
        if let Some(comment) = tag.strip_prefix("!--") {
            rest = after(comment, "-->");
        } else if let Some(data) = tag.strip_prefix("![CDATA[") {
            let (words, tail) = data.split_once("]]>").unwrap_or((data, ""));
            if is_looked_at && !words.trim().is_empty() {
                return true;
            }
            rest = tail;
        } else if tag.starts_with('?') {
            rest = after(tag, "?>");
        } else {
            let (inside, tail) = split_tag(tag);
            if inside.starts_with('/') {
                depth = depth.saturating_sub(1);
            } else {
                let name = inside.split(|c: char| c.is_ascii_whitespace() || c == '/').next().unwrap_or_default();
                if is_looked_at && matches!(name.rsplit(':').next(), Some("s" | "tab" | "line-break")) {
                    return true;
                }
                if !inside.ends_with('/') {
                    depth = depth.saturating_add(1);
                }
            }
            rest = tail;
        }
    }
    false
}

/// What stands after the first `end` of `text`.
fn after<'t>(text: &'t str, end: &str) -> &'t str {
    text.split_once(end).map_or("", |(_, tail)| tail)
}

/// The inside of the tag at the start of `text`, which is after its `<`, and what follows its `>`: the first one outside the quotes of a value.
fn split_tag(text: &str) -> (&str, &str) {
    let mut quote = None;
    let end = text.find(|c: char| match quote {
        Some(open) => {
            if c == open {
                quote = None;
            }
            false
        }
        None => {
            if matches!(c, '"' | '\'') {
                quote = Some(c);
            }
            c == '>'
        }
    });
    end.and_then(|end| Some((text.get(..end)?, text.get(end.saturating_add(1)..)?))).unwrap_or((text, ""))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/elements/tables/words/tests.rs"]
mod tests;
