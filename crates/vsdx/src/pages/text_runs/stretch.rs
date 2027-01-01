//! The characters of a text between two marks, and whether a file has to keep the marks apart.

use diacraft_doc::TextPart;

use super::blanks::Blanks;

/// The characters since the last mark or field, or as far as the next one. **A part that draws nothing among them** (a bookmark of an `.odg`, hidden words) is not in the text of the file, which has the characters
/// round it as one, and is there again when DiaCraft has read the file, which then draws the characters on each side of it by themselves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Stretch {
    whole: Blanks,
    /// The ones from the last such part on, or as far as the next.
    piece: Blanks,
}

impl Stretch {
    /// The characters of `parts` as far as the next mark or field.
    pub(super) fn ahead(parts: &[TextPart]) -> Stretch {
        let mut found = Stretch::default();
        let mut is_one_piece = true;
        for part in parts {
            match part {
                TextPart::Chars(chars) => {
                    found.whole.add(chars);
                    if is_one_piece {
                        found.piece.add(chars);
                    }
                }
                TextPart::Cp(_) | TextPart::Pp(_) | TextPart::Tp(_) | TextPart::Fld { .. } => break,
                TextPart::Hidden(_) | TextPart::Raw(_) | TextPart::OdfRaw(_) | TextPart::NativeRaw(_) => is_one_piece = false,
            }
        }
        found
    }

    /// Adds `chars` to the end of the stretch.
    pub(super) fn add(&mut self, chars: &str) {
        self.whole.add(chars);
        self.piece.add(chars);
    }

    /// Goes on behind a part that draws nothing.
    pub(super) fn cut(&mut self) {
        self.piece = Blanks::default();
    }

    /// Whether the stretch and `next` say other characters when no mark stands between them, in the file or once it is read: [`Blanks::need_a_mark_before`]. `are_apart` says that a part that draws nothing stands
    /// between the two.
    pub(super) fn need_a_mark_before(self, next: Stretch, are_apart: bool) -> bool {
        self.whole.need_a_mark_before(next.whole) || (!are_apart && self.piece.need_a_mark_before(next.piece))
    }
}
