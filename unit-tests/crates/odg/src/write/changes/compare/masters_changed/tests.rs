use diacraft_doc::{Cell, CellName, Section, ShapeType, SharedVec, Value};

use super::*;
use crate::read::Affine;
use crate::write::changes::compare::Home;
use crate::write::elements::own::PageTurn;

/// A shape with an outline of one row, whose `X` has the formula `formula`.
fn drawn(id: u32, formula: &str) -> Shape {
    let mut shape = Shape::new(id);
    let mut section = Section::new("Geometry", Some(0));
    let mut row = diacraft_doc::Row { ix: Some(1), row_type: Some(Arc::from("MoveTo")), ..Default::default() };
    row.cells.insert(CellName::new("X"), Cell::read(Some(formula), Some("0.5"), None, None, &mut 1_000));
    section.rows.push(Arc::new(row));
    Arc::make_mut(&mut shape.sheet).sections.push(Arc::new(section));
    shape
}

fn group(id: u32, children: Vec<Shape>) -> Shape {
    let mut group = Shape::new(id);
    group.kind = ShapeType::Group;
    group.children = ShapeList::from_vec(children.into_iter().map(Arc::new).collect());
    group
}

/// A drawing with the masters `masters`, each its `ID` and its shapes.
fn drawing(masters: Vec<(u32, Vec<Shape>)>) -> Document {
    let mut doc = Document::empty();
    let made = masters
        .into_iter()
        .map(|(id, shapes)| Arc::new(Master { id, shapes: ShapeList::from_vec(shapes.into_iter().map(Arc::new).collect()), ..Master::default() }));
    doc.masters = SharedVec::from_vec(made.collect());
    doc
}

fn node(shape: &Shape, parent: Option<usize>) -> Node<'_> {
    Node {
        shape,
        ord: 1,
        id: shape.id,
        parent,
        home: Home::Page,
        outer: Affine::IDENTITY,
        outer_turn: PageTurn::NONE,
        own_turn: None,
        of_changed_master: false,
    }
}

fn changed(now: &Document, was: &Document) -> ChangedMasters {
    of(now, was, &mut WriteWork::default()).unwrap()
}

/// A master is another when the text or a value of its outline is, or when it is gone. One with another look, and one that only the drawing has, is not.
#[test]
fn the_shapes_whose_outline_is_another_are_found() {
    let was = drawing(vec![
        (1, vec![group(5, vec![drawn(6, "Width*0.5"), drawn(7, "Width*0.5")])]),
        (2, vec![drawn(5, "Width")]),
        (3, vec![drawn(5, "Width")]),
    ]);
    assert_eq!(changed(&was, &was), ChangedMasters::new());
    let mut painted = drawn(5, "Width");
    Arc::make_mut(&mut painted.sheet).cells.insert(CellName::new("LineWeight"), Cell::constant(Value::from_text("1")));
    let now =
        drawing(vec![(1, vec![group(5, vec![drawn(6, "Width*0.25*2"), drawn(7, "Width*0.5")])]), (2, vec![painted]), (4, vec![drawn(5, "Width")])]);
    assert_eq!(changed(&now, &was), ChangedMasters::from([(1, Some(6)), (3, None), (3, Some(5))]));
    // The one top-level shape of a master is what its instances stand for.
    let now = drawing(vec![(2, vec![drawn(5, "Height")])]);
    assert!(changed(&now, &was).is_superset(&ChangedMasters::from([(2, None), (2, Some(5)), (1, Some(6))])));
    let two = drawing(vec![(2, vec![drawn(5, "Width"), drawn(8, "Width")])]);
    assert!(changed(&two, &was).contains(&(2, None)), "an instance of a master of two shapes stands for neither");
}

/// The members of an instance stand for the shapes of its master, at any depth, and so does an instance in a group for its own. A line, a group and a shape of no master stand for no outline.
#[test]
fn the_shapes_that_stand_for_them_are_marked() {
    let shape = |id: u32, master: Option<u32>, master_shape: Option<u32>| {
        let mut shape = drawn(id, "Inh");
        (shape.master, shape.master_shape) = (master, master_shape);
        shape
    };
    let mut line = shape(16, None, Some(6));
    Arc::make_mut(&mut line.sheet).cells.insert(CellName::new("BeginX"), Cell::constant(Value::from_text("0")));
    let mut instance = group(10, Vec::new());
    instance.master = Some(1);
    let inner = group(11, Vec::new());
    let shapes = [
        (instance, None),
        (inner, Some(0)),
        (shape(12, None, Some(6)), Some(1)),
        (shape(13, None, Some(7)), Some(0)),
        (shape(14, Some(2), None), Some(1)),
        (shape(15, None, Some(6)), None),
        (line, Some(0)),
    ];
    let mut nodes: Vec<Node<'_>> = shapes.iter().map(|(shape, parent)| node(shape, *parent)).collect();
    let mut work = WriteWork::default();
    let mut marked = |set: Option<&ChangedMasters>| -> Vec<u32> {
        mark(set, &mut nodes, &mut work).unwrap();
        nodes.iter().filter(|node| node.of_changed_master).map(|node| node.id).collect()
    };
    assert_eq!(marked(None), Vec::<u32>::new());
    assert_eq!(marked(Some(&ChangedMasters::new())), Vec::<u32>::new());
    assert_eq!(marked(Some(&ChangedMasters::from([(1, Some(6)), (1, None), (2, None)]))), [12, 14]);
}
