//! A gallery: its tiles by group, each `(the word the command takes, the name)`.

use diacraft_i18n::tc;

use super::Art;
use crate::window::i18n::ribbon_label_in;

/// A gallery: its tiles by group, each `(the word the command takes, the name)`.
pub(super) struct Gallery {
    pub(super) art: Art,
    /// The context the names of its tiles are looked up in, where one of them has a row of its own.
    pub(super) context: &'static str,
    pub(super) groups: &'static [(&'static str, &'static [(&'static str, &'static str)])],
    /// The number of a word.
    pub(super) number: fn(&str) -> Option<u8>,
    /// What the button says for a 0 that no tile stands for.
    pub(super) zero: &'static str,
}

impl Gallery {
    /// What the button says of the number `n`, in the window's language: the tile's name, the word for none, or **Custom** for a number with no tile.
    pub(super) fn label_of(&self, n: u8) -> &'static str {
        let tile = self.groups.iter().flat_map(|(_, tiles)| tiles.iter()).find(|(word, _)| (self.number)(word) == Some(n));
        match tile {
            Some((_, name)) => ribbon_label_in(self.context, name),
            None if n == 0 => ribbon_label_in(self.context, self.zero),
            None => tc!("effect.preset", "Custom"),
        }
    }
}
