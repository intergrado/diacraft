//! What holds two things of a page in the file.

use super::{Home, Homes};
use crate::bpmnfile::write::stands::{Owner, Stand, Stands};

/// The place of something in the sub-process `inside`, `depth` sub-processes deep, or in the pool `pool`.
fn stand(inside: Option<usize>, pool: Option<usize>, depth: usize) -> Option<Stand> {
    Some(Stand { inside, pool, lane: None, depth })
}

/// Two pools. The first has the sub-process 0 with the sub-process 1 and the step 2 in it, the step 3 in the inner one, and the step 4 beside both. The second has the step 5. The step 6, the
/// data 7 and the sub-process 8 with the step 9 stand in no pool, and 10 is hidden.
fn stands() -> Stands {
    let elements = vec![
        stand(None, Some(0), 0),
        stand(Some(0), Some(0), 1),
        stand(Some(0), Some(0), 1),
        stand(Some(1), Some(0), 2),
        stand(None, Some(0), 0),
        stand(None, Some(1), 0),
        stand(None, None, 0),
        stand(None, None, 0),
        stand(None, None, 0),
        stand(Some(8), None, 1),
        None,
    ];
    Stands { elements, ..Stands::default() }
}

/// A flow stands in the innermost sub-process that holds both of its ends, and in the process of its source when its ends are in two processes.
#[test]
fn a_flow_stands_in_what_holds_both_of_its_ends() {
    let stands = stands();
    let homes = Homes::new(&stands, false, true);
    let cases = [
        ((2, 2), Owner::Inside(0), "a step and itself"),
        ((2, 3), Owner::Inside(0), "a step and one deeper"),
        ((3, 2), Owner::Inside(0), "the same the other way"),
        ((3, 4), Owner::Pool(0), "a step two deep and one of the process"),
        ((3, 3), Owner::Inside(1), "the inner one alone"),
        ((3, 5), Owner::Pool(0), "two pools, from the first"),
        ((5, 3), Owner::Pool(1), "two pools, from the second"),
        ((9, 5), Owner::Page, "from the page to a pool"),
    ];
    for ((from, to), owner, what) in cases {
        assert_eq!(homes.of_sequence(from, to), Some(owner), "{what}");
    }
    assert_eq!(homes.of_sequence(3, 10), None, "a hidden step is not in the file");
}

/// An association stands where a flow would, and in the collaboration when its ends are in two processes or one of them stands there.
#[test]
fn an_association_between_two_processes_stands_in_the_collaboration() {
    let stands = stands();
    let homes = Homes::new(&stands, false, true);
    let at = |element: usize| Home::In(homes.element(element).unwrap());
    let cases = [
        (at(3), at(2), Home::In(Owner::Inside(0))),
        (at(3), at(5), Home::Between),
        (at(6), at(4), Home::Between),
        (at(6), at(9), Home::In(Owner::Page)),
        (Home::Between, at(4), Home::Between),
        (at(4), Home::Between, Home::Between),
        (Home::Root, at(4), Home::Between),
        (Home::Root, Home::Root, Home::Between),
    ];
    for (from, to, home) in cases {
        assert_eq!(homes.of_association(from, to), home, "{from:?} and {to:?}");
    }
}

/// A page that is a plain process has no collaboration, so an association of a message stands in what holds its other end until a message flow makes one.
#[test]
fn without_a_collaboration_an_association_of_a_message_stands_in_the_process() {
    let stands = stands();
    let mut homes = Homes::new(&stands, false, false);
    assert_eq!(homes.of_association(Home::Root, Home::In(Owner::Inside(8))), Home::In(Owner::Inside(8)));
    assert_eq!(homes.of_association(Home::Root, Home::Root), Home::In(Owner::Page));
    homes.have_collaboration();
    assert_eq!(homes.of_association(Home::Root, Home::In(Owner::Inside(8))), Home::Between);
}

/// Data in no pool goes in the process of the first step it is joined to, and not in the sub-process of it. Data in a pool stays.
#[test]
fn data_outside_the_pools_goes_to_the_first_step_joined_to_it() {
    let stands = stands();
    let mut homes = Homes::new(&stands, false, true);
    assert_eq!(homes.element(7), Some(Owner::Page));
    homes.move_data(7, 10);
    assert_eq!(homes.element(7), Some(Owner::Page), "a hidden step takes nothing");
    homes.move_data(7, 3);
    homes.move_data(7, 5);
    assert_eq!(homes.element(7), Some(Owner::Pool(0)));
    homes.move_data(4, 5);
    assert_eq!(homes.element(4), Some(Owner::Pool(0)));
}

/// On the page of a sub-process everything outside its expanded sub-processes stands in that sub-process, whichever pool it is drawn in, and nothing there is a process.
#[test]
fn the_page_of_a_sub_process_is_one_thing() {
    let stands = stands();
    let homes = Homes::new(&stands, true, false);
    assert_eq!(homes.of_sequence(4, 5), Some(Owner::Page));
    assert!(!homes.is_process(Owner::Page) && !homes.is_process(Owner::Inside(0)));
    let homes = Homes::new(&stands, false, false);
    assert!(homes.is_process(Owner::Page) && homes.is_process(Owner::Pool(1)));
}

#[test]
fn a_sub_process_holds_what_stands_deeper_in_it() {
    let stands = stands();
    let homes = Homes::new(&stands, false, false);
    assert!(homes.is_in(Owner::Inside(1), 0) && homes.is_in(Owner::Inside(0), 0));
    assert!(!homes.is_in(Owner::Inside(0), 1) && !homes.is_in(Owner::Pool(0), 0) && !homes.is_in(Owner::Page, 8));
}
