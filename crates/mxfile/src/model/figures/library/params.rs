//! The settings of a library shape that the reader does not read (`dx`, `indent`, `mainText`), kept beside it for a save in [`PARAMS_ROW`] (M-KEEP of
//!): which keys and which values may stand there.
//!
//! **One check for both ways**: the style of a file that is opened, and the text of a drawing's row that is saved, which anyone may have written.

use super::kept::{as_read, is_kept_value, keys_kept_of};
use super::{ARROW_KEYS, BLOCK_ARROWS, KUBERNETES_ICON, LABEL_KEY, is_arrow_value};
use crate::read::decode::keep_char;
use crate::style::Key;

/// The `User` row of a library shape that keeps settings the reader does not read: `key=value`, joined by `;`. A `static`, as [`ARROW_VALUES_ROW`](super::ARROW_VALUES_ROW) is.
pub static PARAMS_ROW: &str = "drawio_params";

/// The names of draw.io's library shapes begin so.
const LIBRARIES: &str = "mxgraph.";

/// The most settings a shape keeps.
const MOST_KEYS: usize = 40;

/// The most bytes of the row's text.
const MOST_BYTES: usize = 2_000;

/// The most letters, digits and `_` of a key.
const MOST_KEY_BYTES: usize = 40;

/// The most characters of a value.
const MOST_VALUE_CHARS: usize = 200;

/// The keys whose value is an address that draw.io opens or fetches, which are never kept: a drawing that anyone may have written must not put one into a file. The reader reads the others
/// that name something (`image`, `shape`, an icon's key). An address in any other setting (`mainText`) is words that draw.io shows.
const NEVER: [&str; 3] = ["link", "fontSource", "indicatorImage"];

/// The keys that the reader reads for outlines of its own alone (M-GEO), which a library shape has none of: there they are settings as any other.
const OF_OUTLINES: [Key; 8] = [Key::Size, Key::FixedSize, Key::Margin, Key::StartSize, Key::Left, Key::Right, Key::Top, Key::Bottom];

/// The settings of a library shape that pass the check, each key once with its last value, in the order they were met.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Params<'a> {
    kept: Vec<(&'a str, &'a str)>,
    /// The bytes of the row's text, a `;` after each pair.
    bytes: usize,
    lost: bool,
}

impl<'a> Params<'a> {
    /// The settings among `pairs`, the keys and values of the style of a shape named `shape`. None for a shape of no library. With `marks` the shape's fill is one of marks, whose keys
    /// stand in a row of their own.
    pub(crate) fn of(shape: &str, pairs: impl Iterator<Item = (&'a str, &'a str)>, marks: bool) -> Params<'a> {
        let mut params = Params::default();
        if !is_library_shape(shape) {
            return params;
        }
        for (key, value) in pairs {
            if is_taken(shape, key, value, marks) {
                params.remove(key);
            } else if may_be_kept(key, value) {
                params.set(key, value);
            } else {
                params.remove(key);
                params.lost = true;
            }
        }
        params
    }

    /// The keys and values, in order.
    pub fn iter(&self) -> impl Iterator<Item = (&'a str, &'a str)> + '_ {
        self.kept.iter().copied()
    }

    /// Whether there is no setting.
    pub fn is_empty(&self) -> bool {
        self.kept.is_empty()
    }

    /// Whether some setting did not pass: a key or a value that may not stand in the row, or one past the most a shape keeps.
    pub(crate) fn has_lost(&self) -> bool {
        self.lost
    }

    /// The text of the row; `None` for no setting.
    pub(crate) fn text(&self) -> Option<String> {
        let pairs: Vec<String> = self.kept.iter().map(|(key, value)| format!("{key}={value}")).collect();
        (!pairs.is_empty()).then(|| pairs.join(";"))
    }

    fn set(&mut self, key: &'a str, value: &'a str) {
        let place = self.kept.iter().position(|(held, _)| *held == key);
        if place.is_some() {
            self.remove(key);
        }
        let bytes = self.bytes.saturating_add(bytes_of(key, value));
        // The last pair has no `;` after it.
        if self.kept.len() >= MOST_KEYS || bytes > MOST_BYTES + 1 {
            self.lost = true;
            return;
        }
        self.bytes = bytes;
        self.kept.insert(place.unwrap_or(self.kept.len()), (key, value));
    }

    fn remove(&mut self, key: &str) {
        if let Some(at) = self.kept.iter().position(|(held, _)| *held == key) {
            let (key, value) = self.kept.remove(at);
            self.bytes = self.bytes.saturating_sub(bytes_of(key, value));
        }
    }
}

/// The settings that a save may write of `kept`, the text of a [`PARAMS_ROW`] of a shape named `shape`: each is checked as the open checks it, and of a text longer than the row's most
/// only the pairs within that are looked at.
pub fn params_of<'k>(shape: &str, kept: &'k str) -> Params<'k> {
    Params::of(shape, within(kept).split(';').filter_map(|pair| pair.split_once('=')), false)
}

/// Whether `name` is the name of a shape of one of draw.io's libraries.
pub(crate) fn is_library_shape(name: &str) -> bool {
    name.starts_with(LIBRARIES)
}

/// What the pair of `key` and `value` adds to the row's text, with a `;` after it.
fn bytes_of(key: &str, value: &str) -> usize {
    key.len().saturating_add(value.len()).saturating_add(2)
}

/// The whole pairs of `kept` within the row's most bytes.
fn within(kept: &str) -> &str {
    if kept.len() <= MOST_BYTES {
        return kept;
    }
    let end = (0..=MOST_BYTES).rev().find(|at| kept.is_char_boundary(*at)).unwrap_or(0);
    kept.get(..end).and_then(|cut| cut.rsplit_once(';')).map_or("", |(whole, _)| whole)
}

/// Whether the style's `key` with this `value` stands in the drawing already: a key the reader reads into the cells, or one that another row of the shape named `shape` keeps.
fn is_taken(shape: &str, key: &str, value: &str, marks: bool) -> bool {
    if let Some(read) = Key::from_name(key) {
        // The keys of a fill of marks are read where the fill is one, and elsewhere are settings as any other.
        if read.of_fill_marks() {
            return marks;
        }
        // A pen's key is read on a flowchart stencil, so a save writes the stroke's color as the fill and not the key.
        if read == Key::LineShape {
            return read.read_by(shape);
        }
        // A key that the reader reads on some shapes alone is a setting as any other on a library shape.
        if read.shapes().is_none() {
            return !OF_OUTLINES.contains(&read);
        }
    }
    shape == KUBERNETES_ICON && key == LABEL_KEY
        || shape.starts_with(BLOCK_ARROWS) && ARROW_KEYS.contains(&key) && is_arrow_value(key, value)
        || keys_kept_of(shape).any(|kept| kept == key) && is_kept_value(key, as_read(key, value))
}

/// Whether a setting `key` with this `value` may stand in the row and in a style. Neither can end its pair, or hold markup.
fn may_be_kept(key: &str, value: &str) -> bool {
    let word = !key.is_empty() && key.len() <= MOST_KEY_BYTES && key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
    if !word || key.starts_with(|first: char| first.is_ascii_digit()) || NEVER.contains(&key) {
        return false;
    }
    // A character has four bytes at the most, so a long value is left before it is counted.
    !value.is_empty()
        && value.len() <= MOST_VALUE_CHARS * 4
        && value.chars().count() <= MOST_VALUE_CHARS
        && value.chars().all(|c| keep_char(c) && !c.is_control() && !matches!(c, ';' | '=' | '<' | '>' | '"' | '&'))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/mxfile/src/model/figures/library/params/tests.rs"]
mod tests;
