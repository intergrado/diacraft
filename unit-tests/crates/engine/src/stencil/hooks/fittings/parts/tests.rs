//! The reading of the parts of a page: their ends, what is joined to them, and what a file may hold instead.

use super::*;
use crate::Session;
use crate::stencil::hooks::fittings::tests::{drop_at, us, write};

/// What is told of one end of a part: its number, its direction in whole hundredths, the place of its size and whether it is free.
type Told = (u32, Option<(i32, i32)>, usize, bool);

fn parts(s: &Session) -> Parts {
    Parts::read(s.document().unwrap(), 1, &[])
}

/// What is told of each end of a part.
fn told(parts: &Parts, id: u32) -> Vec<Told> {
    let hundredths = |n: f64| (n * 100.0).round() as i32;
    let ends = parts.get(id).unwrap().ends.iter();
    ends.map(|end| (end.number, end.direction.map(|(x, y)| (hundredths(x), hundredths(y))), end.size, end.is_free)).collect()
}

/// A comparison of sizes reads the nearest whole number of the list.
#[test]
fn a_place_is_read_as_the_nearest_there_is() {
    let read = [f64::NAN, f64::NEG_INFINITY, -3.0, 0.4, 2.6, 6.0, 6.2, 1e300, f64::INFINITY].map(place_in_list);
    assert_eq!(read, [0, 0, 0, 0, 3, 6, 6, 6, 6]);
}

/// The shape and the point of a formula, whatever it adds to them.
#[test]
fn a_formula_names_the_end_that_it_reads_first() {
    let made = "Sheet.12!PinX+(1*(Sheet.12!Connections.X3-Sheet.12!LocPinX))*COS(Sheet.12!Angle)-((1*(Connections.X1-LocPinX))*COS(Angle))";
    assert_eq!(point_named(made), Some((12, 3)));
    let others =
        ["4 in", "Sheet.12!PinX", "Connections.X3", "Sheet.12!Connections.Xy", "Sheet.12!Connections.X99999999999", "\"Sheet.12!Connections.X3\""];
    for none in others {
        assert_eq!(point_named(none), None, "{none}");
    }
}

/// The ends of a part that nothing is joined to, and no other shape of the page.
#[test]
fn the_ends_of_a_part_have_its_places_directions_and_sizes() {
    let mut s = us();
    s.execute("shape.drop", &serde_json::json!({"master": "rectangle", "page": 1, "x": 1.0, "y": 1.0})).unwrap();
    let tee = drop_at(&mut s, "sanitary-tee", 96.0, 60.0);
    write(&mut s, tee, "Prop.Branch", "\"2 in\"");
    let reducer = drop_at(&mut s, "reducer", 30.0, 60.0);
    let pipe = drop_at(&mut s, "pipe", 40.0, 90.0);
    let parts = parts(&s);
    assert_eq!(parts.all().iter().map(|part| (part.id, part.is_pipe)).collect::<Vec<_>>(), [(tee, false), (reducer, false), (pipe, true)]);
    assert_eq!(told(&parts, tee), [(1, Some((0, -100)), 3, true), (2, Some((0, 100)), 3, true), (3, Some((100, 0)), 2, true)]);
    assert_eq!(told(&parts, reducer), [(1, Some((100, 0)), 3, true), (2, Some((-100, 0)), 2, true)]);
    assert_eq!(told(&parts, pipe), [(1, Some((100, 0)), 3, true), (2, Some((-100, 0)), 3, true)]);
    let ends: Vec<Point> = parts.get(pipe).unwrap().ends.iter().map(|end| end.place).collect();
    assert!((ends[0].0 - 52.0).abs() < 1e-9 && (ends[1].0 - 28.0).abs() < 1e-9 && ends.iter().all(|end| (end.1 - 90.0).abs() < 1e-9), "{ends:?}");
}

