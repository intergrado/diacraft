//! A copy of a line pattern's tile bent to its line: what lies along the tile lies along the line, round its corners too, and what lies beside it stays as far to that side.

use kurbo::{Affine, BezPath, PathEl, Point, Rect};

use super::leg::Leg;
use super::polyline::Polyline;
use super::{Part, Why, is_within_reach};

/// Two places closer than this are one, in paper inches.
const SAME_POINT: f64 = 1.0e-12;

/// A copy of a line pattern's tile bent to its line: what lies along the tile lies along the line, round its corners too, and what lies beside it stays as far to that side.
pub(super) struct Bend<'l> {
    pub(super) line: &'l Polyline,
    /// The box of the tile that is laid: its left side at `from` along the line, its middle on the line.
    pub(super) frame: Rect,
    pub(super) from: f64,
    /// Paper inches to a unit of the tile, along the line and across it.
    pub(super) scale: (f64, f64),
    /// How true a curve of the tile is followed, in paper inches.
    pub(super) tolerance: f64,
    /// The stretch of the line that the copy is cut to.
    pub(super) leg: Leg,
}

/// A path of the tile with its curves made straight pieces: the points of each subpath, and whether it closes.
pub(super) type Flat = Vec<(Vec<Point>, bool)>;

impl Bend<'_> {
    /// The shapes `parts` of the tile on paper. `room` is how many points may still be made; each one made takes from it.
    pub(super) fn parts(&self, parts: &[Part], room: &mut usize) -> Result<Vec<Part>, Why> {
        let mut out = Vec::with_capacity(parts.len());
        for part in parts {
            let fill = self.laid(self.flat(&part.fill, room)?.into_iter().map(|(points, _)| (self.leg.outline(points), true)), room)?;
            let stroke = self.laid(self.flat(&part.stroke, room)?.into_iter().flat_map(|(points, closed)| self.leg.strokes(points, closed)), room)?;
            if !(fill.is_empty() && stroke.is_empty()) {
                out.push(Part { fill, stroke, ..*part });
            }
        }
        Ok(out)
    }

    /// `path` of the tile as straight pieces, each point a length along the line (`x`) and a distance to its left (`y`).
    fn flat(&self, path: &BezPath, room: &mut usize) -> Result<Flat, Why> {
        let (along, across) = self.scale;
        let to_line = Affine::new([along, 0.0, 0.0, across, self.from - self.frame.x0 * along, -self.frame.center().y * across]);
        let path = to_line * path.clone();
        // A curve is flattened to the more pieces the larger it is, whatever room there is.
        if !(path.is_empty() || path.is_finite() && is_within_reach(path.control_box())) {
            return Err(Why::Unusable);
        }
        let mut out: Flat = Vec::new();
        for el in path.elements().iter().copied() {
            let mut made = 1usize;
            // What follows a closed subpath with no move of its own is one from the same point.
            if let Some((points, true)) = out.last()
                && !matches!(el, PathEl::MoveTo(_))
            {
                let start = points.first().copied();
                out.extend(start.map(|p| (vec![p], false)));
            }
            match (el, out.last_mut()) {
                (PathEl::MoveTo(p), _) => out.push((vec![p], false)),
                (PathEl::LineTo(p), Some((points, _))) => points.push(p),
                (PathEl::ClosePath, Some((_, closed))) => *closed = true,
                (_, None) => {}
                (_, Some((points, _))) => {
                    let Some(last) = points.last().copied() else { continue };
                    kurbo::flatten([PathEl::MoveTo(last), el], self.tolerance, |piece| {
                        made = made.saturating_add(1);
                        if let PathEl::LineTo(p) = piece
                            && made <= *room
                        {
                            points.push(p);
                        }
                    });
                }
            }
            *room = room.checked_sub(made).ok_or(Why::TooMany)?;
        }
        Ok(out)
    }

    /// The subpaths `flat` on paper, laid along the line.
    fn laid(&self, flat: impl Iterator<Item = (Vec<Point>, bool)>, room: &mut usize) -> Result<BezPath, Why> {
        let mut out = BezPath::new();
        for (points, closed) in flat {
            let mut last: Option<Point> = None;
            let mut put = |p: Point| {
                *room = room.checked_sub(1).ok_or(Why::TooMany)?;
                match last {
                    None => out.move_to(p),
                    Some(before) if before.distance(p) > SAME_POINT => out.line_to(p),
                    Some(_) => return Ok(()),
                }
                last = Some(p);
                Ok(())
            };
            let back = points.first().copied().filter(|_| closed);
            for (a, b) in points.iter().copied().zip(points.iter().copied().skip(1).chain(back)) {
                self.line.lay(a, b, &mut put)?;
            }
            match last {
                Some(_) if closed => out.close_path(),
                // A piece of no length is a dot under a round cap.
                Some(p) if points.len() > 1 && matches!(out.elements().last(), Some(PathEl::MoveTo(_))) => out.line_to(p),
                _ => {}
            }
        }
        Ok(out)
    }
}
