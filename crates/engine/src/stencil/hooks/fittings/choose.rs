//! What a drain part chooses as it joins: the end it joins by, the turn that makes two ends look at each other, the rows of its data that take the size,
//! and which of its sides is up.

use super::Point;
use crate::draw::tidy_angle;

/// How much nearer to up or down one side must be to be chosen over the other.
const SAME_SIDE: f64 = 0.01;

/// What an end does with the water: it runs from the inlets to the outlets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Role {
    Inlet,
    Outlet,
}

/// The row of the Shape Data that holds the size of an end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SizeRow {
    Size,
    Branch,
    Small,
}

/// The sizes a part is drawn at, by their places in the whole list: its run's, and its branch's or small end's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Drawn {
    pub run: usize,
    pub second: usize,
}

/// The row that holds the size of the end `number` of a part of the kind `kind`.
pub(super) fn row_of(kind: &str, number: u32) -> SizeRow {
    match number {
        3 | 4 => SizeRow::Branch,
        2 if kind == "reducer" => SizeRow::Small,
        _ => SizeRow::Size,
    }
}

/// The size of the end whose row is `row` on a part drawn at `drawn`.
pub(super) fn size_at(row: SizeRow, drawn: Drawn) -> usize {
    if row == SizeRow::Size { drawn.run } else { drawn.second }
}

/// The end by which a part dropped on an end of the role `to` joins it: its outlet, end 1, on an inlet and its inlet, end 2, on an outlet. A part without that end among
/// its `free` ones joins by the first it has.
pub(super) fn own_end(to: Role, free: &[u32]) -> Option<u32> {
    let wanted = match to {
        Role::Inlet => 1,
        Role::Outlet => 2,
    };
    free.iter().copied().find(|end| *end == wanted).or_else(|| free.first().copied())
}

/// The turn, in radians, that makes the direction `own` look against `other`.
pub(super) fn turn(own: Point, other: Point) -> f64 {
    tidy_angle((-other.1).atan2(-other.0) - own.1.atan2(own.0))
}

/// How well a part stands: the sum of the upward shares of the directions of its inlets less those of its outlets, turned by `by`.
fn standing(ends: &[(Role, Point)], by: f64) -> f64 {
    let (sin, cos) = by.sin_cos();
    ends.iter()
        .map(|(role, (x, y))| {
            let up = x * sin + y * cos;
            if *role == Role::Inlet { up } else { -up }
        })
        .sum()
}

/// Whether the sides of a part that joins an end are swapped: the side on which its other free ends, `ends`, stand better, or as they are, `now`, where both stand alike.
/// `joined` is the end it joins by and `target` the end it joins. The directions of its own ends are those of the part as it is now, not turned: swapped, each is its mirror image.
pub(super) fn swapped(now: bool, joined: Point, target: Point, ends: &[(Role, Point)]) -> bool {
    let mirror = |(x, y): Point| (-x, y);
    let mirrored: Vec<(Role, Point)> = ends.iter().map(|(role, way)| (*role, mirror(*way))).collect();
    let as_it_is = standing(ends, turn(joined, target));
    let other = standing(&mirrored, turn(mirror(joined), target));
    if other - as_it_is > SAME_SIDE { !now } else { now }
}

/// The rows a part writes to be of the size `wanted` at the end whose row is `own`, each with the place of its size: a branch larger than the run raises the run to it, and
/// a reducer whose small end is no longer the smaller takes the next size at its other end. `None` where the part's lists, which `has` asks, lack a size.
pub(super) fn rows_taken(
    own: SizeRow,
    wanted: usize,
    drawn: Drawn,
    reducer: bool,
    has: impl Fn(SizeRow, usize) -> bool,
) -> Option<Vec<(SizeRow, usize)>> {
    let mut rows = vec![(own, wanted)];
    match own {
        SizeRow::Size if reducer && drawn.second >= wanted => rows.push((SizeRow::Small, wanted.checked_sub(1)?)),
        SizeRow::Branch if drawn.run < wanted => rows.push((SizeRow::Size, wanted)),
        SizeRow::Small if drawn.run <= wanted => rows.push((SizeRow::Size, wanted.checked_add(1)?)),
        _ => {}
    }
    rows.iter().all(|(row, at)| has(*row, *at)).then_some(rows)
}

/// The sizes a part drawn at `drawn` is drawn at once the rows `taken` are written.
pub(super) fn drawn_after(drawn: Drawn, taken: &[(SizeRow, usize)], reducer: bool) -> Drawn {
    let mut now = drawn;
    for (row, at) in taken {
        match row {
            SizeRow::Size => now.run = *at,
            SizeRow::Branch | SizeRow::Small => now.second = *at,
        }
    }
    // A branch is never larger than its run, and a small end is smaller than the large one.
    let most = if reducer { now.run.saturating_sub(1) } else { now.run };
    Drawn { second: now.second.min(most), ..now }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/hooks/fittings/choose/tests.rs"]
mod tests;
