use std::sync::Arc;

use crate::{Document, Master};

#[test]
fn a_master_added_to_a_drawing_has_a_mark_of_its_own_and_a_copy_of_the_drawing_keeps_it() {
    let mut drawing = Document::new_blank();
    let master = Master { id: 1, ..Master::default() };
    drawing.add_master(master.clone()).unwrap();
    let first = drawing.master(1).unwrap().mark.clone();
    assert!(!first.same(&master.mark), "a master that is added is another one than the one it was made from");
    let copy = drawing.clone();
    assert!(copy.master(1).unwrap().mark.same(&first), "an Undo gives the drawing back with the master it had");

    let mut changed = drawing.clone();
    Arc::make_mut(changed.masters.get_mut(0).unwrap()).name = Some(Arc::from("Crate"));
    assert!(changed.master(1).unwrap().mark.same(&first), "a change of a master leaves it the same master");

    drawing.masters.remove(0);
    drawing.add_master(master).unwrap();
    assert!(!drawing.master(1).unwrap().mark.same(&first), "a master with the number of one that is gone is not that one");
}

#[test]
fn marks_do_not_tell_two_drawings_apart() {
    let (mut a, mut b) = (Document::new_blank(), Document::new_blank());
    for drawing in [&mut a, &mut b] {
        drawing.add_master(Master { id: 1, ..Master::default() }).unwrap();
    }
    assert!(a.masters == b.masters);
}
