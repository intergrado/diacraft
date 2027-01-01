//! What a line is painted with (a line's gradient is a fill's gradient on the stroke): a colour or a
//! gradient with the transform that lays it over the box of the line's path, or the nested rectangles of a rectangular gradient (and of one
//! along the path) painted inside the outline of what is stroked. One value paints every piece of a line: its shaft, its bands and its ends.

use std::cell::Cell;
use std::num::NonZeroUsize;

use craft_geom::{FillRule, PathData};
use craft_pathops::{try_unite_all_with, with_limits};
use diacraft_color::Rgba;
use kurbo::{Affine, BezPath, Rect, Size, Stroke, StrokeOpts};

use crate::cells::style::LineLook;
use crate::frames::limits::{MAX_SILHOUETTE_ELEMENTS, WORK_PER_SILHOUETTE_ELEMENT};
use crate::painting::effects::outline_limits;
use crate::painting::fill::custom_pattern::{Laid, Tile};
use crate::painting::fill::gradient::{self, GradFill};
use crate::painting::line::ends::Ends;
use crate::painting::line::points;
use crate::painting::target::{Paint, Target};

/// Paper inches are made thousandths of an inch for the union of an outline, which `craft_pathops` refits to a hundredth of its units.
const WORK_SCALE: f64 = 1000.0;

/// What a line is painted with.
#[derive(Clone)]
pub(crate) enum LinePaint {
    /// A colour, or a gradient whose own geometry `transform` takes to paper inches.
    Paint { paint: Paint, transform: Affine },
    /// The nested rectangles of a rectangular gradient, cut to the outline of what is painted.
    Bands(Bands),
}

/// The rectangles of a rectangular gradient on a line, and how its outlines are made.
#[derive(Clone)]
pub(crate) struct Bands {
    /// Outermost first, in a unit square.
    rects: Vec<(Rect, Rgba)>,
    /// Takes that square to paper inches.
    unit_to_paper: Affine,
    /// How true the outline of a pen is made, in paper inches.
    tolerance: f64,
    /// Set when an outline was past the limits of its union and was painted in the outermost colour.
    flat: Cell<bool>,
}

impl LinePaint {
    pub(crate) fn solid(color: Rgba) -> LinePaint {
        LinePaint::Paint { paint: Paint::Solid(color), transform: Affine::IDENTITY }
    }

    /// What `line` is painted with. A gradient is laid over `path_box`, the box of the line's path in paper inches, in the page's frame;
    /// `tolerance` is how true the outline of a pen is made for the rectangles that are cut to it.
    pub(crate) fn of(line: &LineLook, path_box: Rect, tolerance: f64) -> LinePaint {
        let Some(spec) = &line.gradient else {
            return LinePaint::solid(line.color);
        };
        // A level or upright line has no box to lay a radial or rectangular gradient in, but for the noise of rounding: it keeps the first
        // colour. A linear gradient runs along the length of such a line.
        let (w, h) = (path_box.width(), path_box.height());
        let level = spec.dir != 0 && w.min(h) <= w.max(h) * gradient::NO_EXTENT;
        let laid = if level { Rect::from_origin_size(path_box.origin(), Size::ZERO) } else { path_box };
        match gradient::build(spec, laid, Affine::IDENTITY) {
            GradFill::Paint { paint, paint_transform } => LinePaint::Paint { paint, transform: paint_transform },
            GradFill::Flat(color) => LinePaint::solid(color),
            GradFill::Bands { rects, unit_to_paper } => LinePaint::Bands(Bands { rects, unit_to_paper, tolerance, flat: Cell::new(false) }),
        }
    }

    /// The units of work a line costs past what a plain colour does: for a rectangular gradient the outline of each piece is made and united,
    /// and its rectangles are painted. So it grows with the pieces of the path and its `dashes`, over the `strokes` of the shaft and the `ends`.
    pub(crate) fn work(&self, shaft: &BezPath, dashes: u64, strokes: u64, ends: Option<&Ends>) -> u64 {
        let along = (shaft.elements().len() as u64).saturating_add(dashes.saturating_mul(2)).saturating_mul(strokes);
        let (marks, parts) = ends.map_or((0, 0), |e| {
            let ends = [&e.fill, &e.fill_even_odd, &e.strokes].into_iter().chain(e.parts.iter().flat_map(|p| [&p.fill, &p.stroke]));
            (ends.map(|path| path.elements().len() as u64).fold(0, u64::saturating_add), 3 + 2 * e.parts.len() as u64)
        });
        self.cost(strokes.saturating_add(parts), along.saturating_add(marks))
    }

