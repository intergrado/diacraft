//! A shape that two containers hold, both of them moved (`docs/commands/containers.md`, "Membership and what follows"): it goes the way of the innermost one, the smallest box, and of two
//! boxes of one size the one drawn later. DiaCraft makes a shape a direct member of one container, so the second tie here is written into the document, as a file of another program holds it. Lengths are
//! inches.

use diacraft_engine::Session;
use diacraft_engine::draw::shape_corners;
use serde_json::{Value as Json, json};

use crate::draw::container::container::{add_container, boxed, members, order};
use crate::draw::protect::protect::put_ties;
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::{blank_session, check_session, run};

/// How the two containers stand to each other. The first is the one that leads: the smaller, the inner, or the one of the two same size that is drawn later.
#[derive(Clone, Copy, Debug)]
enum Pair {
    Overlapping,
    Nested,
    SameSize,
}

/// A page with a shape `m` that two containers hold and a shape `anchor` far to the left to align to.
struct Held {
    s: Session,
    m: u32,
    anchor: u32,
    /// The container that leads.
    lead: u32,
    other: u32,
}

/// Writes the ties of shape `id`: each code and the shapes it names.
fn tie(s: &mut Session, id: u32, calls: &[(u32, &[u32])]) {
    put_ties(s, id, &calls.iter().map(|(code, ids)| (*code, ids.to_vec())).collect());
}

/// Two containers that both hold `m`. `lead_on_top` says which of the two is drawn later: the leading one, or the other. Of two boxes of one size the one drawn later leads.
fn held(pair: Pair, lead_on_top: bool) -> Held {
    let mut s = blank_session();
    let m = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    let anchor = drop_shape(&mut s, "rectangle", 0.5, 9.5);
    let (first, second) = match pair {
        Pair::Overlapping => {
            let small = add_container(&mut s, json!({"ids": [m]}));
            (small, add_container(&mut s, json!({"x": 5.0, "y": 4.0, "width": 4.5, "height": 2.5})))
        }
        Pair::Nested => {
            let inner = add_container(&mut s, json!({"ids": [m]}));
            (inner, add_container(&mut s, json!({"ids": [inner]})))
        }
        Pair::SameSize => {
            // Apart, so that neither is put into the other when it is added.
            let left = add_container(&mut s, json!({"x": 3.0, "y": 4.0, "width": 2.0, "height": 1.5}));
            (left, add_container(&mut s, json!({"x": 6.0, "y": 4.0, "width": 2.0, "height": 1.5})))
        }
    };
    let (lead, other) = if matches!(pair, Pair::SameSize) && lead_on_top { (second, first) } else { (first, second) };
    // Neither box follows its members: what is measured is the move.
    run(&mut s, "container.auto_resize", json!({"ids": [first, second], "mode": "none"}));
    tie(&mut s, m, &[(4, &[first, second])]);
    match pair {
        Pair::Overlapping => tie(&mut s, second, &[(1, &[m])]),
        Pair::Nested => tie(&mut s, second, &[(1, &[first, m])]),
        Pair::SameSize => {
            for c in [first, second] {
                tie(&mut s, c, &[(1, &[m])]);
            }
        }
    }
    // The leader of two of one size is the one drawn later, whatever `lead_on_top` says: it then says which of the two that is.
    let behind = match pair {
        Pair::SameSize => other,
        _ if lead_on_top => other,
        _ => lead,
    };
    run(&mut s, "shape.order", json!({"ids": [behind], "to": "back", "page": 1}));
    let places = order(doc(&s));
    let place = |id: u32| places.iter().position(|p| *p == id).unwrap();
    let lead_is_later = lead_on_top || matches!(pair, Pair::SameSize);
    assert_eq!(place(lead) > place(other), lead_is_later, "{pair:?}: the drawing order is as asked: {places:?}");
    for c in [lead, other] {
        assert!(members(&mut s, c).contains(&m), "{pair:?}: {c} holds {m}");
    }
    Held { s, m, anchor, lead, other }
}

fn area(s: &Session, id: u32) -> f64 {
    let (x0, y0, x1, y1) = boxed(doc(s), id);
    (x1 - x0) * (y1 - y0)
}

/// The lower left corner of shape `id`.
fn place(s: &Session, id: u32) -> (f64, f64) {
    shape_corners(doc(s), 1, id).unwrap_or_else(|| panic!("no shape {id}"))[0]
}

