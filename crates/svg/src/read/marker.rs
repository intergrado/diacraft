//! A `marker` element read for the line that names it (SVG 2, 13.7): its tile, how it turns and scales, and the point that stands on
//! the vertex.

use std::f64::consts::PI;
use std::str::FromStr as _;

use diacraft_container::xml::El;
use kurbo::{Affine, Point, Rect, Shape as _, Vec2};
use svgtypes::Angle;

use super::error::ReadError;
use super::geometry::Frame;
use super::scene::Item;
use super::tidy;
use super::values::{Measure, affine, bounded, length, numbers};
use super::vertex::Vertex;
use super::viewport::{self, Viewport};

/// The side of the tile of a marker that gives none, in its own units.
const TILE: f64 = 3.0;
/// How far past its tile a mark may reach, as a share of the tile's side, before cutting it would have been visible enough to say.
const LITTLE: f64 = 0.25;
/// How near to its tile's edge a mark counts as outside it.
const ON_EDGE: f64 = 1.0e-6;

/// A marker read.
pub(super) struct Marker {
    /// The tile, `markerWidth` by `markerHeight`.
    size: (f64, f64),
    /// `markerUnits`: the mark is scaled by the width of the line.
    by_stroke: bool,
    orient: Orient,
    /// From the marker's own units to the tile, as `viewBox` and `preserveAspectRatio` fit them.
    view: Affine,
    /// The point that stands on the vertex, in the tile.
    anchor: Point,
    /// What percentages in the drawing are of.
    content: (f64, f64),
}

/// Where a mark's drawing lies against its tile.
pub(super) enum Fit {
    Outside,
    Inside,
    Past,
}

/// The way a marker is turned.
#[derive(Clone, Copy)]
enum Orient {
    Auto,
    AutoStartReverse,
    Fixed(f64),
}

impl Marker {
    /// The marker `el`, its percentages and letter sizes of `frame`. `None` when it draws nothing: a tile or a view box of no size.
    pub(super) fn read(el: &El, frame: Frame) -> Result<Option<Marker>, ReadError> {
        if view_box_is_flat(el) {
            return Ok(None);
        }
        let side = |name: &str, m: Measure| match el.attr(name).map(str::trim) {
            None | Some("auto") => Ok(TILE),
            Some(v) => length(v, m).filter(|n| *n >= 0.0).ok_or_else(|| malformed("an unreadable or negative size")),
        };
        let size = (side("markerWidth", frame.x())?, side("markerHeight", frame.y())?);
        if size.0 == 0.0 || size.1 == 0.0 {
            return Ok(None);
        }
        let by_stroke = match el.attr("markerUnits").map(str::trim) {
            None | Some("strokeWidth") => true,
            Some("userSpaceOnUse") => false,
            Some(_) => return Err(malformed("unreadable marker units")),
        };
        let orient = orient(el.attr("orient"))?;
        let mapped = viewport::map(el, Viewport { x: 0.0, y: 0.0, width: size.0, height: size.1 })?;
        let view = affine(mapped.map.as_coeffs()).ok_or_else(|| malformed("a view box that leads too far"))?;
        let (x, y) = viewport::reference(el, size, frame.font_size, "marker")?;
        let anchor = view * Point::new(x.unwrap_or(0.0), y.unwrap_or(0.0));
        Ok(Some(Marker { size, by_stroke, orient, view, anchor, content: mapped.size }))
    }

    /// What the mark is scaled by on a line `width` wide: 0 draws none.
    pub(super) fn scale(&self, width: f64) -> f64 {
        if self.by_stroke { width } else { 1.0 }
    }

    /// The turn of the mark at `vertex`, in radians; `start` when `marker-start` names it there.
    pub(super) fn turn(&self, vertex: &Vertex, start: bool) -> f64 {
        match self.orient {
            Orient::Auto => vertex.direction(),
            Orient::AutoStartReverse => vertex.direction() + if start { PI } else { 0.0 },
            Orient::Fixed(angle) => angle,
        }
    }

    /// From the marker's own units to the user units of the line: at `at`, turned, scaled, with the reference point there.
    pub(super) fn placement(&self, at: Point, turn: f64, scale: f64) -> Affine {
        Affine::translate(at.to_vec2()) * Affine::rotate(turn) * Affine::scale(scale) * Affine::translate(-self.anchor.to_vec2()) * self.view
    }

    /// What the lengths of the drawing in the marker are measured against, with letters of `font_size`.
    pub(super) fn frame(&self, font_size: f64) -> Frame {
        Frame { width: self.content.0, height: self.content.1, font_size }
    }

    /// Where `items`, in viewport pixels, lie against the tile; `back` takes viewport pixels to the marker's own units.
    pub(super) fn fit(&self, items: &[Item], back: Affine) -> Fit {
        let tile = self.view.inverse().transform_rect_bbox(Rect::new(0.0, 0.0, self.size.0, self.size.1));
        let Some(drawn) = items.iter().filter_map(|item| shown(item, back)).reduce(|a, b| a.union(b)) else { return Fit::Inside };
        let apart = |low: f64, high: f64, tile_low: f64, tile_high: f64| high <= tile_low + ON_EDGE || low >= tile_high - ON_EDGE;
        if apart(drawn.x0, drawn.x1, tile.x0, tile.x1) || apart(drawn.y0, drawn.y1, tile.y0, tile.y1) {
            return Fit::Outside;
        }
        let room = Vec2::new(tile.width(), tile.height()) * LITTLE;
        let near = tile.inflate(room.x, room.y);
        if tidy::holds(near, drawn) { Fit::Inside } else { Fit::Past }
    }
}

/// The box of what `item` draws in the marker's own units, its line's half width among it.
fn shown(item: &Item, back: Affine) -> Option<Rect> {
    match item {
        Item::Shape(shape) => {
            let b = (back * shape.path.clone()).bounding_box();
            let grow = shape.paint.line.as_ref().map_or(0.0, |line| line.width / 2.0 * back.determinant().abs().sqrt());
            Some(b.inflate(grow, grow))
        }
        Item::Text(_) => tidy::bounds(item).map(|b| back.transform_rect_bbox(b)),
        Item::Group(group) => group.items.iter().filter_map(|item| shown(item, back)).reduce(|a, b| a.union(b)),
    }
}

/// Whether the `viewBox` has no width or no height, which draws nothing (SVG 2).
fn view_box_is_flat(el: &El) -> bool {
    let sides = el.attr("viewBox").and_then(|v| numbers(v, 4));
    sides.is_some_and(|n| n.len() == 4 && n.iter().skip(2).any(|side| *side == 0.0))
}

/// `orient`: a number of degrees or an angle with its unit, `auto` or `auto-start-reverse`; 0 when absent.
fn orient(value: Option<&str>) -> Result<Orient, ReadError> {
    Ok(match value.map(str::trim) {
        None | Some("") => Orient::Fixed(0.0),
        Some("auto") => Orient::Auto,
        Some("auto-start-reverse") => Orient::AutoStartReverse,
        Some(v) => {
            let degrees = Angle::from_str(v).ok().and_then(|a| bounded(a.to_degrees()));
            Orient::Fixed(degrees.ok_or_else(|| malformed("an unreadable angle"))?.to_radians())
        }
    })
}

fn malformed(what: &'static str) -> ReadError {
    ReadError::Malformed { element: "marker", what }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/svg/src/read/marker/tests.rs"]
mod tests;
