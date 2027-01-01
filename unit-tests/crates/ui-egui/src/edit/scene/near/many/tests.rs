use diacraft_engine::doc::Document;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::*;
use crate::work;

/// A box of size `(w, h)` with its middle at `(x, y)`, turned by `angle` radians.
fn boxed(id: u32, (x, y): (f64, f64), (w, h): (f64, f64), angle: f64) -> ShapeBuilder {
    let cells = [("PinX", x), ("PinY", y), ("Width", w), ("Height", h), ("LocPinX", w / 2.0), ("LocPinY", h / 2.0), ("Angle", angle)];
    cells.into_iter().fold(ShapeBuilder::new(id), |shape, (name, value)| shape.cell(name, &value.to_string()))
}

/// A page of 40 by 40 boxes, every seventh one turned, and one large turned box beside them, and the `ID`s of all.
fn field() -> (Document, Vec<u32>) {
    let mut page = PageBuilder::new().cell("PageWidth", "80").cell("PageHeight", "80");
    let mut ids = Vec::new();
    for i in 0..1_600_u32 {
        let at = (f64::from(i % 40) * 1.5 + 2.0, f64::from(i / 40) * 1.25 + 2.0);
        page = page.shape(boxed(i + 1, at, (1.0, 0.75), if i % 7 == 0 { 0.7 } else { 0.0 }));
        ids.push(i + 1);
    }
    page = page.shape(boxed(1_601, (70.0, 40.0), (3.0, 12.0), 1.1));
    ids.push(1_601);
    (DocBuilder::new().page(1, page).build(), ids)
}

/// A page of 40 by 40 boxes and one box round them all that is locked against handles, turning and sizing, and the `ID`s of all.
fn walled_field() -> (Document, Vec<u32>) {
    let mut page = PageBuilder::new().cell("PageWidth", "80").cell("PageHeight", "80");
    let mut ids = Vec::new();
    for i in 0..1_600_u32 {
        let at = (f64::from(i % 40) * 1.5 + 2.0, f64::from(i / 40) * 1.25 + 2.0);
        page = page.shape(boxed(i + 1, at, (1.0, 0.75), if i % 7 == 0 { 0.7 } else { 0.0 }));
        ids.push(i + 1);
    }
    let wall = boxed(1_601, (32.0, 26.0), (70.0, 60.0), 0.0)
        .cell("LockRotate", "1")
        .cell("LockWidth", "1")
        .cell("LockHeight", "1")
        .cell("NoObjHandles", "1");
    page = page.shape(wall);
    ids.push(1_601);
    (DocBuilder::new().page(1, page).build(), ids)
}

fn every_shape_read(doc: &Document, ids: &[u32]) -> Option<SetFrame> {
    let scene = Scene::build(doc, 1, 0).unwrap();
    SetFrame::of(ids.iter().filter_map(|id| scene.get(*id)))
}

#[test]
fn the_frame_of_a_selection_is_the_frame_of_its_shapes_read_every_one() {
    let (doc, ids) = field();
    let fresh = Scene::begin(None, &doc, 1, 0).unwrap();
    assert_eq!(fresh.frame_of(&ids), every_shape_read(&doc, &ids));
    let part: Vec<u32> = ids.iter().copied().filter(|id| id % 3 == 0).collect();
    assert_eq!(fresh.frame_of(&part), every_shape_read(&doc, &part));
}

#[test]
fn the_frame_of_a_selection_reads_the_shapes_at_its_edges_alone() {
    let (doc, ids) = field();
    let scene = Scene::begin(None, &doc, 1, 0).unwrap();
    work::reset();
    scene.frame_of(&ids).unwrap();
    let read = work::work().scene_shapes_read;
    assert!(read < ids.len() / 4, "{read} of {} shapes read", ids.len());
}

#[test]
fn the_frame_of_a_locked_box_round_a_field_keeps_the_handles_its_shapes_have() {
    let (doc, ids) = walled_field();
    let expected = every_shape_read(&doc, &ids);
    let scene = Scene::begin(None, &doc, 1, 0).unwrap();
    work::reset();
    let found = scene.frame_of(&ids);
    let read = work::work().scene_shapes_read;
    assert_eq!(found, expected, "the frame has what every shape gives");
    assert!(read < ids.len() / 4, "{read} of {} shapes read", ids.len());
}

#[test]
fn the_shapes_marked_are_those_on_view_and_none_when_the_view_holds_more_than_the_bound() {
    let (doc, ids) = field();
    let scene = Scene::begin(None, &doc, 1, 0).unwrap();
    let near = scene.marked_in(&ids, ((1.0, 1.0), (4.0, 3.0)));
    assert!(!near.is_empty() && near.len() < 40, "{}", near.len());
    // The whole field is on view: marks on a thousand of its shapes would say that the others are not selected.
    assert_eq!(scene.marked_in(&ids, ((0.0, 0.0), (100.0, 100.0))), Vec::<u32>::new());
    let thousand = &ids[..MAX_MARKED];
    assert_eq!(scene.marked_in(thousand, ((0.0, 0.0), (100.0, 100.0))), thousand, "as many as the bound are all marked");
    assert_eq!(scene.marked_in(&ids, ((200.0, 200.0), (210.0, 210.0))), Vec::<u32>::new());
}
