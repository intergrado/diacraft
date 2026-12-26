//! The ends of a search for a way past the shapes: an end glued to a point, or free, leaves from where it is as its point faces, or any way.
//!
//! **Not proved here:** the search itself (`diacraft_route`, whose harnesses are its own), the field's queries of the obstacles, the curve and the label's place (floats along
//! paths). Their tests hold them.

use super::*;

fn any_dir() -> first_try::Dir {
    match kani::any::<u8>() % 4 {
        0 => first_try::Dir::Right,
        1 => first_try::Dir::Up,
        2 => first_try::Dir::Left,
        _ => first_try::Dir::Down,
    }
}

/// `starts` and `router_way` for an end glued to a point or free, each of the four ways and none: it leaves from where it is, only that way, the same way in the router's terms, or any
/// way; and no way is the way back.
#[kani::proof]
fn an_end_of_a_search_leaves_by_the_way_its_point_faces_or_any_way() {
    let (x, y): (f64, f64) = (kani::any(), kani::any());
    let at = Point::new(x, y);
    let dir = if kani::any() { Some(any_dir()) } else { None };
    let found = starts(at, &EndFacts { dir, outline_point: kani::any(), whole: kani::any(), has_points: kani::any(), ..EndFacts::default() });
    assert!(found.len() == 1);
    let Some(&(place, way)) = found.first() else { return };
    assert!(place.x.to_bits() == x.to_bits() && place.y.to_bits() == y.to_bits());
    assert!(way == dir.map(router_way));
    if let Some(dir) = dir {
        let back = router_way(match dir {
            first_try::Dir::Right => first_try::Dir::Left,
            first_try::Dir::Left => first_try::Dir::Right,
            first_try::Dir::Up => first_try::Dir::Down,
            first_try::Dir::Down => first_try::Dir::Up,
        });
        assert!(router_way(dir) != back);
    }
}
