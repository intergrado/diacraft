//! A line pattern's tile at its size on a line, and the copies of it that the line takes.

use kurbo::{Affine, BezPath, Point, Rect, Vec2};

use super::bend::Bend;
use super::leg::Leg;
use super::polyline::{Polyline, polylines};
use super::{Along, Laid, Tile, Why, is_within_reach};
use crate::frames::limits::{MAX_PATTERN_COPIES, MAX_PATTERN_PIECES};

/// A line pattern's tile at its size on a line.
#[derive(Debug)]
pub(crate) struct OnLine<'t> {
    tile: &'t Tile,
    along: Along,
    /// Paper inches to a unit of the tile.
    unit: f64,
}

impl<'t> OnLine<'t> {
    /// The tile of a pattern of `mode` (how it covers a line, and whether it is scaled) on a line `thickness` paper inches thick. A scaled pattern has its own size under the page's scale; any
    /// other is sized so that its box is as high as the line is thick.
    pub(crate) fn of(tile: &'t Tile, (along, scaled): (Along, bool), page_scale: f64, thickness: f64) -> Result<OnLine<'t>, Why> {
        let unit = match tile.frame.height() {
            _ if scaled => page_scale,
            height if height > 0.0 => thickness / height,
            // Nothing can be as high as the line is thick by a height of nothing: the piece keeps its size.
            _ => tile.own_scale,
        };
        let length = tile.frame.width() * unit;
        let off = tile.reach - tile.frame.center().to_vec2();
        if !(unit.is_finite() && unit > 0.0 && length.is_finite() && length > 0.0 && is_within_reach(off.scale_from_origin(unit))) {
            return Err(Why::Unusable);
        }
        Ok(OnLine { tile, along, unit })
    }

    /// The copies along `path` (paper inches), counted before any is made: each subpath takes as many as its whole length holds, to the nearest whole number, spread evenly over it from end to
    /// end, whatever corners it has. `tolerance` is how true the path and the curves of a bent copy are followed, in paper inches, and `room` how many points the bent copies may still have;
    /// each one made takes from it, whatever comes of the line.
    pub(crate) fn copies(&self, path: &BezPath, tolerance: f64, room: &mut usize) -> Result<Vec<Laid>, Why> {
        let mut lines = polylines(path, tolerance)?;
        if lines.is_empty() {
            return Err(Why::NoLength);
        }
        if self.along == Along::Bent {
            lines.iter_mut().for_each(Polyline::part_at_corners);
        }
        let count = |line: &Polyline| match self.along {
            Along::Stretched => 1.0,
            // A line of less than half a copy has nothing on top of it, and its own look alone.
            Along::OnTop => (line.length() / self.length()).round(),
            Along::Bent | Along::Tiled => (line.length() / self.length()).round().max(1.0),
        };
        let total: f64 = lines.iter().map(count).sum();
        if !total.is_finite() || total > MAX_PATTERN_COPIES as f64 || total * self.tile.rows_each() as f64 > MAX_PATTERN_PIECES as f64 {
            return Err(Why::TooMany);
        }
        let mut out = Vec::new();
        for line in &lines {
            let count = count(line);
            let share = line.length() / count;
            for c in 0..count as usize {
                let from = c as f64 * share;
                match self.along {
                    // A copy that covers the whole of a closed line is on no one side of it.
                    Along::Tiled | Along::OnTop if count > 1.0 || !line.closes() => out.extend(self.turned(line, from, from + share)),
                    _ => out.push(self.bent(line, from, from + share, tolerance, room)?),
                }
            }
        }
        // A line may be too short for a copy on top of it. One whose every leg is shorter than its gaps would be drawn by nothing.
        let blank = |copy: &Laid| matches!(copy, Laid::Bent(parts) if parts.is_empty() && !self.tile.parts.is_empty());
        let nothing = out.iter().all(blank);
        if nothing && self.along != Along::OnTop { Err(Why::NoLength) } else { Ok(out) }
    }

    /// The length of line a copy has at its own size, in paper inches.
    pub(super) fn length(&self) -> f64 {
        self.tile.frame.width() * self.unit
    }

    /// The copy for the share of the line from `from` to `to`, moved and turned as a whole: in the middle of its share, at its own size, or as short as the share is. It lies on the chord of
    /// its share, or where the line turns by a corner in it, on the leg its middle is on, and may stand out past the corner. `None` for a share with no way to run.
    fn turned(&self, line: &Polyline, from: f64, to: f64) -> Option<Laid> {
        let along = self.unit * ((to - from) / self.length()).min(1.0);
        let (a, b, middle) = (line.at(from), line.at(to), line.at((from + to) / 2.0));
        let (middle, u) = match way(a, b) {
            Some(u) if !line.turns_within(from, to) => (if self.along == Along::OnTop { middle } else { a.midpoint(b) }, u),
            _ => (middle, line.way_at((from + to) / 2.0)?),
        };
        Some(Laid::Whole(self.place(middle, u, along)))
    }

    /// The gap that copies bent to a line leave on each side of a corner, in paper inches: half the height of the piece, so that the ends of two legs at a right angle meet and do not cross.
    fn gap(&self) -> f64 {
        self.tile.frame.height() / 2.0 * self.unit
    }

    /// The copy for the share of the line from `from` to `to`, as long as it and bent to the line there. One that lies along a straight edge is moved and turned as a whole. One copy bent to its
    /// line is cut at each corner, clear of the gap there; the one copy that covers a whole line in any other mode turns the corners.
    fn bent(&self, line: &Polyline, from: f64, to: f64, tolerance: f64, room: &mut usize) -> Result<Laid, Why> {
        let (frame, reach) = (self.tile.frame, self.tile.reach);
        let along = (to - from) / frame.width();
        let off = (reach.y0 - frame.center().y).abs().max((reach.y1 - frame.center().y).abs()) * self.unit;
        let (left, right) = (from + (reach.x0 - frame.x0) * along, from + (reach.x1 - frame.x0) * along);
        if !is_within_reach(Rect::new(left, -off, right, off)) {
            return Err(Why::Unusable);
        }
        let middle = (from + to) / 2.0;
        let whole = self.along != Along::Bent || line.leg_at(left).clear_of(self.gap()).covers(left, right);
        if whole
            && line.is_straight(left, right, off)
            && let Some(u) = line.way_at(middle)
        {
            return Ok(Laid::Whole(self.place(line.at(middle), u, along)));
        }
        let on = |leg: Leg| Bend { line, frame, from, scale: (along, self.unit), tolerance, leg };
        if self.along != Along::Bent {
            return on(Leg::ALL).parts(&self.tile.parts, room).map(Laid::Bent);
        }
        let (mut parts, mut s) = (Vec::new(), left);
        loop {
            // Each leg has its price, whatever is on it.
            *room = room.checked_sub(1).ok_or(Why::TooMany)?;
            let leg = line.leg_at(s);
            let clear = leg.clear_of(self.gap());
            if clear.meets(left, right) {
                parts.extend(on(clear).parts(&self.tile.parts, room)?);
            }
            if leg.to >= right {
                return Ok(Laid::Bent(parts));
            }
            s = leg.to;
        }
    }

    /// The transform of the tile's frame to paper for a copy whose box has its middle at `middle` and runs along the unit vector `u`, `along` paper inches to a unit of the tile.
    fn place(&self, middle: Point, u: Vec2, along: f64) -> Affine {
        let (n, centre) = (Vec2::new(-u.y, u.x), self.tile.frame.center());
        let origin = middle - u * (along * centre.x) - n * (self.unit * centre.y);
        Affine::new([u.x * along, u.y * along, n.x * self.unit, n.y * self.unit, origin.x, origin.y])
    }
}

/// The unit vector of the way from `a` to `b`; `None` for two places that are one.
fn way(a: Point, b: Point) -> Option<Vec2> {
    let way = b - a;
    (way.hypot() > 1.0e-12).then(|| way.normalize())
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/render/src/painting/fill/custom_pattern/on_line/tests.rs"]
mod tests;
