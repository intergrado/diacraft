use std::sync::Arc;

use diacraft_doc::{Document, Shape, ShapeList, Text, TextPart};
use diacraft_testkit::build::{DocBuilder, PageBuilder};

use super::*;

/// A shape `id` whose text is one field.
fn with_field(id: u32) -> Shape {
    let mut shape = Shape::new(id);
    shape.text = Some(Arc::new(Text { parts: vec![TextPart::Fld { ix: 0, text: Arc::from("") }], ..Text::default() }));
    shape
}

/// A drawing of one page that holds `shapes`.
fn page_of(shapes: Vec<Shape>) -> Document {
    let mut doc = DocBuilder::new().page(1, PageBuilder::new()).build();
    Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes = ShapeList::from_vec(shapes.into_iter().map(Arc::new).collect());
    doc
}

fn found(before: &Document, doc: &Document) -> Vec<(u32, Vec<Vec<u32>>)> {
    made_shapes(before, doc).into_iter().map(|(page, refs)| (page, refs.into_iter().map(|at| at.path).collect())).collect()
}

/// A page of 200 shapes is four chunks: the shape the edit added is found, and no shape the edit only wrote.
#[test]
fn a_shape_with_an_id_above_the_page_is_made_and_a_written_one_is_not() {
    let before = page_of((1..=200).map(with_field).collect());
    let mut doc = before.clone();
    for n in 0..200 {
        crate::draw::shape_mut(&mut doc, 1, &[n]).unwrap().name = Some("moved".into());
    }
    assert!(found(&before, &doc).is_empty());
    crate::draw::page_mut(&mut doc, 1).unwrap().push_shape(Arc::new(with_field(201)));
    assert_eq!(found(&before, &doc), [(1, vec![vec![200]])]);
}

/// A shape put into a new group keeps its `ID`: the group is made, what it holds is not.
#[test]
fn a_shape_moved_into_a_group_is_not_made() {
    let before = page_of(vec![with_field(1), with_field(2)]);
    let mut group = with_field(3);
    group.children = ShapeList::from_vec(vec![Arc::new(with_field(1)), Arc::new(with_field(2))]);
    let doc = page_of(vec![group]);
    assert_eq!(found(&before, &doc), [(1, vec![vec![0]])]);
}

/// Every shape of a page the edit added is made, whatever its `ID`.
#[test]
fn every_shape_of_an_added_page_is_made() {
    let before = page_of(vec![with_field(7)]);
    let mut doc = before.clone();
    let mut added = (**doc.pages.get(0).unwrap()).clone();
    added.id = 2;
    doc.pages.push(Arc::new(added));
    assert_eq!(found(&before, &doc), [(2, vec![vec![0]])]);
}
