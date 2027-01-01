//! The `ValidationProperties` element of a validation part: when the drawing was last checked, and whether ignored issues show.

use std::sync::Arc;

/// `ValidationProperties`: the time of the last check and whether ignored issues show. A part whose element has an attribute or an element beside these two is not read into the model.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Properties {
    /// `LastValidated`, as the file gave it (an optional attribute: 85 of 91 sample files omit it). Written by DiaCraft as `2031-03-07T20:05:09`: the UTC time, to the second, with no zone.
    pub last_validated: Option<Arc<str>>,
    /// `ShowIgnored`; `None` is the attribute left out, and ignored issues do not show. A `.vsdx` part that has the element is written with the attribute always.
    pub show_ignored: Option<bool>,
}

impl Properties {
    /// `LastValidated` with no zone: a `Z` at its end is taken off. The time is the same either way, and a `.vsdx` is written with none.
    pub fn last_validated_unzoned(&self) -> Option<&str> {
        self.last_validated.as_deref().map(|time| time.strip_suffix('Z').unwrap_or(time))
    }

    /// Whether a `.vsdx` part says the same of both: a `ShowIgnored` left out is 0, and a time with a `Z` is the time without it.
    pub fn says_the_same(&self, other: &Properties) -> bool {
        self.show_ignored.unwrap_or(false) == other.show_ignored.unwrap_or(false) && self.last_validated_unzoned() == other.last_validated_unzoned()
    }
}
