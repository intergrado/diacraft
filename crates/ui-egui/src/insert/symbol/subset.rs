//! What the grid of the Symbol dialog shows: one of the sets, or a Unicode block.

use diacraft_fonts::BLOCKS;
use diacraft_i18n::context_text;

use super::SETS;

/// A set of the dialog, or a Unicode block.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Subset {
    /// The set at this index of [`SETS`].
    Set(usize),
    /// The block at this index of [`BLOCKS`].
    Block(usize),
}

impl Subset {
    /// The name shown and reported: the set's, or the block's, which is Unicode's and is not translated.
    pub(super) fn name(self) -> &'static str {
        match self {
            Subset::Set(at) => SETS.get(at).map_or("", |set| set.0),
            Subset::Block(at) => BLOCKS.get(at).map_or("", |block| block.name),
        }
    }

    /// The name as the window draws it: a set's through the lookup, a block's as Unicode has it.
    pub(super) fn shown(self) -> &'static str {
        match self {
            Subset::Set(_) => context_text("dialog.symbol", self.name()),
            Subset::Block(_) => self.name(),
        }
    }

    /// The set or block named `name`, in any case.
    pub(super) fn named(name: &str) -> Option<Subset> {
        let set = SETS.iter().position(|set| set.0.eq_ignore_ascii_case(name)).map(Subset::Set);
        set.or_else(|| BLOCKS.iter().position(|block| block.name.eq_ignore_ascii_case(name)).map(Subset::Block))
    }

    /// The element name of the subset's row, such as `symbol.set.common` or `symbol.block.basic_latin`.
    pub(super) fn element(self) -> String {
        let kind = match self {
            Subset::Set(_) => "set",
            Subset::Block(_) => "block",
        };
        format!("symbol.{kind}.{}", self.name().to_lowercase().replace(' ', "_"))
    }
}
