use std::sync::Arc;

use super::*;
use diacraft_doc::{Cell, CellName, Master, Page, Row, Section, Value};

fn list(shapes: Vec<Shape>) -> ShapeList {
    ShapeList::from_vec(shapes.into_iter().map(Arc::new).collect())
}

fn holder(id: u32, members: Vec<Shape>) -> Shape {
    Shape { children: list(members), ..Shape::new(id) }
}

/// A shape with a user-defined row of the name `row`.
fn with_user_row(mut shape: Shape, row: &str) -> Shape {
    let mut cells = Row { name: Some(Arc::from(row)), ..Row::default() };
    cells.cells.insert(CellName::new("Value"), Cell::constant(Value::from_text("1")));
    let mut section = Section::new("User", None);
    section.rows.push(Arc::new(cells));
    Arc::make_mut(&mut shape.sheet).sections.push(Arc::new(section));
    shape
}

/// A shape whose cells place it: the pin, half of a size of 2 as the local pin, the angle and the flip across.
fn posed(mut shape: Shape, pin: (f64, f64), angle: f64, flip: bool) -> Shape {
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, value) in
        [("PinX", pin.0), ("PinY", pin.1), ("LocPinX", 1.0), ("LocPinY", 1.0), ("Angle", angle), ("FlipX", if flip { 1.0 } else { 0.0 })]
    {
        sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(&value.to_string())));
    }
    shape
}

fn drawing(shapes: Vec<Shape>) -> Document {
    let mut page = Page::new(1, "P");
    page.shapes = list(shapes);
    let mut doc = Document::empty();
    doc.pages.push(Arc::new(page));
    doc
}

/// Every shape of the walk: its `ID`, where it is, and its place.
fn met(mut walk: Walk<'_>) -> Vec<(u32, Vec<u32>, usize)> {
    let mut out = Vec::new();
    while let Some(shape) = walk.advance() {
        out.push((shape.id, walk.at().path, walk.place()));
    }
    out
}

/// Shape 1, group 2 of shape 3, a deleted-member marker and group 4 of shape 5, and shape 7.
fn nested() -> Document {
    let gone = Shape { del: true, ..Shape::new(6) };
    drawing(vec![Shape::new(1), holder(2, vec![Shape::new(3), gone, holder(4, vec![Shape::new(5)])]), Shape::new(7)])
}

#[test]
fn a_walk_of_a_page_meets_each_shape_before_its_members_in_the_drawing_order_and_no_marker() {
    let doc = nested();
    let found = met(Walk::of_page(&doc, 1).unwrap());
    let want = [(1, vec![0], 1), (2, vec![1], 2), (3, vec![1, 0], 3), (4, vec![1, 2], 4), (5, vec![1, 2, 0], 5), (7, vec![2], 6)];
    assert_eq!(found, want);
    assert!(Walk::of_page(&doc, 9).is_none(), "a page that is not there");
}

#[test]
fn a_walk_of_some_shapes_meets_them_and_what_is_inside_them_and_nothing_else() {
    let doc = nested();
    let at = |path: &[u32]| ShapeRef { owner: Owner::Page(1), path: path.to_vec() };
    let ids = |roots: Vec<ShapeRef>| met(Walk::of_shapes(&doc, 1, roots)).into_iter().map(|(id, path, _)| (id, path)).collect::<Vec<_>>();
    assert_eq!(ids(vec![at(&[1, 2]), at(&[0])]), [(1, vec![0]), (4, vec![1, 2]), (5, vec![1, 2, 0])]);
    assert_eq!(ids(vec![at(&[1])]).len(), 4);
    assert_eq!(ids(vec![at(&[9]), at(&[1, 7]), at(&[2])]), [(7, vec![2])], "a shape that is not there is passed over");
    assert!(ids(Vec::new()).is_empty());
}

/// A shape is asked about when it holds user-defined cells of its own, or stands for a shape of a master that holds the marker: the whole master for an instance, and the shape it names for a member.
#[test]
fn a_shape_may_be_a_connector_by_its_own_rows_or_by_the_master_shape_it_stands_for() {
    let marked = |id: u32| with_user_row(Shape::new(id), "DiaCraftRoute");
    let member = |id: u32, of: u32| Shape { master_shape: Some(of), ..Shape::new(id) };
    let group = holder(10, vec![marked(11), with_user_row(Shape::new(12), "Other")]);
    let mut doc = drawing(vec![
        Shape { master: Some(4), ..holder(1, vec![member(2, 11), member(3, 12), Shape::new(4)]) },
        Shape { master: Some(5), ..Shape::new(5) },
        with_user_row(Shape::new(6), "Other"),
        Shape::new(7),
        member(8, 11),
    ]);
    doc.masters.push(Arc::new(Master { id: 4, shapes: list(vec![group]), ..Master::default() }));
    doc.masters.push(Arc::new(Master { id: 5, shapes: list(vec![marked(20)]), ..Master::default() }));
    let mut walk = Walk::of_page(&doc, 1).unwrap();
    let mut found = Vec::new();
    while let Some(shape) = walk.advance() {
        if walk.may_be_routed(shape) {
            found.push(shape.id);
        }
    }
    assert_eq!(found, [2, 5, 6], "a member that stands for the marked shape, an instance of it, and a shape with rows of its own");
}

/// The pose of a member takes its frame to the page as its own pose and those of its groups do one after the other, and back.
#[test]
fn the_pose_of_a_member_goes_through_the_groups_it_is_in() {
    let inner = posed(Shape::new(3), (0.5, 2.0), 0.4, false);
    let middle = posed(holder(2, vec![Shape::new(9), inner]), (3.0, 1.0), -1.1, true);
    let doc = drawing(vec![posed(holder(1, vec![middle]), (7.0, 5.0), 2.0, false)]);
    let reader = Reader::new(&doc);
    let mut walk = Walk::of_page(&doc, 1).unwrap();
    let mut seen = 0;
    while let Some(shape) = walk.advance() {
        let (at, pose) = (walk.at(), walk.pose(&reader));
        for p in [(0.0, 0.0), (1.5, -2.0)] {
            let (got, want, back) = (pose.up(p), reader.to_page(&at, p), pose.down(pose.up(p)));
            assert!((got.0 - want.0).hypot(got.1 - want.1) < 1.0e-9, "shape {}: {got:?}, {want:?}", shape.id);
            assert!((back.0 - p.0).hypot(back.1 - p.1) < 1.0e-9, "shape {}: {back:?}, {p:?}", shape.id);
        }
        seen += 1;
    }
    assert_eq!(seen, 4);
}
