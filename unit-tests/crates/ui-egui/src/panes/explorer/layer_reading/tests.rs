use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_engine::doc::{Cell, CellAddr, Shape, ShapeType, Value};

use super::*;

/// A drawing whose page 1 has two layers and holds `top` shapes on layer 0, then a group of `members` shapes on layers 0 and 1.
fn drawing(top: u32, members: u32) -> Session {
    let mut session = Session::new();
    session.execute("file.new", &serde_json::json!({})).unwrap();
    for name in ["A", "B"] {
        session.execute("layer.add", &serde_json::json!({"page": 1, "name": name})).unwrap();
    }
    session
        .edit("test: shapes on layers", |doc| {
            let Some(page) = doc.pages.get_mut(0) else { return Ok(()) };
            let page = Arc::make_mut(page);
            let on = |id: u32, list: &str| {
                let mut shape = Shape::new(id);
                Arc::make_mut(&mut shape.sheet).set_cell(&CellAddr::direct("LayerMember"), Cell::constant(Value::from_text(list))).unwrap();
                shape
            };
            for id in 1..=top {
                page.shapes.push(Arc::new(on(id, "0")));
            }
            if members > 0 {
                let mut group = Shape::new(top + 1);
                group.kind = ShapeType::Group;
                for id in top + 2..top + 2 + members {
                    group.children.push(Arc::new(on(id, "0;1")));
                }
                page.shapes.push(Arc::new(group));
            }
            Ok(())
        })
        .unwrap();
    session
}

fn ids(reading: &LayerReading, ix: u32) -> Vec<u32> {
    reading.members(ix).iter().map(|m| m.id).collect()
}

#[test]
fn a_page_is_read_a_part_at_a_time_and_every_shape_once() {
    let session = drawing(2_500, 0);
    let doc = session.document().unwrap();
    let mut reading = LayerReading::default();
    for (seen, done) in [(1_000, false), (2_000, false), (2_500, true)] {
        reading.advance(doc, 1, 1_000);
        assert_eq!((reading.members(0).len(), reading.done()), (seen, done));
    }
    reading.advance(doc, 1, 1_000);
    assert_eq!(reading.members(0).len(), 2_500, "a page read whole is read no more");
}

#[test]
fn a_page_of_a_part_exactly_is_done_at_once() {
    let session = drawing(1_000, 0);
    let mut reading = LayerReading::default();
    reading.advance(session.document().unwrap(), 1, 1_000);
    assert!(reading.done());
}

#[test]
fn the_members_of_a_group_are_on_their_layers_with_their_places() {
    let session = drawing(2, 3);
    let mut reading = LayerReading::default();
    reading.advance(session.document().unwrap(), 1, 1_000);
    assert!(reading.done());
    assert_eq!(ids(&reading, 0), [1, 2, 4, 5, 6]);
    assert_eq!(ids(&reading, 1), [4, 5, 6]);
    assert_eq!(reading.members(1).first().map(|m| m.path.to_vec()), Some(vec![2, 0]));
    assert!(reading.members(7).is_empty());
}

#[test]
fn a_page_that_is_not_there_is_done_and_empty() {
    let session = drawing(1, 0);
    let mut reading = LayerReading::default();
    reading.advance(session.document().unwrap(), 99, 1_000);
    assert!(reading.done());
    assert!(reading.members(0).is_empty());
}

/// A file can list any number of layers for a shape: only the page's are kept.
#[test]
fn a_number_that_is_no_layer_of_the_page_is_not_kept() {
    let mut session = drawing(1, 0);
    session
        .edit("test: a layer that is not there", |doc| {
            let Some(page) = doc.pages.get_mut(0) else { return Ok(()) };
            let page = Arc::make_mut(page);
            if let Some(shape) = page.shapes.get_mut(0) {
                let shape = Arc::make_mut(shape);
                Arc::make_mut(&mut shape.sheet).set_cell(&CellAddr::direct("LayerMember"), Cell::constant(Value::from_text("0;7;900"))).unwrap();
            }
            Ok(())
        })
        .unwrap();
    let mut reading = LayerReading::default();
    reading.advance(session.document().unwrap(), 1, 1_000);
    assert_eq!(ids(&reading, 0), [1]);
    assert!(reading.members(7).is_empty() && reading.members(900).is_empty());
}

#[test]
fn a_shape_on_two_layers_is_kept_with_one_path() {
    let session = drawing(0, 2);
    let mut reading = LayerReading::default();
    reading.advance(session.document().unwrap(), 1, 1_000);
    let (first, second) = (reading.members(0).first().unwrap(), reading.members(1).first().unwrap());
    assert!(Arc::ptr_eq(&first.path, &second.path));
}

#[test]
fn the_reading_ends_when_it_has_kept_as_many_as_it_keeps() {
    let session = drawing(10, 0);
    let mut reading = LayerReading { most_members: 3, ..LayerReading::default() };
    reading.advance(session.document().unwrap(), 1, 1_000);
    assert_eq!((reading.members(0).len(), reading.done()), (3, true));
    let mut reading = LayerReading { most_places: 4, ..LayerReading::default() };
    reading.advance(session.document().unwrap(), 1, 1_000);
    assert_eq!((reading.members(0).len(), reading.done()), (4, true));
}
