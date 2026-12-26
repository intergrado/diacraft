use super::*;

fn list(shapes: Vec<Shape>) -> ShapeList {
    ShapeList::from_vec(shapes.into_iter().map(Arc::new).collect())
}

fn group(id: u32, members: Vec<Shape>) -> Shape {
    Shape { children: list(members), ..Shape::new(id) }
}

/// The shapes that `asked` is asked of, by the path of each.
fn asked_of(old: &ShapeList, new: &ShapeList) -> Vec<Vec<u32>> {
    changed_shapes(old, new, Owner::Page(1), &mut |was, now| was.id == now.id).into_iter().map(|at| at.path).collect()
}

/// Only what is another copy is asked about: a group before its members, and what is the same allocation never.
#[test]
fn only_what_was_copied_is_asked_about() {
    let old = list((1..=300).map(Shape::new).chain([group(400, vec![Shape::new(401), Shape::new(402)])]).collect());
    let mut new = old.clone();
    assert_eq!(asked_of(&old, &new), Vec::<Vec<u32>>::new());
    let _ = Arc::make_mut(new.get_mut(2).unwrap());
    let member = Arc::make_mut(new.get_mut(300).unwrap()).children.get_mut(1).unwrap();
    let _ = Arc::make_mut(member);
    assert_eq!(asked_of(&old, &new), [vec![2], vec![300], vec![300, 1]]);
}

/// A shape in another place is compared with the one of its `ID`; one that was not there is not asked about.
#[test]
fn a_shape_that_stands_elsewhere_is_compared_with_the_one_of_its_id() {
    let old = list((1..=5).map(Shape::new).collect());
    let mut moved: Vec<Shape> = (2..=5).map(Shape::new).collect();
    moved.push(Shape::new(9));
    assert_eq!(asked_of(&old, &list(moved)), [vec![0], vec![1], vec![2], vec![3]]);
}
