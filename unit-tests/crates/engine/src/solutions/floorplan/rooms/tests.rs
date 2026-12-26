use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Owner, Shape, Value as CellValue};
use serde_json::{Value, json};

use super::Places;
use crate::Session;

fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

fn dropped(s: &mut Session, master: &str, (x, y): (f64, f64)) -> u32 {
    let answer = run(s, "shape.drop", json!({"master": master, "page": 1, "x": x, "y": y}));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

#[test]
fn the_places_in_a_box_are_found_whatever_their_order() {
    let places = Places::of([(5.0, 1.0), (1.0, 1.0), (f64::NAN, 1.0), (3.0, 9.0), (3.0, 2.0)]);
    let mut found: Vec<usize> = places.within((2.0, 0.0), (5.0, 3.0)).collect();
    found.sort_unstable();
    assert_eq!(found, [0, 4]);
    assert_eq!(places.within((f64::NAN, 0.0), (f64::NAN, 3.0)).count(), 0);
}

/// A page of `rooms` rooms in a square, a door on each of the four sides of each, made of copies of one room and its doors as a file holds them.
fn page_of_rooms(rooms: u32) -> (Document, u32) {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({"units": "metric"}));
    let room = dropped(&mut s, "walls-shell-structure.room", (4.0, 4.0));
    let (w, h) = (30.0 / 25.4, 25.0 / 25.4);
    let mut parts = vec![room];
    for (x, y) in [(0.5, 0.025), (0.98, 0.5), (0.5, 0.975), (0.02, 0.5)] {
        parts.push(dropped(&mut s, "walls-shell-structure.door", (4.0 + (x - 0.5) * w, 4.0 + (y - 0.5) * h)));
    }
    let mut doc = s.document().unwrap().clone();
    let originals: Vec<Shape> = parts.iter().map(|id| (**doc.shape(&doc.find_shape(Owner::Page(1), *id).unwrap()).unwrap()).clone()).collect();
    let across = (1..).find(|n: &u32| n * n >= rooms).unwrap();
    let page = crate::draw::page_mut(&mut doc, 1).unwrap();
    for n in 1..rooms {
        let to = 1_000 + n * 10;
        let by = (f64::from(n % across) * 2.0, f64::from(n / across) * 2.0);
        for (k, original) in originals.iter().enumerate() {
            let mut copy = original.clone();
            copy.id = to + u32::try_from(k).unwrap();
            let map = HashMap::from([(room, to)]);
            copy.sheet = crate::draw::remap::remap_copy(&copy.sheet, &HashMap::new(), &map, false);
            let sheet = Arc::make_mut(&mut copy.sheet);
            for (cell, by) in [("PinX", by.0), ("PinY", by.1)] {
                let held = sheet.cells.get(cell).unwrap().clone();
                let value = held.value.as_ref().and_then(CellValue::number).unwrap() + by;
                sheet.cells.insert(CellName::new(cell), Cell { value: CellValue::from_number(value), ..held });
            }
            page.push_shape(Arc::new(copy));
        }
    }
    (doc, parts[1])
}

/// What the rules after an edit of one door read on a page of `rooms` rooms: the poses, and the sides worked out.
fn read_after_an_edit_of_one_door(rooms: u32) -> (usize, usize) {
    let (before, door) = page_of_rooms(rooms);
    let mut after = before.clone();
    let at = after.find_shape(Owner::Page(1), door).unwrap();
    let shape = crate::draw::shape_mut(&mut after, 1, &at.path).unwrap();
    let sheet = Arc::make_mut(&mut shape.sheet);
    let held = sheet.cells.get("PinX").unwrap().clone();
    let moved = held.value.as_ref().and_then(CellValue::number).unwrap() + 0.1;
    sheet.cells.insert(CellName::new("PinX"), Cell::constant(CellValue::from_number(moved).unwrap()));
    crate::tally::draw::reset();
    super::super::follow(&mut after, &before).unwrap();
    let read = (crate::tally::draw::poses_read(), crate::tally::draw::walls_worked());
    let opened =
        after.page(1).unwrap().shapes.iter().filter(|s| s.sheet.sections.iter().any(|g| g.name.as_str() == "Geometry" && g.ix == Some(2))).count();
    assert_eq!(opened, usize::try_from(rooms).unwrap(), "each room is open at its doors");
    read
}

/// The rules that follow an edit read what the page holds, and not the rooms times the doors: four times the rooms cost about four times the reads, up to a page of a thousand rooms with
/// four doors each, whose sides are within the most a page is worked out for.
#[test]
fn an_edit_of_one_door_on_a_page_of_a_thousand_rooms_reads_each_shape_a_bounded_number_of_times() {
    let (few, many) = (read_after_an_edit_of_one_door(250), read_after_an_edit_of_one_door(1_000));
    assert_eq!((few.1, many.1), (1_000, 4_000), "the sides of the rooms, each worked out once");
    assert!(many.0 <= 5 * few.0, "{} poses read for 250 rooms and {} for 1,000", few.0, many.0);
}
