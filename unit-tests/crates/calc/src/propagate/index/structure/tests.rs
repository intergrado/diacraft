//! The structure of an instance: what makes two instances alike, and where its shapes are.

use diacraft_doc::{Document, MAX_SHAPE_DEPTH, Owner, ShapeRef, SheetRef};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::Structure;
use crate::eval::{Budget, EvalCtx, EvalOptions, Evaluator};
use crate::recalc::walk_page;

/// An instance of the master 10, `ID` `id`, with a group of two members and a member after it.
fn instance(id: u32) -> ShapeBuilder {
    let member = |n: u32| ShapeBuilder::new(id + n).master_shape(n);
    ShapeBuilder::new(id).group().master(10).child(member(2).group().child(member(3)).child(member(4))).child(member(5))
}

fn page_of(shapes: Vec<ShapeBuilder>) -> Document {
    DocBuilder::new().page(1, shapes.into_iter().fold(PageBuilder::new(), PageBuilder::shape)).build()
}

fn structure(doc: &Document, path: &[u32]) -> Option<Structure> {
    let mut ctx = EvalCtx::new(EvalOptions::default(), Budget::default());
    Structure::of(&mut Evaluator::new(doc, &mut ctx), &ShapeRef { owner: Owner::Page(1), path: path.to_vec() })
}

#[test]
fn two_instances_with_their_members_in_the_same_places_have_one_structure() {
    let other = instance(100).cell("Width", "7").named("Other", "Other");
    let doc = page_of(vec![instance(10), other]);
    assert_eq!(structure(&doc, &[0]), structure(&doc, &[1]));
}

#[test]
fn an_instance_with_a_member_less_moved_deleted_or_of_its_own_master_has_another_structure() {
    let member = |id: u32, n: u32| ShapeBuilder::new(id).master_shape(n);
    let of = |members: Vec<ShapeBuilder>| members.into_iter().fold(ShapeBuilder::new(1).group().master(10), ShapeBuilder::child);
    let doc = page_of(vec![
        of(vec![member(2, 2), member(3, 3)]),
        of(vec![member(5, 2)]),
        of(vec![member(7, 3), member(8, 2)]),
        of(vec![member(10, 2), member(11, 3).deleted()]),
        of(vec![member(13, 2), member(14, 3).master(10)]),
        ShapeBuilder::new(15).group().child(of(vec![member(17, 2), member(18, 3)])),
    ]);
    let whole = structure(&doc, &[0]);
    assert!(whole.is_some());
    for path in [&[1][..], &[2], &[3], &[4], &[5, 0]] {
        assert_ne!(structure(&doc, path), whole, "{path:?}");
    }
}

#[test]
fn the_paths_are_those_of_a_walk_of_the_page() {
    let doc = page_of(vec![ShapeBuilder::new(1), instance(10)]);
    let mut walked = Vec::new();
    walk_page(&doc, 1, &mut |sheet, _| {
        if let SheetRef::Shape(at) = sheet
            && let Some(below) = at.path.strip_prefix(&[1])
        {
            walked.push(below.to_vec());
        }
    });
    assert_eq!(walked.len(), 5);
    assert_eq!(structure(&doc, &[1]).unwrap().paths().collect::<Vec<_>>(), walked);
}

/// What is under a member with a master of its own stands for shapes of that master, and the places of the members after it are as they are.
#[test]
fn an_instance_in_an_instance_is_one_shape_of_it() {
    let doc = page_of(vec![ShapeBuilder::new(1).group().master(11).child(instance(10)).child(ShapeBuilder::new(30).master_shape(2))]);
    assert_eq!(structure(&doc, &[0]).unwrap().paths().collect::<Vec<_>>(), [vec![], vec![0], vec![1]]);
    assert_eq!(structure(&doc, &[0, 0]).unwrap().len(), 5);
}

#[test]
fn no_shape_is_looked_at_deeper_than_a_walk_goes_and_none_when_the_steps_run_out() {
    let mut nested = ShapeBuilder::new(1).master_shape(1);
    for id in 2..=u32::try_from(MAX_SHAPE_DEPTH).unwrap() + 5 {
        nested = ShapeBuilder::new(id).group().master_shape(1).child(nested);
    }
    let doc = page_of(vec![nested]);
    assert_eq!(structure(&doc, &[0]).unwrap().len(), MAX_SHAPE_DEPTH);
    let mut ctx = EvalCtx::new(EvalOptions::default(), Budget::with_steps(20));
    assert_eq!(Structure::of(&mut Evaluator::new(&doc, &mut ctx), &ShapeRef { owner: Owner::Page(1), path: vec![0] }), None);
}
