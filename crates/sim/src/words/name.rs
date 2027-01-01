//! Names as they stand in a sentence.

use crate::limits::MAX_WORDS_NAME_CHARS;
use crate::model::Node;

/// The name of an element, if a person gave it one.
pub(crate) fn named(node: &Node) -> Option<String> {
    short(&node.name)
}

/// An element inside a sentence: its name, or its kind when it has none ("an activity without a name").
pub(crate) fn element(node: &Node) -> String {
    named(node).unwrap_or_else(|| format!("{} without a name", node.kind.words()))
}

/// An element as the first word of a sentence: its name as a person wrote it, or its kind with a capital letter.
pub(crate) fn element_first(node: &Node) -> String {
    named(node).unwrap_or_else(|| {
        let words = node.kind.words();
        let rest = words.strip_prefix('a').unwrap_or(words);
        format!("A{rest} without a name")
    })
}

/// A resource inside a sentence, by its name if it has one.
pub(crate) fn resource(name: &str) -> String {
    short(name).unwrap_or_else(|| "a resource without a name".to_owned())
}

/// A process inside a sentence, by its name if it has one. What stands in no pool often has none.
pub(crate) fn process(name: &str) -> String {
    short(name).unwrap_or_else(|| "the process".to_owned())
}

/// `name` in one line and at most [`MAX_WORDS_NAME_CHARS`] long, its last character then an ellipsis. `None` when nothing of it can be seen.
fn short(name: &str) -> Option<String> {
    let mut line = String::new();
    let mut length = 0_usize;
    for word in name.split(|c: char| c.is_whitespace() || c.is_control()).filter(|word| !word.is_empty()) {
        let gap = usize::from(length > 0);
        if length + gap + word.chars().count() > MAX_WORDS_NAME_CHARS {
            let room = MAX_WORDS_NAME_CHARS.saturating_sub(length + gap + 1);
            if gap > 0 && room > 0 {
                line.push(' ');
            }
            line.extend(word.chars().take(room));
            line.push('…');
            return Some(line);
        }
        if gap > 0 {
            line.push(' ');
        }
        line.push_str(word);
        length += gap + word.chars().count();
    }
    (length > 0).then_some(line)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sim/src/words/name/tests.rs"]
mod tests;
