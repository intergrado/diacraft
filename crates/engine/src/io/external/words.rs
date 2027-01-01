//! Pasted words with their format (ours): the characters a reader of rich text or HTML gives, and the stretches of them that have a
//! format of their own, as `text.format` takes it. A stretch is of characters (face, size, color, bold, italic, lines under and through, letter case, raised
//! or lowered) or of paragraphs (alignment, reading direction, indents, space around and between the lines).

mod builder;
mod span;

pub use span::Span;

pub(super) use builder::{Builder, Made};

/// The most characters of a bullet's own sign (`BulletStr`, TEXT-FORMAT).
pub(super) const MAX_SIGN_CHARS: usize = crate::formatting::MAX_BULLET_CHARS;

/// The most stretches of characters and of paragraphs, together, a paste keeps: past them the words come plain, and the paste says so. Each stretch is
/// written on its own and reads the whole text again, so the work grows with the square of their number.
pub(super) const MAX_SPANS: usize = 1_024;
