//! Which closed parts of a drawing get a pale tint of the tile's ink: the coloured ones of a figure whose other parts are white.

use super::super::Figure;
use super::super::drawing::{Drawing, Part, Slot};
use super::solid::tone_of;
use crate::edit::geom::{P, inside_polygon};
use crate::edit::scene::{Cover, Tone};

/// How far apart on the wheel, 0 to 1, two colours may stand to be of one hue.
const ONE_HUE: f64 = 0.05;

/// The closed parts, by their place among the figure's areas, that the page fills with a colour where **the whole drawing has one hue** and other closed parts stand beside them with none
/// (the two sets of a Venn diagram, of which one part is meant). A grey is no hue. A drawing with something lighter, or words, on a coloured part has none. **Sets that are all meant** are all tinted
/// ([`panes`]).
pub(super) fn tinted(drawing: &Drawing<'_>, figure: &Figure) -> Vec<usize> {
    if let Some(all) = panes(drawing) {
        return all;
    }
    let Some(coloured) = coloured(drawing) else { return Vec::new() };
    let inner = |area: usize| {
        let (points, _) = figure.areas.get(area)?;
        let (fill, triangles) = figure.area_fill(area)?;
        Some((points, middle(fill, triangles)?))
    };
    let on_one = |p: P| coloured.iter().any(|(_, area)| figure.areas.get(*area).is_some_and(|(points, _)| inside_polygon(points, p)));
    if coloured.is_empty() || drawing.said().iter().any(|said| on_one(drawing.fitted(((said.lo.0 + said.hi.0) / 2.0, (said.lo.1 + said.hi.1) / 2.0))))
    {
        return Vec::new();
    }
    let is_coloured = |area: usize| coloured.iter().any(|(_, one)| *one == area);
    let beside = |white: usize| {
        inner(white)
            .is_some_and(|(points, at)| !on_one(at) && coloured.iter().filter_map(|(_, one)| inner(*one)).all(|(_, at)| !inside_polygon(points, at)))
    };
    let whites = drawing.parts.iter().filter_map(|part| if let Slot::Area(area) = part.slot { Some(area) } else { None });
    if whites.filter(|area| !is_coloured(*area)).any(beside) { coloured.into_iter().map(|(_, area)| area).collect() } else { Vec::new() }
}

/// All parts of a drawing of see-through panes, two or more, that are closed and of one colour: such a fill is meant to be seen with what it lies on, and with no white part beside it the outlines
/// alone would say that nothing is filled.
fn panes(drawing: &Drawing<'_>) -> Option<Vec<usize>> {
    let first = drawing.parts.first().and_then(|part| tone_of(part.item.dress.cover)).filter(|tone| tone.hue().is_some() && !tone.is_near_black())?;
    let pane = |part: &Part<'_>| match part.slot {
        Slot::Area(area) if part.filled && part.item.dress.see_through && tone_of(part.item.dress.cover) == Some(first) => Some(area),
        _ => None,
    };
    let panes: Vec<usize> = drawing.parts.iter().map(pane).collect::<Option<_>>()?;
    (panes.len() > 1).then_some(panes)
}

/// The parts filled with a colour, by their place in the drawing and among the figure's areas. `None` where the drawing has a near-black fill, a grey, a hatch or a second hue, or something
/// lighter lies on one of them.
fn coloured(drawing: &Drawing<'_>) -> Option<Vec<(usize, usize)>> {
    let mut first: Option<f64> = None;
    let mut found = Vec::new();
    for (at, part) in drawing.parts.iter().enumerate().filter(|(_, part)| part.filled) {
        let tone = match part.item.dress.cover {
            Cover::Mixed => return None,
            Cover::Solid(tone) if !tone.is_paper() => tone,
            Cover::Solid(_) | Cover::Clear => continue,
        };
        let hue = tone.hue().filter(|_| !tone.is_near_black())?;
        let apart = first.map_or(0.0, |first| (first - hue).abs().min(1.0 - (first - hue).abs()));
        if apart > ONE_HUE {
            return None;
        }
        first = first.or(Some(hue));
        if let Slot::Area(area) = part.slot {
            found.push((at, area));
        }
    }
    let lines = if found.is_empty() { Vec::new() } else { drawing.line_tones() };
    let lighter = |part: &Part<'_>| {
        (part.filled
            && tone_of(part.item.dress.cover).is_some_and(Tone::is_light)
            && !found.iter().any(|(at, _)| drawing.parts.get(*at).is_some_and(|one| std::ptr::eq(one, part))))
            || (part.ink.line && lines.iter().any(|(id, line)| *id == part.item.id && line.is_light()))
    };
    let covered = |at: usize, path: &[P]| {
        let on = |over: &Part<'_>| {
            over.path.first().zip(over.path.get(1)).is_some_and(|(a, b)| inside_polygon(path, ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0)))
        };
        drawing.parts.iter().skip(at.saturating_add(1)).any(|over| lighter(over) && on(over))
    };
    let clear = found.iter().all(|(at, _)| drawing.parts.get(*at).is_some_and(|part| !covered(*at, part.path)));
    clear.then_some(found)
}

/// A point inside the polygon `points` cut into `triangles`: the middle of the largest of them.
fn middle(points: &[P], triangles: &[[usize; 3]]) -> Option<P> {
    let corners = |t: &[usize; 3]| Some([*points.get(t[0])?, *points.get(t[1])?, *points.get(t[2])?]);
    let size = |[a, b, c]: &[P; 3]| ((b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)).abs();
    let largest = triangles.iter().filter_map(corners).max_by(|one, other| size(one).total_cmp(&size(other)))?;
    Some((largest.iter().map(|p| p.0).sum::<f64>() / 3.0, largest.iter().map(|p| p.1).sum::<f64>() / 3.0))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/stencils/accents/tint/tests.rs"]
mod tests;