    /// [`LinePaint::work`] of the `copies` of a tile of a custom line pattern.
    pub(crate) fn tile_work(&self, tile: &Tile, copies: &[Laid]) -> u64 {
        let elements = copies.iter().map(|copy| copy.elements(tile) as u64).fold(0, u64::saturating_add);
        self.cost((2 * tile.parts.len() as u64).saturating_mul(copies.len() as u64), elements)
    }

    /// What `pieces` outlines of `elements` pieces of path cost.
    fn cost(&self, pieces: u64, elements: u64) -> u64 {
        match self {
            LinePaint::Paint { .. } => 0,
            LinePaint::Bands(bands) => {
                pieces.saturating_mul(bands.rects.len() as u64).saturating_add(elements.saturating_mul(WORK_PER_SILHOUETTE_ELEMENT))
            }
        }
    }

    /// Whether a piece was painted in one colour, because its outline was past the limits.
    pub(crate) fn fell_flat(&self) -> bool {
        matches!(self, LinePaint::Bands(bands) if bands.flat.get())
    }

    /// Strokes `path` (paper inches) with `pen`.
    pub(crate) fn stroke<T: Target>(&self, canvas: &mut T, path: &BezPath, pen: &Stroke) {
        match self {
            LinePaint::Paint { paint, transform } => canvas.stroke_with_paint_transform(path, pen, paint, *transform),
            LinePaint::Bands(bands) => match outline(path, pen, bands.tolerance) {
                Some(outline) => cut_bands(canvas, &outline, bands),
                None => canvas.stroke(path, pen, &fall_back(bands)),
            },
        }
    }

    /// Fills `path` (paper inches), by the odd-crossings rule when `even_odd`.
    pub(crate) fn fill<T: Target>(&self, canvas: &mut T, path: &BezPath, even_odd: bool) {
        match self {
            LinePaint::Paint { paint, transform } if *transform == Affine::IDENTITY => canvas.fill(path, paint, even_odd),
            LinePaint::Paint { paint, transform } => canvas.fill_with_paint_transform(path, paint, even_odd, *transform),
            // A clip is by the odd-crossings rule: a path filled by the winding rule is united first, so that no hole is cut where it lies
            // over itself.
            LinePaint::Bands(bands) => {
                let clip = if even_odd { Some(path.clone()) } else { united(path) };
                match clip {
                    Some(clip) => cut_bands(canvas, &clip, bands),
                    None => canvas.fill(path, &fall_back(bands), even_odd),
                }
            }
        }
    }
}

/// The rectangles of `bands` inside `clip`. A colour that is see-through is laid once at each point, so the rectangles are rings then. Opaque ones
/// reach under the next one and no further, so that the edge of a line has the colour of its place.
fn cut_bands<T: Target>(canvas: &mut T, clip: &BezPath, bands: &Bands) {
    if !clip.is_empty() {
        let see_through = bands.rects.iter().any(|(_, color)| color.a != u8::MAX);
        let hole = NonZeroUsize::new(if see_through { 1 } else { 2 });
        // A line is centred on the box's own edge, so half of its width lies outside the box.
        gradient::paint_bands(canvas, clip, &bands.rects, bands.unit_to_paper, (true, hole));
    }
}

/// The one colour a piece past the limits is painted in, the outermost one, and notes that it was.
fn fall_back(bands: &Bands) -> Paint {
    bands.flat.set(true);
    Paint::Solid(bands.rects.first().map_or(Rgba::TRANSPARENT, |(_, color)| *color))
}

/// What `pen` paints along `path` (paper inches), dashes and all, as simple figures.
fn outline(path: &BezPath, pen: &Stroke, tolerance: f64) -> Option<BezPath> {
    let (path, pen) = points::for_stroker(path, pen);
    // The outline has no fewer pieces than the path, its dashes laid out: past the limits none is made.
    if MAX_SILHOUETTE_ELEMENTS < path.elements().len() {
        return None;
    }
    united(&kurbo::stroke(path.iter(), &pen, &StrokeOpts::default(), tolerance))
}

/// `path` as the union of what it covers by the winding rule: simple figures, outsides wound one way and holes the other, so that odd
/// crossings fill the same. `None` when it is past the limits of the union.
fn united(path: &BezPath) -> Option<BezPath> {
    if path.elements().len() > MAX_SILHOUETTE_ELEMENTS {
        return None;
    }
    let to_work = Affine::scale(WORK_SCALE) * Affine::translate(-path.control_box().center().to_vec2());
    let work = PathData::from_bezpath(&(to_work * path.clone()));
    let union = with_limits(outline_limits(), || try_unite_all_with(&[(&work, FillRule::NonZero)], 0.01));
    union.ok().map(|united| to_work.inverse() * united.to_bezpath())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/render/src/painting/line/line_paint/tests.rs"]
mod tests;
