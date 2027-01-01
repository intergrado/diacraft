//! The walls, doors and stairs of draw.io's floor plans: nine shapes of `mxgraph.floorplan`, built from the spec's table alone.

mod doors;
mod stairs;
mod walls;

use super::super::{Ctx, Path};
use super::{px_of, through};
use crate::model::figures::lengths::Len;
use crate::style::Key;

/// What a wall is thick when the style says nothing, in px.
const THICKNESS: f64 = 10.0;

/// One of the nine shapes of `mxgraph.floorplan` that are drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::model) enum Floor {
    Wall,
    Window,
    Room,
    WallCorner,
    WallU,
    DoorLeft,
    DoorRight,
    DoorDouble,
    Stairs,
}

impl Floor {
    /// The shape that draw.io names `name`; `None` for any other, the furniture of the library too.
    pub(in crate::model) fn of(name: &str) -> Option<Floor> {
        Some(match name.strip_prefix("mxgraph.floorplan.")? {
            "wall" => Floor::Wall,
            "window" => Floor::Window,
            "room" => Floor::Room,
            "wallCorner" => Floor::WallCorner,
            "wallU" => Floor::WallU,
            "doorLeft" => Floor::DoorLeft,
            "doorRight" => Floor::DoorRight,
            "doorDouble" => Floor::DoorDouble,
            "stairs" => Floor::Stairs,
            _ => return None,
        })
    }

    /// Its paths in its frame, before the direction and the flips turn them. `wallThickness` is a length, held to the box in a room, a corner and a U only.
    pub(super) fn paths(self, cx: &Ctx<'_>) -> Vec<Path> {
        let t = Len::px(px_of(cx.style, Key::WallThickness, THICKNESS).max(0.0));
        let sides = &cx.sides();
        match self {
            Floor::Wall => vec![walls::wall(&t, sides)],
            Floor::Window => walls::window(&t, sides),
            Floor::Room => walls::room(&t, sides),
            Floor::WallCorner => vec![walls::corner(&t, sides)],
            Floor::WallU => vec![walls::u_shape(&t, sides)],
            Floor::DoorLeft => doors::left(sides),
            Floor::DoorRight => doors::right(sides),
            Floor::DoorDouble => doors::double(sides),
            Floor::Stairs => stairs::stairs(sides, cx.frame().0, cx.steps),
        }
    }
}

/// A filled and stroked outline through `points`, closed by ending on its first.
fn closed(points: &[(&Len, &Len)]) -> Path {
    let again: Vec<(&Len, &Len)> = points.iter().chain(points.first()).copied().collect();
    Path::new(true, true, through(&again))
}

/// The box from `(x0, y0)` to `(x1, y1)`.
fn boxed((x0, y0): (&Len, &Len), (x1, y1): (&Len, &Len)) -> Path {
    closed(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)])
}

/// Lines through `points`, with no fill.
fn stroke(points: &[(&Len, &Len)]) -> Path {
    Path::new(false, true, through(points))
}