/// How far each of `ids` went by `edit`.
fn ways(s: &mut Session, ids: &[u32], edit: impl FnOnce(&mut Session) -> Json) -> Vec<(f64, f64)> {
    let was: Vec<(f64, f64)> = ids.iter().map(|id| place(s, *id)).collect();
    edit(s);
    ids.iter().zip(was).map(|(id, was)| (place(s, *id).0 - was.0, place(s, *id).1 - was.1)).collect()
}

fn near(what: &str, got: (f64, f64), want: (f64, f64)) {
    assert!((got.0 - want.0).abs() < 1.0e-6 && (got.1 - want.1).abs() < 1.0e-6, "{what}: went {got:?}, want {want:?}");
}

/// Aligns the left edges of both containers to the anchor, in either order of the ids, and asks that the shape went as far as the leading one, not the other.
fn goes_with_the_leader(pair: Pair) {
    for lead_on_top in [false, true] {
        for swapped in [false, true] {
            let mut h = held(pair, lead_on_top);
            let what = format!("{pair:?}, leader on top {lead_on_top}, ids swapped {swapped}");
            let (lead, other) = (area(&h.s, h.lead), area(&h.s, h.other));
            if matches!(pair, Pair::SameSize) {
                assert!((lead - other).abs() < 1.0e-6, "{what}: the boxes are of one size: {lead} and {other}");
            } else {
                assert!(lead < other, "{what}: the leader is the smaller box: {lead} and {other}");
            }
            let ids = if swapped { [h.anchor, h.other, h.lead] } else { [h.anchor, h.lead, h.other] };
            let went = ways(&mut h.s, &[h.lead, h.other, h.m], |s| run(s, "shape.align", json!({"ids": ids, "how": "left"})));
            assert!((went[0].0 - went[1].0).abs() > 1.0e-3, "{what}: the containers go different distances: {went:?}");
            near(&what, went[2], went[0]);
            assert_eq!(check_session(&h.s), Ok(()), "{what}");
        }
    }
}

#[test]
fn a_member_of_two_overlapping_containers_goes_with_the_smaller_one() {
    goes_with_the_leader(Pair::Overlapping);
}

#[test]
fn a_member_of_a_container_and_of_the_one_round_it_goes_with_the_inner_one() {
    goes_with_the_leader(Pair::Nested);
}

#[test]
fn a_member_of_two_containers_of_one_size_goes_with_the_one_drawn_later() {
    goes_with_the_leader(Pair::SameSize);
}

/// The leader may not be moved sideways, so the shape goes no farther than it did, whatever the other went.
#[test]
fn a_member_goes_as_far_as_its_leader_went_when_the_leader_is_locked() {
    for lead_on_top in [false, true] {
        for swapped in [false, true] {
            let mut h = held(Pair::Overlapping, lead_on_top);
            run(&mut h.s, "sheet.set_cell", json!({"id": h.lead, "page": 1, "cell": "LockMoveX", "formula": "1"}));
            let what = format!("leader on top {lead_on_top}, ids swapped {swapped}");
            let ids = if swapped { [h.other, h.lead] } else { [h.lead, h.other] };
            let went = ways(&mut h.s, &[h.lead, h.other, h.m], |s| run(s, "shape.move", json!({"ids": ids, "dx": 1.0, "dy": 0.5, "page": 1})));
            near(&what, went[0], (0.0, 0.5));
            near(&what, went[1], (1.0, 0.5));
            near(&what, went[2], (0.0, 0.5));
        }
    }
}

/// The member's own lock holds its axis: it goes as far as the leader went on the free one.
#[test]
fn a_locked_member_of_two_containers_goes_as_far_as_its_leader_on_the_free_axis() {
    for lead_on_top in [false, true] {
        for swapped in [false, true] {
            let mut h = held(Pair::Overlapping, lead_on_top);
            run(&mut h.s, "sheet.set_cell", json!({"id": h.m, "page": 1, "cell": "LockMoveX", "formula": "1"}));
            run(&mut h.s, "sheet.set_cell", json!({"id": h.other, "page": 1, "cell": "LockMoveY", "formula": "1"}));
            let what = format!("leader on top {lead_on_top}, ids swapped {swapped}");
            let ids = if swapped { [h.other, h.lead] } else { [h.lead, h.other] };
            let went = ways(&mut h.s, &[h.lead, h.other, h.m], |s| run(s, "shape.move", json!({"ids": ids, "dx": 1.0, "dy": 0.5, "page": 1})));
            near(&what, went[0], (1.0, 0.5));
            near(&what, went[1], (1.0, 0.0));
            near(&what, went[2], (0.0, 0.5));
        }
    }
}
