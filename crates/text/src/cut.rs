//! Cutting a text to a number of characters at a boundary a person sees.

use unicode_segmentation::UnicodeSegmentation;

/// The longest start of `text` that holds at most `max` scalar values and no half of a grapheme cluster.
pub fn cut_to(text: &str, max: usize) -> &str {
    let (mut held, mut end) = (0usize, 0usize);
    for (at, cluster) in text.grapheme_indices(true) {
        held = held.saturating_add(cluster.chars().count());
        if held > max {
            break;
        }
        end = at.saturating_add(cluster.len());
    }
    text.get(..end).unwrap_or_default()
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/text/src/cut/tests.rs"]
mod tests;
