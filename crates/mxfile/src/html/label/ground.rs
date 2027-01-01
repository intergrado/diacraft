//! The ground of a label's words: the one color every character that shows stands on.

use crate::html::Rgb;

/// What the characters that show have stood on so far.
#[derive(Debug, Clone, Copy, Default)]
pub(super) enum Ground {
    /// No character that shows yet.
    #[default]
    Unseen,
    /// Each one stands on this color.
    One(Rgb),
    /// One stands on none, or two stand on two colors.
    Mixed,
}

impl Ground {
    /// Takes a character that shows, which stands on `on`.
    pub(super) fn see(&mut self, on: Option<Rgb>) {
        *self = match (*self, on) {
            (Ground::Unseen, Some(color)) => Ground::One(color),
            (Ground::One(before), Some(color)) if before == color => Ground::One(before),
            _ => Ground::Mixed,
        };
    }

    /// The color the whole label stands on, when it has one.
    pub(super) fn color(self) -> Option<Rgb> {
        match self {
            Ground::One(color) => Some(color),
            Ground::Unseen | Ground::Mixed => None,
        }
    }
}
