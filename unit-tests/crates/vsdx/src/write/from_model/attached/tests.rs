//! Only the shapes that a save gives other foreign data, and the groups that hold them, are copied.

use std::sync::Arc;

use diacraft_doc::{ForeignData, MAX_SHAPE_DEPTH, Shape, ShapeList};

use super::attached;
use crate::write::{R, WriteError};

/// A shape that shows a picture that names no relationship.
fn picture(id: u32) -> Arc<Shape> {
    Arc::new(Shape { id, foreign: Some(Arc::new(ForeignData::default())), ..Shape::default() })
}

fn group(id: u32, members: Vec<Arc<Shape>>) -> Arc<Shape> {
    Arc::new(Shape { id, children: ShapeList::from_vec(members), ..Shape::default() })
}

/// The foreign data that names the relationship `rId1`, for a shape that has foreign data.
fn with_id(shape: &Arc<Shape>) -> R<Option<ForeignData>> {
    Ok(shape.foreign.as_ref().map(|foreign| ForeignData { rel_id: Some(Arc::from("rId1")), ..ForeignData::clone(foreign) }))
}

/// How many shapes of `made` are another allocation than the shape of `list` in the same place.
fn copies(list: &ShapeList, made: &ShapeList) -> usize {
    assert_eq!(list.len(), made.len());
    list.iter().zip(made.iter()).filter(|(was, is)| !Arc::ptr_eq(was, is)).count()
}

fn rel_of(shape: &Shape) -> Option<&str> {
    shape.foreign.as_ref().and_then(|foreign| foreign.rel_id.as_deref())
}

#[test]
fn one_picture_among_sixty_thousand_shapes_copies_one_shape() {
    let at = 41_234;
    let list: ShapeList = (0..60_000).map(|id| if id == at { picture(id) } else { Arc::new(Shape::new(id)) }).collect();
    let mut asked = 0;
    let made = attached(&list, 0, &mut |shape: &Arc<Shape>| {
        asked += 1;
        with_id(shape)
    });
    let made = made.unwrap().expect("one shape has a relationship now");
    assert_eq!(asked, 60_000, "every shape is asked for once");
    assert_eq!(copies(&list, &made), 1);
    assert_eq!(rel_of(made.get(at as usize).unwrap()), Some("rId1"));
    assert_eq!(rel_of(list.get(at as usize).unwrap()), None, "the model is as it was");
    // The list itself is shared but for the piece of it that holds the shape.
    assert_eq!(list.shared_chunks_with(&made), list.chunk_count() - 1);
}

#[test]
fn a_list_in_which_no_shape_is_given_anything_is_the_models() {
    let list = ShapeList::from_vec(vec![picture(1), group(2, vec![picture(3)])]);
    assert!(attached(&list, 0, &mut |_: &Arc<Shape>| Ok(None)).unwrap().is_none());
}

#[test]
fn a_picture_in_a_group_copies_the_group_and_the_picture_and_no_other_member() {
    let list = ShapeList::from_vec(vec![
        Arc::new(Shape::new(1)),
        group(2, vec![Arc::new(Shape::new(3)), group(4, vec![picture(5), Arc::new(Shape::new(6))]), Arc::new(Shape::new(7))]),
        group(8, vec![Arc::new(Shape::new(9))]),
    ]);
    let made = attached(&list, 0, &mut with_id).unwrap().expect("a member has a relationship now");
    assert_eq!(copies(&list, &made), 1);
    let (was, is) = (&list.get(1).unwrap().children, &made.get(1).unwrap().children);
    assert_eq!(copies(was, is), 1);
    let (was, is) = (&was.get(1).unwrap().children, &is.get(1).unwrap().children);
    assert_eq!(copies(was, is), 1);
    assert_eq!(rel_of(is.get(0).unwrap()), Some("rId1"));
}

#[test]
fn a_group_that_is_a_picture_too_is_given_both() {
    let mut both = Shape::clone(&picture(1));
    both.children = ShapeList::from_vec(vec![picture(2)]);
    let made = attached(&ShapeList::from_vec(vec![Arc::new(both)]), 0, &mut with_id).unwrap().unwrap();
    let group = made.get(0).unwrap();
    assert_eq!((rel_of(group), rel_of(group.children.get(0).unwrap())), (Some("rId1"), Some("rId1")));
}

#[test]
fn shapes_nested_past_the_cap_of_the_model_and_an_error_of_one_shape_are_errors() {
    let most = u32::try_from(MAX_SHAPE_DEPTH).unwrap();
    let nested = |levels: u32| (1..levels).fold(vec![picture(0)], |inner, id| vec![group(id, inner)]).into_iter().collect::<ShapeList>();
    assert!(attached(&nested(most), 0, &mut with_id).unwrap().is_some());
    let refused = attached(&nested(most + 1), 0, &mut with_id).unwrap_err();
    assert!(matches!(refused, WriteError::Limit("levels of nested shapes")), "{refused}");
    let refused =
        attached(&nested(3), 0, &mut |shape: &Arc<Shape>| if shape.id == 1 { Err(WriteError::Limit("no id")) } else { Ok(None) }).unwrap_err();
    assert!(matches!(refused, WriteError::Limit("no id")), "{refused}");
}
