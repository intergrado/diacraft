//! The walk that finds the shapes an edit made.

use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::*;

fn page(shapes: Vec<ShapeBuilder>) -> Page {
    let page = shapes.into_iter().fold(PageBuilder::new(), PageBuilder::shape);
    DocBuilder::new().page(1, page).build().page(1).unwrap().clone()
}

fn new_ones(was: Option<&Page>, now: &Page) -> Vec<u32> {
    let mut ids: Vec<u32> = NewShapes::of(was, now).iter().map(|(_, shape)| shape.id).collect();
    ids.sort_unstable();
    ids
}

/// A shape that was on the page is not new where it stands now: in another place of the list, in a group made of it, or out of its group. The group is, and so is each member that came with it.
#[test]
fn a_shape_that_only_went_elsewhere_is_not_new() {
    let one = ShapeBuilder::new;
    let was = page(vec![one(1), one(2), one(3).child(one(4))]);
    assert_eq!(new_ones(Some(&was), &was.clone()), [] as [u32; 0]);
    assert_eq!(new_ones(None, &was), [1, 2, 3, 4], "a page that was not there");
    assert_eq!(new_ones(Some(&was), &page(vec![one(3).child(one(4)), one(2), one(1)])), [] as [u32; 0], "another order");
    assert_eq!(new_ones(Some(&was), &page(vec![one(9).child(one(1)).child(one(2)), one(3), one(4)])), [9], "a group made and one taken apart");
    assert_eq!(new_ones(Some(&was), &page(vec![one(1), one(2), one(3).child(one(4)).child(one(5)), one(6).child(one(7))])), [5, 6, 7]);
}

/// The place that the walk gives is the place of the shape on the page.
#[test]
fn the_place_of_a_new_shape_is_where_it_stands() {
    let was = page(vec![ShapeBuilder::new(1)]);
    let now = page(vec![ShapeBuilder::new(1), ShapeBuilder::new(2).child(ShapeBuilder::new(3))]);
    let found = NewShapes::of(Some(&was), &now);
    let at: Vec<(u32, &[u32])> = found.iter().map(|(at, shape)| (shape.id, at.path.as_slice())).collect();
    assert_eq!(at, [(2, &[1][..]), (3, &[1, 0])]);
}
