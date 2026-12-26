use diacraft_engine::Session;
use diacraft_engine::doc::{Document, Owner, ShapeRef};
use serde_json::json;

use super::*;
use crate::edit::scene::Scene;

/// A drawing with a rectangle whose cells `cells` were written.
fn rectangle_with(cells: &[(&str, &str)]) -> (Session, u32) {
    let mut session = diacraft_testkit::fixtures::landscape_session();
    let page = session.document().unwrap().pages.get(0).unwrap().id;
    session.execute("shape.draw", &json!({"tool": "rectangle", "points": [[3.0, 3.0], [5.0, 4.0]], "page": page})).unwrap();
    let id = session.document().unwrap().page(page).unwrap().shapes.get(0).unwrap().id;
    for (cell, formula) in cells {
        session.execute("sheet.set_cell", &json!({"id": id, "page": page, "cell": cell, "formula": formula, "force": true})).unwrap();
    }
    (session, page)
}

fn near_of(doc: &Document, page: u32) -> Near {
    let shape = doc.page(page).unwrap().shapes.get(0).unwrap();
    let sheet = SheetRef::Shape(ShapeRef { owner: Owner::Page(page), path: vec![0] });
    Near::of(&Resolver::new(doc), shape, &sheet, diacraft_engine::draw::units_per_inch(doc, page))
}

/// The circle holds the whole box of the shape as the scene reads it, however the shape is turned and flipped and wherever its pin is in it, and ends beside it.
#[test]
fn the_circle_of_a_shape_holds_its_box_however_it_is_turned() {
    let turns: [&[(&str, &str)]; 5] = [
        &[],
        &[("Angle", "30 deg")],
        &[("Angle", "200 deg"), ("FlipX", "1")],
        &[("LocPinX", "0"), ("LocPinY", "0"), ("Angle", "75 deg")],
        &[("LocPinX", "3 in"), ("LocPinY", "-1 in"), ("FlipY", "1")],
    ];
    for cells in turns {
        let (session, page) = rectangle_with(cells);
        let doc = session.document().unwrap();
        let near = near_of(doc, page);
        let scene = Scene::build(doc, page, session.revision()).unwrap();
        let item = scene.items.iter().next().unwrap();
        assert!(item.corners.iter().all(|corner| near.distance(*corner) == 0.0), "{cells:?}: {near:?} and {:?}", item.corners);
        assert_eq!(near.pin(), Some(item.pin), "{cells:?}");
        let far = (item.pin.0 + 20.0, item.pin.1);
        assert!(near.distance(far) > 14.0, "{cells:?}: {near:?} is not everywhere");
    }
}

/// A shape whose pin is a formula and no saved value may be anywhere: it is near every point, and nothing is worked out to say so.
#[test]
fn a_shape_whose_place_has_to_be_worked_out_is_near_every_point() {
    use diacraft_engine::doc::{Cell, CellAddr};
    use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
    let shape = ShapeBuilder::new(1).set(CellAddr::direct("PinX"), Cell::with_formula("1+2", None)).cell("PinY", "2").cell("Width", "1");
    let doc = DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build();
    diacraft_engine::draw::worked::reset_counts();
    let near = near_of(&doc, 1);
    assert_eq!((near.pin(), near.distance((900.0, -900.0))), (None, 0.0));
    assert_eq!(diacraft_engine::draw::worked::counts().worked_out, 0);
}

/// A group's parts may stand beyond its frame (a face of a 3-D box): its circle has room for parts as far out as half its longer side.
#[test]
fn the_circle_of_a_group_holds_parts_half_its_longer_side_beyond_its_frame() {
    let mut session = diacraft_testkit::fixtures::landscape_session();
    let page = session.document().unwrap().pages.get(0).unwrap().id;
    session.execute("shape.drop", &json!({"master": "blocks.3d-box", "page": page, "x": 5.5, "y": 4.25})).unwrap();
    let doc = session.document().unwrap();
    let scene = Scene::build(doc, page, session.revision()).unwrap();
    let item = scene.items.iter().next().unwrap();
    let (width, height) = (item.frame.1.0 - item.frame.0.0, item.frame.1.1 - item.frame.0.1);
    let out = (item.pin.0 + width.hypot(height) / 2.0 + width.max(height) / 2.0 + 0.45, item.pin.1);
    assert_eq!(near_of(doc, page).distance(out), 0.0, "{out:?}");
}
