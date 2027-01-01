//! A letter a face lacks, built from the letter and the marks it has.
//!
//! Only a letter with combining marks is built, whether it is written as the parts or as a ready letter that comes apart into them.
//! The shaper is the judge: it joins what the face can join and places each mark, so a face builds a letter where shaping the parts gives no
//! missing glyph and every glyph has ink.

use harfrust::unicode::{Decomposed, combining_class, compose, decompose};

use super::{Face, ShapeParams, ShapedGlyph};
use crate::db::is_ignorable;

/// The most characters a letter and its marks come apart into; a longer one is not built.
const MAX_PARTS: usize = 32;
/// The deepest a canonical decomposition is followed. Unicode's own are a few steps.
const MAX_DEPTH: u8 = 8;

impl Face {
    /// Does the face draw `c`: does its cmap map it to a glyph the renderer can draw? In a face that holds pictures of glyphs
    /// ([`Face::has_pictures`]), only a glyph whose outline puts ink on the page is drawn ([`Outline::has_ink`]): not a blank outline, and not
    /// one of points that enclose no area, which a Mac's colour emoji face keeps beside each picture. A face with no
    /// pictures draws what it maps, and a blank glyph there is a blank: U+2800, the blank Braille pattern, is no space to Unicode and draws
    /// nothing in every face.
    ///
    /// [`Outline::has_ink`]: super::Outline::has_ink
    pub fn draws(&self, c: char) -> bool {
        if !self.covers(c) {
            return false;
        }
        !self.has_pictures() || self.outline_glyph(self.glyph_for(c)).has_ink()
    }

    /// Does the face draw the letter of `cluster` by putting it together from its own letter and marks? False for anything but one letter
    /// with combining marks.
    pub fn builds(&self, cluster: &[char]) -> bool {
        if !may_come_apart(cluster) {
            return false;
        }
        let Some(parts) = parts_of(cluster) else { return false };
        if !may_build(&parts, |c| self.covers(c)) {
            return false;
        }
        let text: String = parts.iter().collect();
        let (glyphs, from_cmap) = self.shape_checked(&text, &ShapeParams::default());
        !from_cmap && !glyphs.is_empty() && glyphs.iter().all(|g| g.gid != 0 && self.outline_glyph(g.gid).has_ink())
    }

    /// `glyphs`, the shaping of `text`, with each letter it drew a missing glyph for taken apart and shaped again: the shaper does not join
    /// every ready letter from the parts a face has. `None` where no letter comes apart, or nothing is gained.
    pub(super) fn shape_apart(&self, text: &str, params: &ShapeParams<'_>, glyphs: &[ShapedGlyph]) -> Option<Vec<ShapedGlyph>> {
        let mut missing: Vec<usize> = glyphs.iter().filter(|g| g.gid == 0).filter_map(|g| usize::try_from(g.cluster).ok()).collect();
        if missing.is_empty() {
            return None;
        }
        missing.sort_unstable();
        let chars = taken_apart(text, &missing)?;
        let again = self.run_shaper(chars.into_iter(), params)?;
        (again.iter().filter(|g| g.gid == 0).count() < missing.len()).then_some(again)
    }
}

/// The base letter and its marks, in canonical order, where `cluster` is one letter with combining marks; `None` where it is not, so that
/// everything else goes its usual way.
pub fn parts_of(cluster: &[char]) -> Option<Vec<char>> {
    let mut parts = Vec::new();
    for c in cluster.iter().filter(|c| !is_ignorable(**c)) {
        take_apart(*c, 0, &mut parts);
        if parts.len() > MAX_PARTS {
            return None;
        }
    }
    let (base, marks) = parts.split_first_mut()?;
    if is_mark(*base) || marks.is_empty() || !marks.iter().all(|m| is_mark(*m)) {
        return None;
    }
    marks.sort_by_key(|m| combining_class(u32::from(*m)));
    Some(parts)
}

/// Could a face whose `cmap` answers `has` build the letter of `parts`? Each mark is there, or the ready letter of the base and that mark is,
/// and so is the base. A cheap test, made before the face is loaded and the shaper asked.
pub(crate) fn may_build(parts: &[char], has: impl Fn(char) -> bool) -> bool {
    let Some((&base, marks)) = parts.split_first() else { return false };
    let joined = |mark: char| compose(u32::from(base), u32::from(mark)).and_then(char::from_u32).is_some_and(&has);
    (has(base) || marks.iter().any(|m| joined(*m))) && marks.iter().all(|m| has(*m) || joined(*m))
}

/// Could `cluster` be a letter with marks: does it hold a mark, or a character that comes apart? A test that allocates nothing, so that
/// everything else goes its usual way at its usual cost.
pub fn may_come_apart(cluster: &[char]) -> bool {
    cluster.iter().any(|c| is_mark(*c) || decompose(u32::from(*c)).is_some())
}

fn is_mark(c: char) -> bool {
    combining_class(u32::from(c)) != 0
}

/// Push the canonical decomposition of `c`, or `c` itself where it has none.
fn take_apart(c: char, depth: u8, out: &mut Vec<char>) {
    let split = if depth < MAX_DEPTH { decompose(u32::from(c)) } else { None };
    let (first, second) = match split {
        Some(Decomposed::Singleton(a)) => (char::from_u32(a), None),
        Some(Decomposed::Pair(a, b)) => (char::from_u32(a), char::from_u32(b)),
        None => (None, None),
    };
    let Some(first) = first else { return out.push(c) };
    take_apart(first, depth + 1, out);
    if let Some(second) = second {
        take_apart(second, depth + 1, out);
    }
}

/// The characters of `text` with their byte offsets, each letter at an offset of `missing` (sorted) taken apart, its parts keeping the letter's
/// offset. `None` if none of them comes apart.
fn taken_apart(text: &str, missing: &[usize]) -> Option<Vec<(char, usize)>> {
    let mut out = Vec::with_capacity(text.len());
    let mut letter: Vec<(char, usize)> = Vec::new();
    let mut apart = false;
    for (at, c) in text.char_indices() {
        if !is_mark(c) {
            apart |= push_letter(&mut letter, at, missing, &mut out);
        }
        letter.push((c, at));
    }
    apart |= push_letter(&mut letter, text.len(), missing, &mut out);
    apart.then_some(out)
}

/// Move the letter gathered in `letter`, which ends at `end`, to `out`: taken apart if a missing glyph fell in it. Returns whether it was.
fn push_letter(letter: &mut Vec<(char, usize)>, end: usize, missing: &[usize], out: &mut Vec<(char, usize)>) -> bool {
    let Some(&(_, start)) = letter.first() else { return false };
    let next = missing.partition_point(|m| *m < start);
    let drawn_missing = missing.get(next).is_some_and(|m| *m < end);
    let parts = drawn_missing.then(|| letter.iter().map(|(c, _)| *c).collect::<Vec<char>>()).and_then(|chars| parts_of(&chars));
    match parts {
        Some(parts) => {
            out.extend(parts.into_iter().map(|c| (c, start)));
            letter.clear();
            true
        }
        None => {
            out.append(letter);
            false
        }
    }
}
