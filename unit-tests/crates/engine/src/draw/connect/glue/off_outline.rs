//! Which of its direction and the opposite a line leaves a connection point by, asked of [`point_way`] itself, for the points that do not stand on the outline of their shape's box: the way that is
//! out of the box sooner, and neither in the exact middle.

use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::*;

/// Points of the built-in shapes of DiaCraft 0.3.0, 184 inside the box of their shape, 42 outside it and 2 beside it, which face out of the shape.
const POINTS: &str = include_str!("off_outline.tsv");

pub(super) const UP: P = (0.0, 1.0);
pub(super) const DOWN: P = (0.0, -1.0);
pub(super) const LEFT: P = (-1.0, 0.0);
pub(super) const RIGHT: P = (1.0, 0.0);

/// The way out of the point at `at` of a box of `size`, whose cells give the direction `cells`.
pub(super) fn way(size: P, at: P, cells: P) -> Option<Dir> {
    way_posed(size, at, cells, &[])
}

/// The same of a box that is turned or mirrored by the cells `pose`.
pub(super) fn way_posed(size: P, at: P, cells: P, pose: &[(&str, f64)]) -> Option<Dir> {
    let row = |shape: ShapeBuilder, name: &str, value: f64| shape.row_cell("Connection", None, diacraft_doc::RowKey::Ix(0), name, &value.to_string());
    let mut shape = ShapeBuilder::new(1);
    let place = [("PinX", 5.0), ("PinY", 5.0), ("Width", size.0), ("Height", size.1), ("LocPinX", size.0 / 2.0), ("LocPinY", size.1 / 2.0)];
    for (name, value) in place.iter().chain(pose) {
        shape = shape.cell(name, &value.to_string());
    }
    for (name, value) in [("X", at.0), ("Y", at.1), ("DirX", cells.0), ("DirY", cells.1)] {
        shape = row(shape, name, value);
    }
    let doc = DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build();
    let reader = Reader::new(&doc);
    let target = reader.find(1, 1).unwrap();
    let point = reader.connection_points(&target)[0];
    // The other end stands level with the shape, far to its right.
    point_way(&reader, &target, &point, (90.0, 5.0)).map(|found| found.dir)
}

pub(super) fn axis(way: P) -> Option<Dir> {
    Dir::from_vector(way.0, way.1)
}

#[test]
fn a_point_inside_or_outside_the_box_that_faces_away_from_the_middle_is_left_as_it_was_and_by_the_same_way_once_it_faces_in() {
    let mut counted = BTreeMap::new();
    let mut wrong = Vec::new();
    for line in POINTS.lines().filter(|line| !line.starts_with('#')) {
        let cells: Vec<&str> = line.split('\t').collect();
        let numbers: Vec<f64> = cells[3..].iter().map(|cell| cell.parse().unwrap()).collect();
        let [w, h, x, y, dx, dy] = numbers[..] else { panic!("{line}") };
        *counted.entry(cells[0]).or_insert(0) += 1;
        for given in [(dx, dy), (-dx, -dy)] {
            let found = way((w, h), (x, y), given);
            // Neither way of a point beside the box crosses it, so both are as short, and the point keeps its direction.
            let out = if cells[0] == "beside" { given } else { (dx, dy) };
            if found != axis(out) {
                wrong.push(format!("{} {} facing {given:?}: {found:?}", cells[1], cells[2]));
            }
        }
    }
    assert_eq!(counted, BTreeMap::from([("beside", 2), ("inside", 184), ("outside", 42)]));
    assert_eq!(wrong, Vec::<String>::new());
}

#[test]
fn the_middle_of_a_slanted_side_is_left_through_the_nearer_side_of_the_box() {
    // An isosceles triangle of 4 by 2: its slanted sides have their middles a quarter in from the sides of the box.
    for (at, out) in [((1.0, 1.0), LEFT), ((3.0, 1.0), RIGHT)] {
        for cells in [LEFT, RIGHT] {
            assert_eq!(way((4.0, 2.0), at, cells), axis(out), "{at:?} facing {cells:?}");
        }
    }
    // Along an axis, both ways are told apart by their lengths on that axis alone.
    for cells in [UP, DOWN] {
        assert_eq!(way((4.0, 2.0), (1.0, 1.2), cells), axis(UP));
    }
}

#[test]
fn the_exact_middle_has_no_way_of_its_own() {
    for cells in [UP, DOWN, LEFT, RIGHT] {
        assert_eq!(way((4.0, 2.0), (2.0, 1.0), cells), None);
    }
    // Within a rounding of the middle is the middle.
    assert_eq!(way((4.0, 2.0), (2.0, 1.000_000_1), DOWN), None);
    // Elsewhere a direction with as far to go both ways is left as it is given.
    for cells in [LEFT, RIGHT] {
        assert_eq!(way((4.0, 2.0), (2.0, 1.5), cells), axis(cells));
    }
}
