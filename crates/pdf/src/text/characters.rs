//! Which characters each glyph of a run stands for in the file.

use std::iter;
use std::ops::Range;

use diacraft_render::{PlacedGlyph, TextRun};

/// Which characters each glyph of a run stands for in the file.
pub(super) struct Characters<'a> {
    /// For each glyph, its bytes of the block's text. The base of a letter built from its parts has the whole letter, and its marks have none.
    pub(super) ranges: Vec<Range<usize>>,
    /// The letters built from their parts: their glyphs, and what each of these stands for by itself.
    pub(super) built: Vec<(&'a [PlacedGlyph], Vec<String>)>,
}

impl<'a> Characters<'a> {
    /// `None` when a glyph has no characters.
    pub(super) fn of(run: &TextRun<'a>) -> Option<Characters<'a>> {
        let mut all = Characters { ranges: Vec::with_capacity(run.glyphs.len()), built: Vec::new() };
        for cluster in run.clusters() {
            let glyphs = cluster.glyphs();
            match run.built_from(&cluster) {
                Some(parts) => {
                    let letter = run.source.bytes(&cluster.chars())?;
                    let none = letter.end..letter.end;
                    all.ranges.push(letter);
                    all.ranges.extend(iter::repeat_n(none, glyphs.len().saturating_sub(1)));
                    all.built.push((glyphs, parts));
                }
                None => {
                    for g in glyphs {
                        all.ranges.push(run.source.bytes(&g.chars)?);
                    }
                }
            }
        }
        Some(all)
    }
}
