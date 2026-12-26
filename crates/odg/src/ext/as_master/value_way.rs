//! What a shape's copy of a master's cell has as its value.

use super::value_text;

/// What a shape's copy of a master's cell has as its value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ValueWay {
    /// The value the master's cell has.
    Masters,
    /// No value.
    Missing,
    /// A value of its own, by its text, which is not empty.
    Own(String),
}

impl ValueWay {
    /// Writes the value at the end of `out`. `None` for an empty text, which would read as the master's value.
    pub(super) fn write(&self, out: &mut String) -> Option<()> {
        match self {
            ValueWay::Masters => {}
            ValueWay::Missing => out.push_str(value_text::NO_VALUE),
            ValueWay::Own(text) if text.is_empty() => return None,
            ValueWay::Own(text) => value_text::push(out, text),
        }
        Some(())
    }

    /// The value a piece of a list says, or `None` for a piece that says none.
    pub(super) fn parse(text: &str) -> Option<ValueWay> {
        match text {
            "" => Some(ValueWay::Masters),
            value_text::NO_VALUE => Some(ValueWay::Missing),
            _ => value_text::read(text).map(ValueWay::Own),
        }
    }
}
