use diacraft_doc::RowKey;
use diacraft_engine::doc::Document;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::*;

/// A shape with its pin at its lower left corner `at`, of size `size`, whose line is drawn.
fn sized(shape: ShapeBuilder, at: (f64, f64), size: (f64, f64)) -> ShapeBuilder {
    let cells = [("PinX", at.0), ("PinY", at.1), ("Width", size.0), ("Height", size.1), ("LocPinX", 0.0), ("LocPinY", 0.0), ("LinePattern", 1.0)];
    cells.into_iter().fold(shape, |shape, (name, value)| shape.cell(name, &value.to_string()))
}

/// A drawing whose page 1 holds group 1, one inch square at (1, 1) and selected as one piece, whose member is a line from (1, 6) to (2, 6): four inches above its frame.
fn far_line() -> Document {
    let mut line = sized(ShapeBuilder::new(2), (0.0, 5.0), (1.0, 0.1));
    for (ix, kind, x) in [(1, "MoveTo", "0"), (2, "LineTo", "1")] {
        line = line.row_type("Geometry", Some(0), RowKey::Ix(ix), kind);
        line = line.row_cell("Geometry", Some(0), RowKey::Ix(ix), "X", x);
        line = line.row_cell("Geometry", Some(0), RowKey::Ix(ix), "Y", "0");
    }
    let group = sized(ShapeBuilder::new(1), (1.0, 1.0), (1.0, 1.0)).group().cell("SelectMode", "0").child(line);
    DocBuilder::new().page(1, PageBuilder::new().shape(group)).build()
}

fn taken(scene: &Scene) -> Option<u32> {
    scene.hit((1.5, 6.0), 0.01).map(|item| item.id)
}

/// The walk for a group's reach takes from the room of the walks of its scene, which it does not give back, and nothing from the room of the reads.
#[test]
fn a_walk_for_a_reach_takes_from_the_room_of_the_walks_and_keeps_it() {
    let doc = far_line();
    let scene = Scene::build(&doc, 1, 0).unwrap();
    let (walks, reads) = (scene.walk_room.visits.get(), scene.shared.curves.left());
    assert_eq!(taken(&scene), Some(1));
    assert!(scene.walk_room.visits.get() < walks, "the walk looked into the member");
    assert_eq!(scene.shared.curves.left(), reads);
    let after = scene.walk_room.visits.get();
    assert_eq!(taken(&scene), Some(1));
    assert_eq!(scene.walk_room.visits.get(), after, "worked out once");
}

/// With the room of the walks spent, a group is looked for as far as half its longer side, and no farther.
#[test]
fn past_the_room_of_the_walks_a_group_is_looked_for_as_far_as_half_its_side() {
    let doc = far_line();
    let scene = Scene::build(&doc, 1, 0).unwrap();
    scene.walk_room.visits.set(0);
    assert_eq!(taken(&scene), None);
}
