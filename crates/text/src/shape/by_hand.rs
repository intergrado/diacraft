//! The words of a handwritten block (`hand-drawn.md`): which runs the handwriting face writes, and where it stands in the chain of faces.

use std::collections::HashMap;

use diacraft_fonts::{Face, FontDb, FontStyle, is_ignorable};

use super::Shaping;
use crate::formats::{Hand, short};
use crate::model::Run;
use crate::prepare::Cell;

impl<'r> Shaping<'_, 'r> {
    /// The entry of the handwriting face for a run it writes.
    pub(super) fn hand_entry(&mut self, hand: Hand, bold: bool, italic: bool) -> Option<usize> {
        let face = self.hand.as_ref().filter(|_| hand == Hand::Writes)?.clone();
        Some(self.covering_entry(face, bold, italic))
    }

    /// Is `face` the handwriting face of this block?
    pub(super) fn is_hand(&self, face: &Face) -> bool {
        self.hand.as_ref().is_some_and(|hand| hand == face)
    }

    /// Is the entry's face the handwriting face of this block?
    pub(crate) fn writes_by_hand(&self, entry: usize) -> bool {
        self.entries.get(entry).is_some_and(|e| e.by_hand)
    }

    /// Does the entry's face, one of symbols, have a sign for every character of `chars`, spaces, controls and joiners aside? A text holds the code of a
    /// sign as the letter of that number, which the face's character map gives a glyph and does not list.
    pub(super) fn has_signs(&self, entry: usize, chars: &[char]) -> bool {
        self.entries.get(entry).is_some_and(|e| has_signs(&e.face, chars))
    }

    /// The face of a paragraph that has no character, for its bullet: the one that would write what is typed there, in the regular weight and slant.
    pub(crate) fn empty_face(&mut self, run: u32) -> usize {
        let (font, hand) = self.style(run).map_or(("", Hand::Unused), |style| (style.font, style.hand));
        self.hand_entry(hand, false, false).unwrap_or_else(|| self.entry_for(font))
    }

    /// The face the cluster of `cells`, of the run `run`, has where the block is not handwritten. For no cells, that of [`Shaping::empty_face`].
    pub(crate) fn own_face(&mut self, run: u32, cells: &[Cell]) -> usize {
        let Some(style) = self.style(run).cloned() else { return self.entry_for("") };
        let Some(first) = cells.first() else { return self.entry_for(style.font) };
        let chars: Vec<char> = cells.iter().map(|cell| cell.ch).collect();
        let (slot, probe) = super::asked(first.kind, &chars);
        self.plain_face(&style, slot, probe).0
    }
}

/// Does `face` have a sign for every character of `chars`: see [`Shaping::has_signs`].
pub(super) fn has_signs(face: &Face, chars: &[char]) -> bool {
    chars.iter().all(|c| is_ignorable(*c) || face.glyph_for(*c) != 0)
}

/// How each of `runs` is written, in their order. A face is asked once whether it maps its characters as symbols, however many runs name it.
pub(crate) fn hands<'r>(runs: &'r [Run], handwritten: bool, db: &FontDb) -> impl Iterator<Item = Hand> {
    let mut asked: HashMap<&'r str, Hand> = HashMap::new();
    runs.iter().map(move |run| {
        if !handwritten {
            return Hand::Unused;
        }
        let font = short(&run.char.font);
        *asked.entry(font).or_insert_with(|| {
            let symbols = db.resolve(font, FontStyle::default()).face.is_symbol();
            if symbols { Hand::KeepsSigns } else { Hand::Writes }
        })
    })
}

/// The handwriting face of a block, looked up once for a layout. `None` for a block that is not handwritten, and where the program carries no such face.
pub(super) fn face_of(handwritten: bool, db: &FontDb) -> Option<Face> {
    if !handwritten {
        return None;
    }
    crate::work::handwriting_lookup();
    db.handwriting()
}
