//! The list that a paragraph is in: DiaCraft's own copy says which bullet it is, and every other source shows the sign as words, a tab after it.

use super::own_mark::OwnMark;
use crate::formatting::TextFormat;

/// The list a paragraph is in.
pub(super) enum Item {
    /// Another program's, whose sign is words of the paragraph: it has no bullet of ours.
    Signed,
    /// DiaCraft's own, whose bullet it was.
    Own(OwnMark),
}

impl Item {
    /// Gives a paragraph's `format` the bullet of the list.
    pub(super) fn apply(&self, format: &mut TextFormat) {
        match self {
            Item::Signed => format.bullet = Some(0),
            Item::Own(mark) => {
                format.bullet = Some(mark.bullet);
                // The menu's mark comes with no sign: none is given, since formatting takes no empty one.
                format.bullet_chars = (!mark.sign.trim().is_empty()).then(|| mark.sign.clone());
                format.bullet_size = mark.size;
            }
        }
    }
}
