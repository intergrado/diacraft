//! **The blanks that end a paragraph, in a text that DiaCraft's data carries.** A stretch of blanks between two markers that has a blank before its line end is a paragraph that ends with it, and
//! the break after it is drawn. The indentation of a formatted file starts with the line end; a stretch that starts with a blank and yet is a file's indentation, which draws nothing, is carried as
//! a `CDATA` section, so that it is read back as it stands.

use std::collections::HashSet;

use diacraft_container::xml::Node;
use diacraft_doc::{TextPart, breaks_kept, is_indentation};

/// Whether the characters `chars` of a carried text are blanks that end a paragraph, and the line ends after them.
fn ends_a_paragraph(chars: &str) -> bool {
    chars.starts_with([' ', '\t']) && is_indentation(chars)
}

/// The characters of a part as a carried text has them.
pub(super) fn node_of(chars: &str) -> Node {
    if ends_a_paragraph(chars) { Node::CData(chars.to_owned()) } else { Node::Text(chars.to_owned()) }
}

/// The parts read of the nodes `nodes` of a carried text, one for each, with the break after such blanks drawn.
pub(super) fn drawn(parts: Vec<TextPart>, nodes: &[Node]) -> Vec<TextPart> {
    let ends: HashSet<&str> = nodes
        .iter()
        .filter_map(|node| if let Node::Text(chars) = node { Some(chars.as_str()) } else { None })
        .filter(|chars| ends_a_paragraph(chars))
        .collect();
    if ends.is_empty() { parts } else { breaks_kept(parts, |stretch| !ends.contains(stretch)) }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/payload/blank_ends/tests.rs"]
mod tests;
