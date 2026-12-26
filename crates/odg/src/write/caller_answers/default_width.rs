//! Whether the default style of a drawing says how wide a line is.

use diacraft_doc::{Document, RawNode, local_name};

/// Whether the default graphic style of the file `doc` was read from states a line width. A line that takes its width from no style is as wide as the program that draws it likes.
pub fn default_line_width_is_said(doc: &Document) -> bool {
    let styles = doc.ext.get().map(|ext| ext.odf.styles.as_slice()).unwrap_or_default();
    let defaults = styles.iter().filter(|kept| &*kept.family == "common:graphic" && local_name(&kept.element.name) == "default-style");
    let mut properties = defaults.flat_map(|kept| &kept.element.children).filter_map(|child| match child {
        RawNode::Element(properties) => Some(properties),
        _ => None,
    });
    properties.any(|properties| properties.attrs.iter().any(|(name, _)| local_name(name) == "stroke-width"))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/caller_answers/default_width/tests.rs"]
mod tests;
