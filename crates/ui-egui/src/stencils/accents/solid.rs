//! Which closed parts of a drawing are filled with the tile's ink.

use super::super::drawing::{Drawing, Part, Slot};
use crate::edit::geom::{P, bounds_of, overlap};
use crate::edit::scene::{Cover, Tone};

/// The closed parts, by their place among the figure's areas, that the page fills with a near-black or with the colour of one of the drawing's own lines. **A part with something lighter or
/// words on it keeps its outline**, and so does one with another filled part of its shape in its box (a hole, or a ring in a ring): there the outlines tell more. **A drawing with any other
/// colour has none**: it is a picture, and one black part of it would be a blot.
pub(super) fn solids(drawing: &Drawing<'_>) -> Vec<usize> {
    let tone = |part: &Part<'_>| if part.filled { tone_of(part.item.dress.cover) } else { None };
    if !drawing.parts.iter().filter_map(tone).any(|tone| !tone.is_light()) {
        return Vec::new();
    }
    let lines = drawing.line_tones();
    let is_ink = |tone: Tone| tone.is_near_black() || (!tone.is_light() && lines.iter().any(|(_, line)| line.is(tone)));
    let other = |part: &Part<'_>| match part.item.dress.cover {
        Cover::Solid(tone) => !tone.is_paper() && !is_ink(tone),
        Cover::Mixed => true,
        Cover::Clear => false,
    };
    if drawing.parts.iter().filter(|part| part.filled).any(other) {
        return Vec::new();
    }
    let boxes: Vec<Option<(P, P)>> = drawing.parts.iter().map(|part| bounds_of(part.path.iter())).collect();
    let light_line = |part: &Part<'_>| part.ink.line && lines.iter().any(|(id, line)| *id == part.item.id && line.is_light());
    let lighter = |part: &Part<'_>| tone(part).is_some_and(Tone::is_light) || light_line(part);
    let mut solid = Vec::new();
    for (at, part) in drawing.parts.iter().enumerate() {
        let (Slot::Area(area), Some(Some(here))) = (part.slot, boxes.get(at)) else { continue };
        if !tone(part).is_some_and(is_ink) {
            continue;
        }
        let meets = |other: usize| boxes.get(other).copied().flatten().is_some_and(|there| overlap(*here, there));
        let others = || drawing.parts.iter().enumerate().filter(move |(other, _)| *other != at);
        let has_hole = others().any(|(other, beside)| beside.filled && beside.item.id == part.item.id && meets(other));
        let is_under = others().any(|(other, over)| other > at && lighter(over) && meets(other));
        let has_words = || drawing.said().iter().any(|said| overlap(*here, (said.lo, said.hi)));
        if !has_hole && !is_under && !has_words() {
            solid.push(area);
        }
    }
    solid
}

/// The colour of a fill of one colour.
pub(super) fn tone_of(cover: Cover) -> Option<Tone> {
    match cover {
        Cover::Solid(tone) => Some(tone),
        Cover::Clear | Cover::Mixed => None,
    }
}
