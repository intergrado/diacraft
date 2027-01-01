//! The ids of a written flowchart.

/// Most characters of an id.
const MAX_CHARS: usize = 64;

/// The words that are no id, in lower case.
const WORDS: [&str; 25] = [
    "accdescr",
    "acctitle",
    "br",
    "bt",
    "call",
    "class",
    "classdef",
    "click",
    "default",
    "direction",
    "end",
    "flowchart",
    "graph",
    "href",
    "interpolate",
    "linkstyle",
    "lr",
    "mermaid",
    "rl",
    "style",
    "subgraph",
    "swimlane",
    "tb",
    "td",
    "v",
];

/// Whether a shape's name can be its id: 1 to 64 ASCII letters, digits and `_` after a letter, not `n` with only digits after it, no word of the syntax in any case, and without `style` and
/// `classDef`, which a reader of a text takes for a statement.
pub fn is_plain_id(id: &str) -> bool {
    has_form(id) && !is_numbered(id)
}

/// Whether `id` can be written: a plain id, or `n` and the number of a shape.
pub(super) fn has_form(id: &str) -> bool {
    id.len() <= MAX_CHARS
        && id.starts_with(|c: char| c.is_ascii_alphabetic())
        && id.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        && !WORDS.contains(&id.to_ascii_lowercase().as_str())
        && !id.contains("style")
        && !id.contains("classDef")
}

fn is_numbered(id: &str) -> bool {
    id.strip_prefix('n').is_some_and(|digits| !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit()))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/mermaid/src/write/ids/tests.rs"]
mod tests;
