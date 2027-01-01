//! The line under or through the letters, as the Text dialog's Underline and Strikethrough lists offer it.

use diacraft_i18n::tl;
use serde_json::{Map, Value, json};

use crate::features::format::Mix;

/// One of the three things an underline or a strikethrough can be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TextLine {
    None,
    Single,
    Double,
}

impl TextLine {
    pub(super) const ALL: [TextLine; 3] = [TextLine::None, TextLine::Single, TextLine::Double];

    /// What the text has when the single flag and the double flag read `single` and `double`: the double line wins where both are on.
    pub(super) fn of(single: bool, double: bool) -> TextLine {
        match (single, double) {
            (_, true) => TextLine::Double,
            (true, false) => TextLine::Single,
            (false, false) => TextLine::None,
        }
    }

    /// The line the selection agrees on; `None` where it differs, or where nothing is read.
    pub(super) fn agreed(mix: Mix<(bool, bool)>) -> Option<TextLine> {
        match mix {
            Mix::One((single, double)) => Some(TextLine::of(single, double)),
            Mix::Nothing | Mix::Mixed => None,
        }
    }

    pub(super) fn caption(self) -> &'static str {
        match self {
            TextLine::None => tl!("(none)"),
            TextLine::Single => tl!("Single"),
            TextLine::Double => tl!("Double"),
        }
    }

    /// The word of the list's item, for its element name.
    pub(super) fn word(self) -> &'static str {
        match self {
            TextLine::None => "none",
            TextLine::Single => "single",
            TextLine::Double => "double",
        }
    }

    /// Puts into `p` the parameters that make this line, where `single` and `double` are the two keys of `text.format`: a kind set
    /// takes the other away, and no line says both are off.
    pub(super) fn write(self, single: &str, double: &str, p: &mut Map<String, Value>) {
        let keys: &[(&str, bool)] = match self {
            TextLine::None => &[(single, false), (double, false)],
            TextLine::Single => &[(single, true)],
            TextLine::Double => &[(double, true)],
        };
        for (key, on) in keys {
            p.insert((*key).to_owned(), json!(on));
        }
    }
}
