//! What the joins of drain parts cost, and the parts that the tests of [`super`] and its files drop.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Shape, Value};
use serde_json::json;

use crate::Session;

/// A US drawing at 1 inch to 1 foot.
pub(super) fn us() -> Session {
    let mut s = Session::new();
    s.execute("file.new", &json!({"units": "us"})).unwrap();
    s.execute("page.scale", &json!({"page": 1, "paper": 1.0, "drawing": 12.0})).unwrap();
    s
}

/// Drops the part `kind` with the pointer at (`x`, `y`) in drawing inches.
pub(super) fn drop_at(s: &mut Session, kind: &str, x: f64, y: f64) -> u32 {
    let answer = s.execute("shape.drop", &json!({"master": format!("dwv-fittings.{kind}"), "page": 1, "x": x / 12.0, "y": y / 12.0})).unwrap();
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

pub(super) fn write(s: &mut Session, id: u32, cell: &str, formula: &str) {
    s.execute("sheet.set_cell", &json!({"id": id, "page": 1, "cell": cell, "formula": formula})).unwrap();
}

pub(super) fn pin(s: &Session, id: u32) -> (f64, f64) {
    let frame = crate::draw::shape_frame(s.document().unwrap(), 1, id).unwrap();
    (frame.pin_x, frame.pin_y)
}

/// How often the parts of a page were read since the last call.
fn readings() -> usize {
    let read = crate::tally::stencil::drain_parts_readings();
    crate::tally::stencil::reset();
    read
}

/// A drop on a page of 20,000 shapes reads the parts of the page once, with the shape it dropped, which stands past them. A shape that is no part reads none.
#[test]
fn a_drop_on_a_page_of_20_000_shapes_reads_its_parts_once() {
    let mut s = us();
    let tee = drop_at(&mut s, "sanitary-tee", 96.0, 60.0);
    s.edit("a crowd", |doc| {
        let page = crate::draw::page_mut(doc, 1).unwrap();
        for id in 1_000..21_000 {
            let mut shape = Shape { id, ..Shape::default() };
            let sheet = Arc::make_mut(&mut shape.sheet);
            for name in ["PinX", "PinY", "Width", "Height"] {
                sheet.set_cell(&CellAddr::direct(name), Cell::constant(Value::from_text("1"))).unwrap();
            }
            page.push_shape(Arc::new(shape));
        }
        Ok(())
    })
    .unwrap();
    readings();
    let bend = drop_at(&mut s, "quarter-bend", 99.6, 60.6);
    assert_eq!(readings(), 1, "the drop and the join");
    assert!((pin(&s, bend).0 - 102.5285).abs() < 0.0005, "it joined the tee: {:?}", pin(&s, bend));
    s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0})).unwrap();
    assert_eq!(readings(), 0, "a rectangle");
    s.execute("shape.move", &json!({"ids": [tee], "page": 1, "dx": 0.5, "dy": 0.0})).unwrap();
    assert_eq!(readings(), 1, "a move of a part looks for the ends it came beside");
}

/// No more shapes than the first 20,000 of the page are looked at, and the drop still happens.
#[test]
fn an_end_past_the_first_20_000_shapes_is_not_found() {
    let mut s = us();
    s.edit("a crowd", |doc| {
        let page = crate::draw::page_mut(doc, 1).unwrap();
        for id in 1_000..21_000 {
            page.push_shape(Arc::new(Shape { id, ..Shape::default() }));
        }
        Ok(())
    })
    .unwrap();
    drop_at(&mut s, "sanitary-tee", 96.0, 60.0);
    let bend = drop_at(&mut s, "quarter-bend", 99.6, 60.6);
    assert!((pin(&s, bend).0 - 99.6).abs() < 1e-9 && (pin(&s, bend).1 - 60.6).abs() < 1e-9, "{:?}", pin(&s, bend));
}
