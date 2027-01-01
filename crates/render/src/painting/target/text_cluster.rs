//! The glyphs of a run that draw one or more letters together: what is text or outlines as a whole.

use diacraft_fonts::is_ignorable;
use diacraft_fonts::script::{needs_shaping, script_of};
use diacraft_text::{Drawn, PlacedGlyph};
use std::ops::Range;

/// The glyphs of a run that draw one or more letters together: a letter, a letter with its marks, a ligature. Never empty when a run made it.
#[derive(Clone, Copy, Debug)]
pub struct TextCluster<'a> {
    glyphs: &'a [PlacedGlyph],
}

impl<'a> TextCluster<'a> {
    pub(crate) fn new(glyphs: &'a [PlacedGlyph]) -> TextCluster<'a> {
        TextCluster { glyphs }
    }

    pub fn glyphs(&self) -> &'a [PlacedGlyph] {
        self.glyphs
    }

    /// The characters of the source text it draws.
    pub fn chars(&self) -> Range<usize> {
        self.glyphs.first().map_or(0..0, |g| g.chars.clone())
    }

    /// The letters it draws, after `Case` and small capitals, in the order of the text.
    pub fn letters(&self) -> impl Iterator<Item = char> + use<'a> {
        let (one, more) = match self.glyphs.first().map(|g| &g.drawn) {
            Some(Drawn::Letter(c)) => (Some(*c), ""),
            Some(Drawn::Cluster(letters)) => (None, &**letters),
            Some(Drawn::Rest | Drawn::Nothing) | None => (None, ""),
        };
        one.into_iter().chain(more.chars())
    }

    /// Where each of its `count` letters stands along the line: at its own glyph where there is one for each, else at its share of the cluster's width. The
    /// first letter is always at the first glyph.
    pub fn letter_places(&self, count: usize) -> impl Iterator<Item = f64> + use<'a> {
        let glyphs = self.glyphs;
        let first = glyphs.first().map_or(0.0, |g| g.x);
        let width: f64 = glyphs.iter().map(|g| g.advance).sum();
        (0..count).map(move |n| match glyphs.get(n) {
            Some(glyph) if glyphs.len() == count => glyph.x,
            _ => first + width * n as f64 / count as f64,
        })
    }

    /// Does the face draw all of it, at places that are numbers? False for the box of a letter no face draws.
    pub fn is_drawn(&self) -> bool {
        self.glyphs.iter().all(|g| g.gid != 0 && g.x.is_finite() && g.y.is_finite() && g.advance.is_finite())
    }

    /// Is it one glyph that draws one letter?
    pub fn is_one_letter(&self) -> bool {
        matches!(self.glyphs, [PlacedGlyph { drawn: Drawn::Letter(_), .. }])
    }

    /// Does it read right to left?
    pub fn is_rtl(&self) -> bool {
        self.glyphs.first().is_some_and(|g| g.rtl)
    }

    /// Is it of a script whose letters join, stack or change places (Arabic, Devanagari, Thai)?
    pub fn is_joined(&self) -> bool {
        self.letters().filter_map(script_of).any(needs_shaping)
    }

    /// Does it draw nothing but white space?
    pub fn is_blank(&self) -> bool {
        self.letters().all(|c| c.is_whitespace() || c.is_control() || is_ignorable(c))
    }

    /// Does it come after `before` in the text? A letter that a change of case makes two (`ß`, `SS`) is two clusters of the same characters.
    pub fn follows(&self, before: &TextCluster<'_>) -> bool {
        self.chars().start >= before.chars().end || self.chars() == before.chars()
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/render/src/painting/target/text_cluster/tests.rs"]
mod tests;