/// What is joined is not free, on either side, and the walk along the joins finds what hangs on a part.
#[test]
fn the_two_ends_of_a_join_are_not_free_and_what_hangs_on_a_part_is_found() {
    let mut s = us();
    let tee = drop_at(&mut s, "sanitary-tee", 96.0, 60.0);
    let bend = drop_at(&mut s, "quarter-bend", 99.6, 60.6);
    let pipe = drop_at(&mut s, "pipe", 94.7, 64.0);
    let parts = parts(&s);
    let free = |id: u32| told(&parts, id).iter().map(|end| end.3).collect::<Vec<bool>>();
    assert_eq!((free(tee), free(bend), free(pipe)), (vec![true, false, false], vec![false, true], vec![false, true]));
    assert_eq!((parts.partner((tee, 3)), parts.partner((bend, 1)), parts.partner((tee, 2))), (Some((bend, 1)), Some((tee, 3)), Some((pipe, 1))));
    assert_eq!(parts.get(bend).unwrap().holds_by, Some(Hold { own: 1, by: tee, end: 3 }));
    assert_eq!(parts.hanging_on(&[tee], MAX_CHAIN), Some(HashSet::from([bend, pipe])));
    assert_eq!((parts.hanging_on(&[bend], MAX_CHAIN), parts.hanging_on(&[tee], 1)), (Some(HashSet::new()), None));
    // The pipe carries the tee's inlet on: its other end is an inlet too, though it is the end of the line it was drawn from.
    assert_eq!((parts.role((pipe, 2)), parts.role((tee, 1)), parts.role((bend, 2))), (Role::Inlet, Role::Outlet, Role::Inlet));
}

/// On a pipe that is glued to nothing the begin is an inlet and the end an outlet, and a pipe glued to an outlet carries that on.
#[test]
fn a_pipe_carries_the_role_of_the_end_that_it_is_glued_to() {
    let mut s = us();
    let loose = drop_at(&mut s, "pipe", 40.0, 90.0);
    let tee = drop_at(&mut s, "sanitary-tee", 96.0, 60.0);
    let below = drop_at(&mut s, "pipe", 94.7, 56.0);
    let further = drop_at(&mut s, "pipe", 94.7, 32.1);
    let parts = parts(&s);
    assert_eq!((parts.role((loose, 1)), parts.role((loose, 2))), (Role::Outlet, Role::Inlet));
    assert_eq!(parts.partner((below, 2)), Some((tee, 1)));
    assert_eq!((parts.role((below, 1)), parts.partner((further, 2)), parts.role((further, 1))), (Role::Outlet, Some((below, 1)), Role::Outlet));
}

/// A part that lacks its points has no ends, and one that names a shape that is not there is free.
#[test]
fn a_part_without_points_has_no_ends_and_one_without_its_holder_is_free() {
    let mut s = us();
    let tee = drop_at(&mut s, "sanitary-tee", 96.0, 60.0);
    let bend = drop_at(&mut s, "quarter-bend", 99.6, 60.6);
    let mut doc = s.document().unwrap().clone();
    // A tee of its own in the place of the first, which holds the master's cells but no point.
    let at = page_index::find_shape(&doc, 1, tee).unwrap();
    let master = doc.shape(&at).and_then(|shape| shape.master).and_then(|id| doc.master(id)).unwrap();
    let mut bare = Shape { id: 900, ..Shape::clone(master.shapes.iter().next().unwrap()) };
    Arc::make_mut(&mut bare.sheet).remove_sections(|section| section.name.as_str() == "Connection");
    let page = crate::draw::page_mut(&mut doc, 1).unwrap();
    page.shapes = page.shapes.iter().filter(|shape| shape.id != tee).cloned().chain([Arc::new(bare)]).collect();
    let parts = Parts::read(&doc, 1, &[]);
    let held = parts.get(bend).unwrap();
    assert_eq!((held.holds_by, held.ends.iter().all(|end| end.is_free)), (None, true));
    let bare = parts.get(900).unwrap();
    assert_eq!((bare.ends.len(), bare.drawn), (0, Drawn { run: 3, second: 3 }));
}
