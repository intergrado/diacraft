//! What one read of a face found: its characters and the Unicode blocks they fill.

use std::collections::HashMap;
use std::ops::Range;

use diacraft_fonts::{BLOCKS, Face, FontDb};

use crate::insert::symbol::SETS;

/// The characters of one face.
pub(crate) struct FaceData {
    /// The face that was read.
    face: Face,
    /// What the face draws, in code point order, each once.
    chars: Vec<char>,
    /// Each block with a character: its index in [`BLOCKS`], and its range in `chars`.
    blocks: Vec<(usize, Range<usize>)>,
    /// For each character of a set, or other one asked for, that the face does not draw, a face that does.
    stand_ins: HashMap<char, Face>,
}

impl FaceData {
    /// A face with nothing: what a read that failed gives.
    pub(crate) fn empty() -> FaceData {
        FaceData { face: Face::null(), chars: Vec::new(), blocks: Vec::new(), stand_ins: HashMap::new() }
    }

    /// Reads `face`; `db` finds the faces for the characters of the sets, and those of `also`, that `face` lacks. This may take a while.
    pub(super) fn of(face: Face, db: &FontDb, also: &[char]) -> FaceData {
        let chars = face.characters();
        let mut blocks = Vec::new();
        let mut from = 0;
        for (at, block) in BLOCKS.iter().enumerate() {
            let rest = chars.get(from..).unwrap_or_default();
            let skipped = rest.partition_point(|&c| u32::from(c) < block.first);
            let taken = rest.get(skipped..).unwrap_or_default().partition_point(|&c| u32::from(c) <= block.last);
            let start = from.saturating_add(skipped);
            from = start.saturating_add(taken);
            if taken > 0 {
                blocks.push((at, start..from));
            }
        }
        let mut stand_ins = HashMap::new();
        for c in SETS.iter().flat_map(|set| set.1.chars()).chain(also.iter().copied()) {
            if !face.draws(c)
                && let Some(other) = db.covering(&[c])
            {
                stand_ins.insert(c, other);
            }
        }
        FaceData { face, chars, blocks, stand_ins }
    }

    /// Whether the face draws `c`.
    pub(crate) fn has(&self, c: char) -> bool {
        self.chars.binary_search(&c).is_ok()
    }

    /// Whether the face has a glyph for `c`, drawn or blank.
    pub(crate) fn maps(&self, c: char) -> bool {
        self.face.glyph_for(c) != 0
    }

    /// The indexes in [`BLOCKS`] of the blocks with a character, in order.
    pub(crate) fn blocks(&self) -> impl Iterator<Item = usize> {
        self.blocks.iter().map(|(at, _)| *at)
    }

    /// The characters of the block at `at` in [`BLOCKS`]; none for a block the face has nothing in.
    pub(crate) fn block_chars(&self, at: usize) -> &[char] {
        let range = self.blocks.iter().find(|(block, _)| *block == at).map_or(0..0, |(_, range)| range.clone());
        self.chars.get(range).unwrap_or_default()
    }

    /// The face to draw `c` with: this one when it draws `c`, else the stand-in found for it. `None` when no face does.
    pub(crate) fn face_for(&self, c: char) -> Option<&Face> {
        if self.has(c) { Some(&self.face) } else { self.stand_ins.get(&c) }
    }

    /// The id of the face read, which tells its pictures from another face's.
    pub(crate) fn face_id(&self) -> u64 {
        self.face.id()
    }
}
