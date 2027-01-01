//! Which master of a drawing is the one it was, before and after a person changed it.

use std::sync::Arc;

use diacraft_doc::{Master, Shape, ShapeList};

use super::super::tests::{A, B, C, master};
use super::Lasting;

/// `master` with one more shape.
fn redrawn(mut master: Master) -> Master {
    master.shapes.push(Arc::new(Shape::new(6)));
    master
}

/// Catches a master with a `BaseID` that is another one after a change of its name, its shapes and its `UniqueID`.
#[test]
fn a_master_with_a_base_id_is_the_one_it_was_whatever_was_changed() {
    let was = master(3, "Box", Some(A), Some(B));
    let changed = redrawn(master(3, "Disc", Some(C), Some(&B.to_ascii_lowercase())));
    assert!(Lasting::is_still(&changed, &was));
    assert_eq!(Lasting::of(&changed), Lasting::of(&was));
    assert!(!Lasting::is_still(&master(4, "Box", Some(A), Some(B)), &was), "another `ID`");
    for base in [Some(A), None] {
        assert!(!Lasting::is_still(&master(3, "Box", Some(A), base), &was), "{base:?}");
    }
}

/// Catches a rename that makes another master of one with no `BaseID`, and one that came in under the `ID` of a master that is gone, taken for it.
#[test]
fn a_master_with_no_base_id_is_the_one_it_was_by_its_name_or_by_its_shapes() {
    let was = master(3, "Box", None, None);
    let renamed = master(3, "Disc", Some(C), None);
    assert!(Lasting::is_still(&renamed, &was) && Lasting::is_renamed(&renamed, &was));
    let numbered = redrawn(master(3, "Box.1", Some(C), None));
    assert!(Lasting::is_still(&numbered, &was) && !Lasting::is_renamed(&numbered, &was));
    let another = redrawn(master(3, "Disc", Some(C), None));
    assert!(!Lasting::is_still(&another, &was) && !Lasting::is_renamed(&another, &was));
    assert!(!Lasting::is_still(&master(4, "Disc", Some(C), None), &was), "another `ID`");
    // Two that have no shape hold the same, and that says nothing.
    let empty = |name: &str| Master { shapes: ShapeList::default(), ..master(3, name, None, None) };
    assert!(!Lasting::is_still(&empty("Disc"), &empty("Box")) && !Lasting::is_renamed(&empty("Disc"), &empty("Box")));
    assert!(Lasting::is_still(&empty("Box"), &empty("Box")));
}
