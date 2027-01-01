//! The marks of a legend's entries.

const SWATCH_ITEM: &str = "data-legend.color-by-value-item";
const ICON_ITEM: &str = "data-legend.icon-item";

/// What the mark of an entry is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Mark {
    /// A square of this colour (`#rrggbb` or a colour of the theme).
    Swatch(String),
    Icon,
    /// A sample of a data bar: a swatch under a role of its own.
    Bar,
}

impl Mark {
    pub(super) fn master(&self) -> &'static str {
        match self {
            Mark::Swatch(_) | Mark::Bar => SWATCH_ITEM,
            Mark::Icon => ICON_ITEM,
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/data_graphic/legend/mark/tests.rs"]
mod tests;
