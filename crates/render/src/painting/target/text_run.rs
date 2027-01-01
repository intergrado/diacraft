//! Letters in one face, size and colour, for a target that writes text, and which stretches of them it can write.

use std::iter;
use std::ops::Range;

use diacraft_color::Rgba;
use diacraft_fonts::{Face, parts_of};
use diacraft_text::{Drawn, PlacedGlyph};
use kurbo::Affine;

use super::{TextCluster, TextSource};

/// Letters in one face, size and colour, to write as text if the target can.
#[derive(Clone, Copy, Debug)]
pub struct TextRun<'a> {
    pub face: &'a Face,
    /// The em in the block's frame (paper inches).
    pub size: f64,
    /// `FontScale`: the glyphs are this much wider than the face makes them, at the same height. Never 0 or negative.
    pub x_scale: f64,
    /// A made-up bold (the face has none): the width of the stroke about every letter, in the block's frame (paper inches), with round joins,
    /// over the fill, as the renderer draws it (`diacraft_text`'s `laid.rs`); 0 for none. Finite and never negative. A target writes it as
    /// its format can, or declines the run.
    pub embolden: f64,
    /// A made-up slant (the face has no italic), as a slope: a point `y` above a glyph's origin moves right by `slant * y`; 0 for none. Finite.
    pub slant: f64,
    /// Red, green and blue, and the alpha with the run's opacity folded in.
    pub color: Rgba,
    /// The handwriting of a handwritten page. A target that writes the name of a face and not the face takes no such letters: outlines look the same on every
    /// machine (`hand-drawn.md`).
    pub by_hand: bool,
    /// In visual order, left to right, in the block's frame: x right, y up (`diacraft_text`'s `laid.rs`).
    pub glyphs: &'a [PlacedGlyph],
    pub source: TextSource<'a>,
    /// The block's frame to paper inches.
    pub to_paper: Affine,
}

impl<'a> TextRun<'a> {
    /// The run as its only stretch.
    pub fn whole(&self) -> Vec<Range<usize>> {
        iter::once(0..self.glyphs.len()).collect()
    }

    /// The clusters of the run, left to right.
    pub fn clusters(&self) -> impl Iterator<Item = TextCluster<'a>> + use<'a> {
        self.glyphs.chunk_by(|_, next| next.drawn == Drawn::Rest).map(TextCluster::new)
    }

    /// The stretches of the run that are clusters `writes` passes, as ranges of its glyphs, left to right. A stretch ends before a cluster that `joins`
    /// does not let stand after the one before it. A stretch of spaces alone is left to the outlines beside it, unless it is the whole run: there is nothing
    /// in it to find or to copy.
    pub fn stretches(
        &self,
        writes: impl Fn(&TextCluster<'a>) -> bool,
        joins: impl Fn(&TextCluster<'a>, &TextCluster<'a>) -> bool,
    ) -> Vec<Range<usize>> {
        let mut found: Vec<Range<usize>> = Vec::new();
        let mut before: Option<TextCluster<'a>> = None;
        let mut start = 0;
        for cluster in self.clusters() {
            let end = start + cluster.glyphs().len();
            let written = writes(&cluster).then_some(cluster);
            if let Some(cluster) = &written {
                match found.last_mut() {
                    Some(open) if before.is_some_and(|before| joins(&before, cluster)) => open.end = end,
                    _ => found.push(start..end),
                }
            }
            before = written;
            start = end;
        }
        if found.len() > 1 || found.first().is_some_and(|only| only.len() < self.glyphs.len()) {
            found.retain(|stretch| self.part(stretch.clone()).clusters().any(|cluster| !cluster.is_blank()));
        }
        found
    }

    /// The run with the glyphs of `range` alone.
    pub fn part(&self, range: Range<usize>) -> TextRun<'a> {
        TextRun { glyphs: self.glyphs.get(range).unwrap_or(&[]), ..*self }
    }

    /// What each glyph of `cluster` stands for, where the face builds its letter from a base and marks: the base for the first glyph, with the marks that have no
    /// glyph of their own, and a mark for each of the others. `None` for any other cluster, and for one that reads right to left, whose marks come first.
    pub fn built_from(&self, cluster: &TextCluster<'_>) -> Option<Vec<String>> {
        let [_, others @ ..] = cluster.glyphs() else { return None };
        if others.is_empty() || cluster.is_rtl() {
            return None;
        }
        let letter: Vec<char> = self.source.slice(&cluster.chars())?.chars().collect();
        let apart = parts_of(&letter)?;
        let (base, marks) = apart.split_first()?;
        let (mut parts, mut marks) = (vec![String::from(*base)], marks.to_vec());
        // As many glyphs as marks stand in the order of the marks, whichever form of a mark the face drew. Else the base took some in, and the face's own glyph
        // for a mark says which are left.
        let in_order = others.len() == marks.len();
        for glyph in others {
            let at = if in_order { 0 } else { marks.iter().position(|mark| self.face.glyph_for(*mark) == glyph.gid)? };
            parts.push(String::from(marks.remove(at)));
        }
        if let Some(base) = parts.first_mut() {
            base.extend(marks);
        }
        Some(parts)
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/render/src/painting/target/text_run/tests.rs"]
mod tests;
