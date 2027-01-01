//! The sides of a room as the bands of walls.
//!
//! **What a room is.** A Room, an "L" Room or a "T" Room is one two-dimensional shape whose master draws two closed lines, the outside of its walls and the inside, counterclockwise, a
//! corner of the one beside each corner of the other. **A side** is the band between a stretch of the outside line and the stretch of the inside line beside it: it begins at the corner
//! where both run, ends where the first of them turns, and has the room inside on its left. Its frame's x runs along it from its begin and its y across it from the outside line, as a
//! wall's do. A room whose lines are not two such lines, or run in another way than its frame's x and y, has no sides.
//!
//! **What a held shape's cells say** ([`Side::pin`], [`Side::angle`], [`Side::thickness`]): formulas of the corners in the room's `Geometry` cells (`Sheet.<id>!Geometry1.X2`), of its
//! `PinX`, `PinY`, `LocPinX`, `LocPinY` and `Angle`, and of its flips, so that the shape goes where a move, a turn, a flip, a resize or another figure of the room takes the side.

use std::collections::BTreeSet;
use std::f64::consts::{FRAC_PI_2, PI};

use diacraft_doc::{RowKey, SectionKey, ShapeRef, SheetRef};
use diacraft_geom::GeomRow;

use super::walls::{Band, NEAR, digits};
use crate::draw::{Pose, Reader};

/// The most corners a line of a room has.
const MAX_CORNERS: usize = 64;

/// The most rows, over the shape and its master, one line of a room is read from.
const MAX_ROWS: usize = 4 * MAX_CORNERS;

/// How a side holds a shape across it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Across {
    /// In the middle of the band: a door, a window or an opening.
    Between,
    /// Against the inside line (the room's inside) or the outside one, the shape's pin so far out from it: a wall fixture.
    Against { inside: bool, out: f64 },
}

/// One straight side of a room.
#[derive(Clone, Copy, Debug)]
pub(super) struct Side {
    /// The way of the side in the room's frame: one along x or y, either way.
    way: P,
    /// The corners the outside line's stretch begins and ends at, and the inside line's.
    outside: [Corner; 2],
    inside: [Corner; 2],
}

/// A corner of a line of a room: the row of the `Geometry` section it is in, by the numbers a formula names them by, and where it is in the room's frame.
#[derive(Clone, Copy, Debug)]
struct Corner {
    section: u32,
    row: u32,
    /// The row that closes the line, for the corner it begins at: it says the same place again.
    again: Option<u32>,
    at: P,
}

type P = (f64, f64);

impl Side {
    /// The side between two stretches: `None` when they do not run one way along x or y, when no part of them runs side by side, and when the inside is not on the left.
    fn of(outside: [Corner; 2], inside: [Corner; 2]) -> Option<Side> {
        let way_of = |[a, b]: [Corner; 2]| {
            let (x, y) = (b.at.0 - a.at.0, b.at.1 - a.at.1);
            match (x.abs() > NEAR, y.abs() > NEAR) {
                (true, false) => Some((x.signum(), 0.0)),
                (false, true) => Some((0.0, y.signum())),
                _ => None,
            }
        };
        let way = way_of(outside).filter(|way| way_of(inside).as_ref() == Some(way))?;
        let side = Side { way, outside, inside };
        (side.length() > NEAR && side.depth() > NEAR).then_some(side)
    }

    /// How far a point of the room's frame is along the side's way, and how far to its left.
    fn along(&self, p: P) -> f64 {
        p.0 * self.way.0 + p.1 * self.way.1
    }

    fn left(&self, p: P) -> f64 {
        p.1 * self.way.0 - p.0 * self.way.1
    }

    /// The corner the side begins at: where both lines run.
    fn begin(&self) -> Corner {
        let [a, b] = [self.outside[0], self.inside[0]];
        if self.along(a.at) > self.along(b.at) { a } else { b }
    }

    /// The corner the side ends at: where the first of the two lines turns.
    fn end(&self) -> Corner {
        let [a, b] = [self.outside[1], self.inside[1]];
        if self.along(a.at) < self.along(b.at) { a } else { b }
    }

    fn length(&self) -> f64 {
        self.along(self.end().at) - self.along(self.begin().at)
    }

    /// The thickness of the band.
    fn depth(&self) -> f64 {
        self.left(self.inside[0].at) - self.left(self.outside[0].at)
    }

