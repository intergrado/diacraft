//! What `draw:fit-to-size` does to the words of a shape.

/// What `draw:fit-to-size` does to the words of a shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Fit {
    /// `false`, or a word the standard does not know.
    None,
    /// `shrink-to-fit`: the words break at the area's width.
    Shrink,
    /// `true` and `all`: the words are stretched over the area.
    Stretch,
}

impl Fit {
    /// What the attribute's value says.
    pub(crate) fn of(value: &str) -> Fit {
        match value {
            "shrink-to-fit" => Fit::Shrink,
            "true" | "all" => Fit::Stretch,
            _ => Fit::None,
        }
    }
}
