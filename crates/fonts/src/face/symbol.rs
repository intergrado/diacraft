//! A face of signs: one whose character map holds codes of its own and not letters (`hand-drawn.md`).

use super::Face;

impl Face {
    /// Does the face map its characters as symbols: is its `cmap` one for platform 3, encoding 0, as Wingdings has? The letter `ü` of a text in such
    /// a face is a check mark, so the text says nothing in any other face.
    pub fn is_symbol(&self) -> bool {
        self.guard(|| self.font().is_some_and(|font| font.charmap().unicode_is_symbol())).unwrap_or(false)
    }
}