    /// Where the outside line's stretch begins and ends in the side's frame, and where the inside line's does.
    pub(super) fn stretches(&self) -> [(f64, f64); 2] {
        let from = self.along(self.begin().at);
        [self.outside, self.inside].map(|[a, b]| (self.along(a.at) - from, self.along(b.at) - from))
    }

    /// A point of the side's frame in the room's.
    pub(super) fn to_room(self, q: P) -> P {
        let (along, left) = (self.along(self.begin().at) + q.0, self.left(self.outside[0].at) + q.1);
        (along * self.way.0 - left * self.way.1, along * self.way.1 + left * self.way.0)
    }

    /// A point of the room's frame in the side's.
    pub(super) fn of_room(&self, p: P) -> P {
        (self.along(p) - self.along(self.begin().at), self.left(p) - self.left(self.outside[0].at))
    }

    /// The way of the side in the room's frame: one along x or y, either way.
    pub(super) fn way(&self) -> P {
        self.way
    }

    /// Whether the side runs along the room's y.
    pub(super) fn is_upright(&self) -> bool {
        self.way.1 != 0.0
    }

    /// The corners of the side on the axis across it, each as the cell a formula names it by in the room itself and as its number: the outside line's, then the inside line's, and with the
    /// corner a line begins at the row that closes it.
    pub(super) fn across_corners(&self) -> Vec<(String, f64)> {
        let axis = self.cross_axis();
        let corners = self.outside.into_iter().chain(self.inside);
        corners
            .flat_map(|corner| [Some(corner), corner.again.map(|row| Corner { row, ..corner })])
            .flatten()
            .map(|corner| (cell(corner, "", axis), if axis == 'X' { corner.at.0 } else { corner.at.1 }))
            .collect()
    }

    /// Where the outside line of the side is on the axis across it.
    pub(super) fn outside_at(&self) -> f64 {
        let (x, y) = self.outside[0].at;
        if self.cross_axis() == 'X' { x } else { y }
    }

    /// The side as the band of the room `id` at `at`, which stands on the page as `room` says.
    fn band(self, id: u32, at: &ShapeRef, room: &Pose) -> Band {
        let turn = self.way.1.atan2(self.way.0);
        // A mirrored room runs its sides the other way round, so the turn of the side in it counts the other way.
        let turn = if room.flip_x == room.flip_y { turn } else { -turn };
        let pose = Pose { pin: room.up(self.to_room((0.0, 0.0))), loc: (0.0, 0.0), angle: room.angle + turn, ..*room };
        let [(low, high), _] = self.stretches();
        let (length, thickness) = (self.length(), self.depth());
        // The reach of a side is the whole of its outside line: a door let go over a corner is put beside it.
        Band { id, at: at.clone(), pose, length, thickness, line_y: 0.0, stretch: ((-low).max(0.0), (high - length).max(0.0)), side: Some(self) }
    }

    /// The outside corner a held shape keeps its distance from, and whether it is the one the side ends at: **the one where the wall begins** (the walls run clockwise, so that is where the
    /// side ends), or its other end when the wall begins at the inner corner of an "L" or a "T": a wall that is moved there leaves what sits in the wall beside it where it is.
    fn anchor(&self) -> (Corner, bool) {
        let [begins, ends] = self.outside;
        let inner = self.along(self.inside[1].at) > self.along(ends.at);
        if inner { (begins, false) } else { (ends, true) }
    }

    /// Where along the side a shape let go `along` it stands: its place in the side's frame, held so that an opening (`width` wide) stays on the side, or in its middle when it is wider; and
    /// the formula of its coordinate in the frame of the room `r` (`Sheet.<id>!`): **as far from the corner of [`Side::anchor`], whatever the room's size becomes**, and held in the same way.
    fn kept(&self, r: &str, along: f64, width: Option<f64>) -> (String, f64) {
        let axis = self.axis();
        let half = width.filter(|width| width.is_finite() && *width > 0.0).map_or(0.0, |width| width * 0.5);
        let length = self.length();
        let x = along.max(half).min((length - half).max(length * 0.5));
        let ((corner, at_end), (first, last)) = (self.anchor(), self.stretches()[0]);
        let from = digits(if at_end { last - x } else { x - first });
        let sign = if self.runs_up() == at_end { '-' } else { '+' };
        let (low, high) = if self.runs_up() { (self.begin(), self.end()) } else { (self.end(), self.begin()) };
        let (corner, low, high) = (cell(corner, r, axis), cell(low, r, axis), cell(high, r, axis));
        let (more, less) = if half > 0.0 { ("+Width*0.5", "-Width*0.5") } else { ("", "") };
        (format!("MIN(MAX({corner}{sign}{from},{low}{more}),MAX({high}{less},({low}+{high})*0.5))"), x)
    }

