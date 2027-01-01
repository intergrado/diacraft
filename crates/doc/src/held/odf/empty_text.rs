//! The record that a shape's kept empty paragraph says the rows of its text (the Text group).
//!
//! A shape with only one empty paragraph has no text. What the paragraph's style and its list set is row 0 of `Paragraph` and of `Character`, and the paragraph itself is kept as markup. The
//! record is a held value of the Text group with no attribute and no node: its stamp, over the two sections, tells whether the rows are still what the paragraph says.

use super::{Held, HeldGroup};
use crate::held::stamp::{Stamp, stamp_sections};
use crate::parts::shape::Shape;
use crate::sheet::Sheet;
use crate::sheet::raw::{Passthrough, RawAttrs};

/// The sections whose rows an empty paragraph says.
pub const EMPTY_TEXT_SECTIONS: [&str; 2] = ["Character", "Paragraph"];

/// The stamp of the rows of `sheet` that an empty paragraph says.
pub fn empty_text_stamp(sheet: &Sheet) -> Stamp {
    stamp_sections(sheet, &EMPTY_TEXT_SECTIONS)
}

/// The record that the rows stamped `stamp` are what the empty paragraph of the shape says.
pub fn empty_text_record(stamp: Stamp) -> Held {
    Held { group: HeldGroup::Text, stamp: Some(stamp), attrs: RawAttrs::new(), kept: Passthrough::new() }
}

/// Whether `held` is such a record: every other value of the Text group has an attribute or a node.
pub fn is_empty_text_record(held: &Held) -> bool {
    held.group == HeldGroup::Text && held.stamp.is_some() && held.attrs.is_empty() && held.kept.is_empty()
}

/// Whether the rows of `shape`, which has no text, are what its kept empty paragraph says: `None` for a shape that has a text, or holds no record.
pub fn empty_text_as_read(shape: &Shape) -> Option<bool> {
    if shape.text.is_some() {
        return None;
    }
    let record = shape.ext.get()?.odf.held.iter().find(|held| is_empty_text_record(held))?;
    Some(record.stamp == Some(empty_text_stamp(&shape.sheet)))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/doc/src/held/odf/empty_text/tests.rs"]
mod tests;
