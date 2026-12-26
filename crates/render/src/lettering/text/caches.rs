//! What the renderer keeps between frames for text.

mod kept;

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_fonts::Face;
use diacraft_text::{CharFormat, Drawn, GlyphRun, Laid, Line, Note, ParaFormat, PlacedGlyph, Run, TabStop};
use kurbo::{BezPath, PathEl};

use crate::frames::limits::{MAX_LAYOUT_BYTES, MAX_OUTLINE_BYTES};
use crate::lettering::text::layout_input::LayoutInput;
use kept::Kept;

/// The fewest bytes of outlines and of layouts a share's cache keeps, however many shares there are.
const MIN_SHARE_BYTES: usize = 256 * 1024;

/// What an [`Arc`] holds beside its value: its two counts.
const ARC_COUNTS: usize = 2 * size_of::<usize>();

/// What the renderer keeps between frames for text. A face's outline would be parsed again on each call, and laying out characters no
/// face covers is slow (75 ms for 2,048 of them on one measure), so panning over the same text does not pay for either again.
pub(crate) struct Caches {
    /// Outlines by face and glyph; `None` for a glyph the face draws as blank.
    outlines: Kept<(u64, u32), Option<Arc<BezPath>>>,
    /// Laid-out blocks by everything the layout was given.
    layouts: Kept<LayoutInput, Arc<Laid>>,
    /// How many blocks have been laid out since the renderer was made (not put back to 0 by [`Caches::clear`]).
    pub(super) laid_out: u64,
    /// Pictures decoded.
    pub(crate) pictures: crate::painting::picture::Pictures,
}

impl Caches {
    /// Caches that keep at most `outline_bytes` of outlines and `layout_bytes` of layouts.
    fn within(outline_bytes: usize, layout_bytes: usize) -> Caches {
        Caches {
            outlines: Kept::within(outline_bytes),
            layouts: Kept::within(layout_bytes),
            laid_out: 0,
            pictures: crate::painting::picture::Pictures::default(),
        }
    }

    /// One of `parts` caches that together keep what a whole one does (`share.rs`: each share of a parallel walk keeps its own).
    pub(crate) fn one_of(parts: usize) -> Caches {
        Caches::within(part_of(MAX_OUTLINE_BYTES, parts), part_of(MAX_LAYOUT_BYTES, parts))
    }

    /// Another frame begins: what the frame before the last asked for, and neither of the two since, gives its room to what this one needs.
    pub(crate) fn begin_frame(&mut self) {
        self.outlines.begin_frame();
        self.layouts.begin_frame();
        self.pictures.begin_frame();
    }

    /// How many blocks have been laid out.
    pub(crate) fn laid_out(&self) -> u64 {
        self.laid_out
    }

    pub(crate) fn clear(&mut self) {
        self.outlines.clear();
        self.layouts.clear();
        self.pictures.clear();
    }

    /// The layout kept for `input`.
    pub(super) fn layout(&mut self, input: &LayoutInput) -> Option<Arc<Laid>> {
        self.layouts.get(input)
    }

    /// Keeps a layout and its input for the frames that follow, if there is room.
    pub(super) fn keep_layout(&mut self, input: LayoutInput, laid: &Arc<Laid>) {
        let bytes = laid_bytes(laid).saturating_add(input_bytes(&input));
        self.layouts.keep(input, Arc::clone(laid), bytes);
    }

    pub(crate) fn outline(&mut self, face: &Face, gid: u32) -> Option<Arc<BezPath>> {
        let key = (face.id(), gid);
        if let Some(known) = self.outlines.get(&key) {
            return known;
        }
        let outline = face.outline(gid).filter(|p| !p.is_empty()).map(Arc::new);
        let bytes = outline.as_ref().map_or(0, |path| size_of::<BezPath>().saturating_add(size_of_val::<[PathEl]>(path.elements())));
        self.outlines.keep(key, outline.clone(), bytes);
        outline
    }
}

impl Default for Caches {
    fn default() -> Caches {
        Caches::within(MAX_OUTLINE_BYTES, MAX_LAYOUT_BYTES)
    }
}

/// The bytes that each of `parts` caches may keep of the `most` one keeps: equal parts, and no fewer than [`MIN_SHARE_BYTES`].
fn part_of(most: usize, parts: usize) -> usize {
    (most / parts.max(1)).max(MIN_SHARE_BYTES)
}

/// The bytes a layout holds: its lists at the room they were given, and the words of its notes.
fn laid_bytes(laid: &Laid) -> usize {
    let letters = |glyph: &PlacedGlyph| if let Drawn::Cluster(letters) = &glyph.drawn { letters.len().saturating_add(ARC_COUNTS) } else { 0 };
    let run =
        |run: &GlyphRun| run.glyphs.iter().map(letters).fold(run.glyphs.capacity().saturating_mul(size_of::<PlacedGlyph>()), usize::saturating_add);
    let line = |line: &Line| {
        let runs = line.runs.capacity().saturating_mul(size_of::<GlyphRun>());
        let decorations = line.decorations.capacity().saturating_mul(size_of::<diacraft_text::Decoration>());
        line.runs.iter().chain(line.bullet.iter()).map(run).fold(runs.saturating_add(decorations), usize::saturating_add)
    };
    let words = |note: &Note| match note {
        Note::StandIn { requested, used } => requested.capacity().saturating_add(used.capacity()),
        Note::FaceFailed { family } => family.capacity(),
        _ => 0,
    };
    let lists = laid.lines.capacity().saturating_mul(size_of::<Line>()).saturating_add(laid.notes.capacity().saturating_mul(size_of::<Note>()));
    let held = size_of::<Laid>().saturating_add(lists);
    laid.lines.iter().map(line).chain(laid.notes.iter().map(words)).fold(held, usize::saturating_add)
}

/// The bytes a layout's input holds: its list of runs at the room it was given, the text of each at its capacity, and each format once,
/// counted for the first run that names it.
fn input_bytes(input: &LayoutInput) -> usize {
    let mut counted = HashSet::new();
    let list = input.runs.capacity().saturating_mul(size_of::<Run>()).saturating_add(size_of::<Vec<Run>>() + ARC_COUNTS);
    input.runs.iter().fold(list, |sum, run| {
        let char_format = if counted.insert(Arc::as_ptr(&run.char).addr()) { char_bytes(&run.char) } else { 0 };
        let para_format = if counted.insert(Arc::as_ptr(&run.para).addr()) { para_bytes(&run.para) } else { 0 };
        sum.saturating_add(run.text.capacity()).saturating_add(char_format).saturating_add(para_format)
    })
}

/// The bytes a character format holds behind its [`Arc`].
fn char_bytes(format: &CharFormat) -> usize {
    let names = [&format.font, &format.asian_font, &format.complex_font, &format.lang];
    names.iter().fold(size_of::<CharFormat>() + ARC_COUNTS, |sum, name| sum.saturating_add(name.capacity()))
}

/// The bytes a paragraph format holds behind its [`Arc`].
fn para_bytes(format: &ParaFormat) -> usize {
    let tabs = format.tabs.capacity().saturating_mul(size_of::<TabStop>());
    let names = format.bullet_font.capacity().saturating_add(format.bullet_string.capacity());
    (size_of::<ParaFormat>() + ARC_COUNTS).saturating_add(tabs).saturating_add(names)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/render/src/lettering/text/caches/tests.rs"]
mod tests;