    /// Whether the side runs up its axis.
    fn runs_up(&self) -> bool {
        self.way.0 + self.way.1 > 0.0
    }

    /// The axis of the room's frame the side runs along, and the one across it.
    fn axis(&self) -> char {
        if self.way.1 == 0.0 { 'X' } else { 'Y' }
    }

    fn cross_axis(&self) -> char {
        if self.way.1 == 0.0 { 'Y' } else { 'X' }
    }

    /// Whether the way to the left of the side is up its cross axis.
    fn left_is_up(&self) -> bool {
        self.way.0 - self.way.1 > 0.0
    }

    /// The formulas of the `PinX` and the `PinY` of a shape held `along` the side of the room `r` and `across` it, and where its pin is in the side's frame. `width` is an opening's.
    pub(super) fn pin(&self, r: &str, along: f64, width: Option<f64>, across: Across) -> ([String; 2], P) {
        let (axis, cross) = (self.axis(), self.cross_axis());
        let (run, x) = self.kept(r, along, width);
        let (outside, inside) = (cell(self.outside[0], r, cross), cell(self.inside[0], r, cross));
        let (over, y) = match across {
            Across::Between => (format!("({outside}+{inside})*0.5"), self.depth() * 0.5),
            Across::Against { inside: true, out } => {
                (format!("{inside}{}{}", if self.left_is_up() { '+' } else { '-' }, digits(out)), self.depth() + out)
            }
            Across::Against { inside: false, out } => (format!("{outside}{}{}", if self.left_is_up() { '-' } else { '+' }, digits(out)), -out),
        };
        let (px, py) = if axis == 'X' { (run, over) } else { (over, run) };
        // From the room's frame to the page's: less the local pin, flipped, turned, and put at the pin.
        let (dx, dy) = (format!("({px}-{r}LocPinX)*IF({r}FlipX,-1,1)"), format!("({py}-{r}LocPinY)*IF({r}FlipY,-1,1)"));
        let cells = [format!("{r}PinX+{dx}*COS({r}Angle)-{dy}*SIN({r}Angle)"), format!("{r}PinY+{dx}*SIN({r}Angle)+{dy}*COS({r}Angle)")];
        (cells, (x, y))
    }

    /// What an opening takes from the side as from a wall of the room's frame: its turn, and whether both its flips are turned over. **The walls run clockwise**, the one along the top from
    /// left to right, and the lower and the right one turn their openings over, so that an opening looks on one of two facing walls as it does on the other.
    fn wall(&self) -> (f64, bool) {
        match self.way {
            // The upper wall, the lower one, the right one and the left one.
            (x, _) if x < 0.0 => (0.0, false),
            (x, _) if x > 0.0 => (PI, true),
            (_, y) if y > 0.0 => (-FRAC_PI_2, true),
            _ => (FRAC_PI_2, false),
        }
    }

    /// Whether an opening on the side has both its flips turned over ([`super::flips`]).
    pub(super) fn turns_over(&self) -> bool {
        self.wall().1
    }

    /// The formula of the `Angle` of a shape on the side of the room `r`, and the number it gives while the side stands as `band` says: an opening is turned as the wall is
    /// ([`Side::wall`]), and a fixture has its back to the band. In a mirrored room the turn counts the other way, so that the picture of the shape is the mirrored one but for its
    /// own flip.
    pub(super) fn angle(&self, r: &str, band: &Pose, across: Across) -> (String, f64) {
        // The way of the side in the room, which has the room's inside on its left, and half a turn more.
        let (inward, outward) = match self.way {
            (x, _) if x > 0.0 => (0.0, PI),
            (x, _) if x < 0.0 => (PI, 0.0),
            (_, y) => (y * FRAC_PI_2, -y * FRAC_PI_2),
        };
        let turn = match across {
            Across::Between => self.wall().0,
            Across::Against { inside: true, .. } => inward,
            Across::Against { inside: false, .. } => outward,
        };
        let mirrored = band.flip_x != band.flip_y;
        let counted = |turn: f64| if mirrored { -turn } else { turn };
        let half = |on: bool| if on { PI } else { 0.0 };
        // Half a turn is half a turn in a mirrored room too, and two of them are none.
        let (text, value, back) = if turn == 0.0 || turn == PI {
            (String::new(), 0.0, turn == PI)
        } else {
            (format!("+IF({r}FlipX={r}FlipY,{},{})", digits(turn), digits(-turn)), counted(turn), false)
        };
        let text = format!("{r}Angle{text}+IF({r}FlipY,{},{})", digits(half(!back)), digits(half(back)));
        (text, band.angle - counted(self.way.1.atan2(self.way.0)) + value + half(back != band.flip_y))
    }

