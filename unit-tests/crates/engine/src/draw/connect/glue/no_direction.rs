//! The way out of a connection point that faces no way, asked of [`point_way`] itself: the side of the shape's box it stands on, for a symbol drawn as open lines as for a closed shape, and none
//! well inside the box or on a one-dimensional shape. A point with a direction of such a symbol is left out of its box too.

use diacraft_doc::{Cell, RowKey};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::*;

/// Far to the right of the shape and level with it, and far above it.
const RIGHT_OF_IT: P = (90.0, 5.0);
const ABOVE_IT: P = (5.0, 90.0);

/// What a shape of 2 by 1 in about (5, 5) draws: its box from (4, 4.5) to (6, 5.5).
#[derive(Clone, Copy, Debug)]
enum Drawn {
    /// The outline of its box.
    Closed,
    /// One open path with no fill, as a coil or the plates of a capacitor are.
    Open,
    /// The same path of a shape with a begin and an end.
    OneD,
}

/// The way out of the point at `at` of the shape, which faces no way, its line going to `other`, and whether the point stands inside the box.
fn way(drawn: Drawn, at: P, other: P) -> Option<(Dir, bool)> {
    way_facing(drawn, at, (0.0, 0.0), other)
}

/// The same of a point whose cells give the direction `cells`.
fn way_facing(drawn: Drawn, at: P, cells: P, other: P) -> Option<(Dir, bool)> {
    let mut shape = ShapeBuilder::new(1);
    for (name, value) in [("PinX", "5"), ("PinY", "5"), ("Width", "2"), ("Height", "1"), ("LocPinX", "1"), ("LocPinY", "0.5")] {
        shape = shape.cell(name, value);
    }
    if matches!(drawn, Drawn::OneD) {
        for (name, value) in [("BeginX", "4"), ("BeginY", "4.5"), ("EndX", "6"), ("EndY", "5.5")] {
            shape = shape.cell(name, value);
        }
    }
    for (name, value) in [("X", at.0), ("Y", at.1), ("DirX", cells.0), ("DirY", cells.1)] {
        shape = shape.row_cell("Connection", None, RowKey::Ix(0), name, &value.to_string());
    }
    let open = !matches!(drawn, Drawn::Closed);
    shape = shape.set(CellAddr::in_section("Geometry", Some(0), "NoFill"), Cell::constant(Value::from_text(if open { "1" } else { "0" })));
    let corners: &[P] =
        if open { &[(0.0, 0.0), (0.5, 1.0), (1.5, 0.0), (2.0, 1.0)] } else { &[(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0), (0.0, 0.0)] };
    for (ix, corner) in (1..).zip(corners) {
        let row = RowKey::Ix(ix);
        shape = shape.row_type("Geometry", Some(0), row.clone(), if ix == 1 { "MoveTo" } else { "LineTo" });
        shape = shape.row_cell("Geometry", Some(0), row.clone(), "X", &corner.0.to_string());
        shape = shape.row_cell("Geometry", Some(0), row, "Y", &corner.1.to_string());
    }
    let doc = DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build();
    let reader = Reader::new(&doc);
    let target = reader.find(1, 1).unwrap();
    assert_eq!(crate::draw::connector_glue::takes_places(&reader, &target), open, "a line may end at any place of an open path: {drawn:?}");
    let point = reader.connection_points(&target)[0];
    point_way(&reader, &target, &point, other).map(|found| (found.dir, found.inner))
}

#[test]
fn a_point_on_a_side_is_left_by_that_side_whether_the_shape_draws_an_open_path_or_a_closed_one() {
    for drawn in [Drawn::Closed, Drawn::Open] {
        for other in [RIGHT_OF_IT, ABOVE_IT] {
            for (at, side) in [((2.0, 0.5), Dir::Right), ((0.0, 0.5), Dir::Left), ((0.5, 1.0), Dir::Up), ((1.5, 0.0), Dir::Down)] {
                assert_eq!(way(drawn, at, other), Some((side, false)), "{drawn:?}, the point at {at:?}, to {other:?}");
            }
        }
        // In a corner, the side that faces the other end more.
        assert_eq!(way(drawn, (2.0, 1.0), RIGHT_OF_IT), Some((Dir::Right, false)), "{drawn:?}");
        assert_eq!(way(drawn, (2.0, 1.0), ABOVE_IT), Some((Dir::Up, false)), "{drawn:?}");
        // Inside the box and near a side.
        assert_eq!(way(drawn, (1.7, 0.5), ABOVE_IT), Some((Dir::Right, true)), "{drawn:?}");
    }
}

#[test]
fn a_point_well_inside_the_box_of_an_open_symbol_has_no_side() {
    for drawn in [Drawn::Closed, Drawn::Open] {
        // The middle of a coil, the gap of a capacitor, and a place past a quarter of the box from each side.
        for at in [(1.0, 0.5), (1.0, 0.7), (0.6, 0.3)] {
            assert_eq!(way(drawn, at, RIGHT_OF_IT), None, "{drawn:?}, the point at {at:?}");
        }
    }
}

#[test]
fn a_point_of_a_one_dimensional_shape_has_no_way_of_its_own() {
    for at in [(2.0, 0.5), (0.5, 1.0), (2.0, 1.0), (1.7, 0.5), (1.0, 0.5)] {
        assert_eq!(way(Drawn::OneD, at, RIGHT_OF_IT), None, "the point at {at:?}");
    }
}

#[test]
fn a_point_with_a_direction_of_an_open_symbol_is_left_out_of_its_box_and_one_of_a_one_dimensional_shape_as_it_faces() {
    let (up, down, left, right) = ((0.0, 1.0), (0.0, -1.0), (-1.0, 0.0), (1.0, 0.0));
    for (at, out, into, side) in [
        ((2.0, 0.5), right, left, Dir::Right),
        ((0.0, 0.5), left, right, Dir::Left),
        ((0.5, 1.0), up, down, Dir::Up),
        ((1.5, 0.0), down, up, Dir::Down),
    ] {
        for cells in [out, into] {
            for drawn in [Drawn::Closed, Drawn::Open] {
                assert_eq!(way_facing(drawn, at, cells, ABOVE_IT), Some((side, false)), "{drawn:?}, the point at {at:?} facing {cells:?}");
            }
            let as_written = Dir::from_vector(cells.0, cells.1).map(|dir| (dir, false));
            assert_eq!(way_facing(Drawn::OneD, at, cells, ABOVE_IT), as_written, "the point at {at:?} facing {cells:?}");
        }
    }
}
