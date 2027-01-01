//! The characters a face can show: what its character map maps and it draws.

use std::collections::{BTreeSet, HashMap};

use super::{Face, Outline};
use crate::db::is_ignorable;

/// The most entries of a character map that are read: one for each code point. A small file may claim every one of them.
const MAX_ENTRIES: usize = 0x11_0000;
/// The most characters listed. No real face has more than a few tens of thousands.
const MAX_CHARACTERS: usize = 200_000;
/// The most outline work spent telling which glyphs of a face of pictures have ink, in path elements. A real face spends a small part.
const MAX_OUTLINE_WORK: usize = 1 << 24;
/// What a glyph that cannot be read is charged: a draw that is given up late is the dearest there is.
const UNREADABLE_GLYPH_WORK: usize = 1 << 16;

impl Face {
    /// The characters the face's cmap maps and it draws ([`Face::draws`]), in code point order, each once. Controls, white space and
    /// marks that show nothing are left out.
    ///
    /// At most 200,000, out of the first 1,114,112 entries of the map. In a face of pictures each glyph's outline is read once, and the
    /// listing ends when the work of reading them is spent.
    pub fn characters(&self) -> Vec<char> {
        let listed = self.guard(|| {
            let codes = self.font()?.charmap().unicodes().map(|(code, glyph)| (code, glyph.to_u32()));
            let pictures = self.has_pictures();
            let (mut known, mut work) = (HashMap::new(), MAX_OUTLINE_WORK);
            Some(gather(codes, MAX_ENTRIES, MAX_CHARACTERS, |c, glyph| {
                if !is_seen(c) {
                    Some(false)
                } else if pictures {
                    self.has_ink_once(glyph, &mut known, &mut work)
                } else {
                    Some(true)
                }
            }))
        });
        listed.flatten().unwrap_or_default()
    }

    /// Does `glyph` have ink? Answered from `known` if asked before, else read, at a cost taken from `work`. `None` once it is spent.
    fn has_ink_once(&self, glyph: u32, known: &mut HashMap<u32, bool>, work: &mut usize) -> Option<bool> {
        if let Some(ink) = known.get(&glyph) {
            return Some(*ink);
        }
        if *work == 0 {
            return None;
        }
        let outline = self.outline_glyph(glyph);
        let cost = match &outline {
            Outline::Drawn(path) => path.elements().len().saturating_add(1),
            Outline::Blank => 1,
            Outline::Broken => UNREADABLE_GLYPH_WORK,
        };
        *work = work.saturating_sub(cost);
        let ink = outline.has_ink();
        known.insert(glyph, ink);
        Some(ink)
    }
}

/// The characters among the first `entries` `codes`, each with its glyph, that `shows` keeps: in order and once each, at most `most` of
/// them. The listing ends early when `shows` answers `None`.
fn gather(codes: impl Iterator<Item = (u32, u32)>, entries: usize, most: usize, mut shows: impl FnMut(char, u32) -> Option<bool>) -> Vec<char> {
    let mut kept = BTreeSet::new();
    for (code, glyph) in codes.take(entries) {
        if kept.len() >= most {
            break;
        }
        let Some(c) = char::from_u32(code).filter(|c| !kept.contains(c)) else { continue };
        match shows(c, glyph) {
            Some(true) => {
                kept.insert(c);
            }
            Some(false) => {}
            None => break,
        }
    }
    kept.into_iter().collect()
}

/// Is `c` a mark a person sees: not a control, not white space, and not one of the marks that show nothing?
fn is_seen(c: char) -> bool {
    !(c.is_control() || c.is_whitespace() || is_ignorable(c) || is_blank_mark(c))
}

/// The default-ignorable code points of Unicode that [`is_ignorable`] does not hold, such as the soft hyphen.
fn is_blank_mark(c: char) -> bool {
    matches!(
        u32::from(c),
        0x00AD | 0x034F | 0x061C | 0x115F | 0x1160 | 0x17B4 | 0x17B5 | 0x180B..=0x180F | 0x206A..=0x206F | 0x3164 | 0xFFA0
            | 0xFFF0..=0xFFF8 | 0x1BCA0..=0x1BCA3 | 0x1D173..=0x1D17A | 0xE0000..=0xE00FF | 0xE01F0..=0xE0FFF
    )
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/fonts/src/face/characters/tests.rs"]
mod tests;