    /// The formula of the side's thickness, in the room `r`.
    pub(super) fn thickness(&self, r: &str) -> String {
        let (outside, inside) = (cell(self.outside[0], r, self.cross_axis()), cell(self.inside[0], r, self.cross_axis()));
        if self.left_is_up() { format!("{inside}-{outside}") } else { format!("{outside}-{inside}") }
    }
}

/// The cell of a corner on the axis `axis`, in the room `r`.
fn cell(corner: Corner, r: &str, axis: char) -> String {
    format!("{r}Geometry{}.{axis}{}", corner.section, corner.row)
}

/// The corners of the closed line the section `ix` of the shape `sheet` draws, each once, or `None` when it is no closed line of straight stretches with 4 to [`MAX_CORNERS`] corners.
fn line_of(reader: &Reader<'_>, sheet: &SheetRef, ix: u32) -> Option<Vec<Corner>> {
    let key = SectionKey::new("Geometry", Some(ix));
    let rows = reader.resolver().effective_rows_within(sheet, &key, MAX_ROWS)?.ok()?;
    let (drawn, left_out) = reader.worked().geom_rows(sheet, &key, &rows);
    if left_out != 0 || drawn.len() != rows.len() || drawn.len() < 5 || drawn.len() > MAX_CORNERS {
        return None;
    }
    let mut corners = Vec::with_capacity(drawn.len());
    for (n, (row, point)) in rows.iter().zip(&drawn).enumerate() {
        let at = match point {
            GeomRow::MoveTo { x, y } if n == 0 => (*x, *y),
            GeomRow::LineTo { x, y } if n > 0 => (*x, *y),
            _ => return None,
        };
        let RowKey::Ix(row) = row.key else { return None };
        if !(at.0.is_finite() && at.1.is_finite()) {
            return None;
        }
        corners.push(Corner { section: ix.checked_add(1)?, row, again: None, at });
    }
    let last = corners.pop()?;
    let first = corners.first_mut()?;
    first.again = Some(last.row);
    ((first.at.0 - last.at.0).hypot(first.at.1 - last.at.1) <= NEAR).then_some(corners)
}

/// The sides of the room `id` at `at`, in the order its lines run, as bands: none when its figure is not a room's. `figure` holds the `IX` of the `Geometry` sections its master gives it.
pub(super) fn sides_of(reader: &Reader<'_>, id: u32, at: &ShapeRef, figure: &BTreeSet<u32>) -> Vec<Band> {
    if figure.len() != 2 {
        return Vec::new();
    }
    let sheet = SheetRef::Shape(at.clone());
    let mut lines = figure.iter().map(|ix| line_of(reader, &sheet, *ix));
    let (Some(Some(outside)), Some(Some(inside))) = (lines.next(), lines.next()) else { return Vec::new() };
    let pose = reader.pose(&sheet);
    let placed = [pose.pin.0, pose.pin.1, pose.loc.0, pose.loc.1, pose.angle].iter().all(|v| v.is_finite());
    if outside.len() != inside.len() || !placed {
        return Vec::new();
    }
    let stretch = |line: &[Corner], n: usize| Some([*line.get(n)?, *line.get((n + 1) % line.len())?]);
    let sides: Option<Vec<Band>> =
        (0..outside.len()).map(|n| Some(Side::of(stretch(&outside, n)?, stretch(&inside, n)?)?.band(id, at, &pose))).collect();
    sides.unwrap_or_default()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/solutions/floorplan/sides/tests.rs"]
mod tests;
