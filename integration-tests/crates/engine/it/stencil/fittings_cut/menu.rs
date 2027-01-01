//! The menu of a part: what it shows, joining without a pointer, Join by Next End, Let Go and the refusals.

use diacraft_engine::Session;
use serde_json::{Value, json};

use super::super::fittings_join::{
    NEAR, angle, assert_free, assert_held, assert_sound, choose, data, drop, drop_on, end, id, meet, move_by, near, pin, put, steps, tee, us,
};
use super::{glued, pipe};
use crate::run;
use crate::stencil::store::stencil_open::refusal;

/// The items of the menu of a shape.
fn items(s: &mut Session, id: u32) -> Vec<Value> {
    let answer = run(s, "shape.actions", json!({"id": id, "page": 1}));
    answer["items"].as_array().unwrap().clone()
}

/// What the menu of a shape shows.
fn labels(s: &mut Session, id: u32) -> Vec<String> {
    items(s, id).iter().map(|item| item["label"].as_str().unwrap().to_owned()).collect()
}

fn act(s: &mut Session, id: u32, row: &str) -> Value {
    run(s, "shape.run_action", json!({"id": id, "page": 1, "row": row}))
}

fn refused(s: &mut Session, id: u32, row: &str) -> String {
    refusal(s, "shape.run_action", json!({"id": id, "page": 1, "row": row}))
}

/// A dropped tee's items, Turn 45° three times, and the items of a joined tee.
#[test]
fn the_menu_of_a_tee_changes_as_it_is_joined() {
    let mut s = us();
    let first = tee(&mut s);
    let free = ["Size", "Branch Size", "Swap Sides", "View", "Turn 45°", "Join to Nearest End", "Show Size Label", "Properties"];
    assert_eq!(labels(&mut s, first), free);
    for _ in 0..3 {
        assert_eq!(act(&mut s, first, "Turn")["changed"], json!(true));
    }
    assert!((angle(&s, first) - 135.0).abs() < NEAR, "{}", angle(&s, first));
    let mut t = us();
    let held = tee(&mut t);
    let joined = id(&drop_on(&mut t, "sanitary-tee", held, 1));
    let shown = items(&mut t, joined);
    let names: Vec<&str> = shown.iter().map(|item| item["label"].as_str().unwrap()).collect();
    assert_eq!(names, ["Size", "Branch Size", "Swap Sides", "View", "Turn 45°", "Join by Next End", "Let Go", "Show Size Label", "Properties"]);
    assert_eq!(shown[4]["enabled"], json!(false), "Turn 45° is greyed: {}", shown[4]);
    assert!(refused(&mut t, joined, "Turn").contains("cannot be chosen"));
}

/// Which of the three items each master has, joined and free.
#[test]
fn every_part_has_the_items_of_its_ends() {
    let all = [
        "pipe",
        "quarter-bend",
        "long-sweep-quarter-bend",
        "vent-quarter-bend",
        "sixth-bend",
        "eighth-bend",
        "sixteenth-bend",
        "sanitary-tee",
        "double-sanitary-tee",
        "vent-tee",
        "test-tee",
        "wye",
        "double-wye",
        "combination-wye-eighth-bend",
        "coupling",
        "reducer",
        "cleanout",
        "cap",
        "p-trap",
        "closet-flange",
    ];
    for kind in all {
        let mut s = us();
        let part = put(&mut s, kind, 40.0, 40.0);
        let free = labels(&mut s, part);
        assert!(free.iter().any(|label| label == "Join to Nearest End"), "{kind}: {free:?}");
        assert!(!free.iter().any(|label| label == "Let Go" || label == "Join by Next End"), "{kind}: {free:?}");
        if kind == "pipe" {
            continue;
        }
        let mut t = us();
        let holder = tee(&mut t);
        let joined = id(&drop_on(&mut t, kind, holder, 1));
        let shown = labels(&mut t, joined);
        assert!(shown.iter().any(|label| label == "Let Go"), "{kind}: {shown:?}");
        assert!(!shown.iter().any(|label| label == "Join to Nearest End"), "{kind}: {shown:?}");
        let has_next = !["cleanout", "cap", "closet-flange"].contains(&kind);
        assert_eq!(shown.iter().any(|label| label == "Join by Next End"), has_next, "{kind}: {shown:?}");
    }
}

/// As a drop on the nearest free end within 2 in on paper, one undo step.
#[test]
fn a_part_near_a_free_end_is_joined_to_it_from_the_menu() {
    let mut s = us();
    let tee = tee(&mut s);
    let bend = put(&mut s, "quarter-bend", 120.0, 60.0);
    assert_free(&s, bend);
    let before = steps(&s);
    let answer = act(&mut s, bend, "JoinNearest");
    assert_eq!((answer["effect"].as_str(), answer["changed"].as_bool()), (Some("join_nearest"), Some(true)), "{answer}");
    assert!(answer["notes"].as_array().is_none_or(Vec::is_empty), "{answer}");
    assert_eq!(steps(&s), before + 1);
    // As a drop on the branch: the outlet joins, the inlet looks up.
    near(pin(&s, bend), (102.5285, 61.9233), "the pin");
    assert!(meet(&s, (bend, 0), (tee, 2)));
    assert_held(&s, bend, 0, tee);
    run(&mut s, "edit.undo", json!({}));
    assert_free(&s, bend);
}

/// By the menu: the size the part lacks is said in the answer.
#[test]
fn a_join_by_the_menu_says_which_size_it_lacks() {
    let mut s = us();
    let tee = tee(&mut s);
    choose(&mut s, tee, "Size", "6 in");
    // Over the inlet, as: the branch keeps its 3 in, a size that a Vent Tee has.
    let inlet = end(&s, tee, 1).0;
    let vent = put(&mut s, "vent-tee", inlet.0, inlet.1 + 10.0);
    let answer = act(&mut s, vent, "JoinNearest");
    assert_eq!(answer["notes"], json!(["Vent Tee has no 6 in size. It joined at 2 in: put a Reducer between the two."]), "{answer}");
}

/// The refusals: nothing near, and a ring.
#[test]
fn a_join_with_nothing_near_or_round_a_ring_is_refused() {
    let mut s = us();
    let lone = tee(&mut s);
    put(&mut s, "quarter-bend", 160.0, 60.0);
    let words = refused(&mut s, lone, "JoinNearest");
    assert!(words.contains("No free end is near this part."), "{words}");
    let mut t = us();
    let mut ring = vec![put(&mut t, "quarter-bend", 60.0, 60.0)];
    for at in [20.0, 40.0, 60.0] {
        let bend = put(&mut t, "quarter-bend", at, 110.0);
        let last = *ring.last().unwrap();
        let (inlet, outlet) = (end(&t, bend, 1).0, end(&t, last, 0).0);
        move_by(&mut t, &[bend], outlet.0 - inlet.0, outlet.1 - inlet.1);
        ring.push(bend);
    }
    move_by(&mut t, &[ring[0]], 6.0, 0.0);
    let words = refused(&mut t, ring[0], "JoinNearest");
    assert!(words.contains("This part already holds the other one."), "{words}");
    assert_sound(&mut t, &ring);
}

/// A pipe glues the nearest of its free ends and takes the size, material and service of the end.
#[test]
fn a_pipe_is_glued_from_the_menu() {
    let mut s = us();
    let tee = tee(&mut s);
    choose(&mut s, tee, "Material", "ABS");
    let line = pipe(&mut s, (112.0, 60.625), (136.0, 60.625));
    let answer = act(&mut s, line, "JoinNearest");
    assert_eq!(answer["changed"], json!(true), "{answer}");
    assert_eq!(glued(&s, line), (Some((tee, 2)), None));
    near(end(&s, line, 0).0, (136.0, 60.625), "the other end stays");
    assert_eq!(data(&s, line, "Material"), "ABS");
    let lone = put(&mut s, "pipe", 40.0, 20.0);
    assert!(refused(&mut s, lone, "JoinNearest").contains("No free end is near this part."));
}

/// The same place, held by the next own end that is free, and round again.
#[test]
fn join_by_next_end_goes_through_the_free_ends() {
    let mut s = us();
    let holder = tee(&mut s);
    let part = id(&drop_on(&mut s, "sanitary-tee", holder, 1));
    assert_held(&s, part, 0, holder);
    for own in [1, 2, 0] {
        assert_eq!(act(&mut s, part, "NextEnd")["changed"], json!(true));
        assert_held(&s, part, own, holder);
        assert!(meet(&s, (part, own), (holder, 1)), "by end {own}");
    }
    assert_sound(&mut s, &[holder, part]);
}

/// An end that something holds is passed over, and with none free the item says so.
#[test]
fn join_by_next_end_passes_over_a_taken_end() {
    let mut s = us();
    let holder = tee(&mut s);
    let part = id(&drop_on(&mut s, "coupling", holder, 1));
    let other = id(&drop_on(&mut s, "coupling", part, 1));
    assert_held(&s, other, 0, part);
    assert!(refused(&mut s, part, "NextEnd").contains("No other end of this part is free."));
    assert_held(&s, part, 0, holder);
}

/// The cells become numbers where the part stands, and the other part leaves it there.
#[test]
fn let_go_frees_a_joined_part_where_it_stands() {
    let mut s = us();
    let holder = tee(&mut s);
    let bend = id(&drop(&mut s, "quarter-bend", 99.6, 60.6));
    let at = pin(&s, bend);
    let before = steps(&s);
    assert_eq!(act(&mut s, bend, "LetGo")["changed"], json!(true));
    assert_eq!(steps(&s), before + 1);
    assert_free(&s, bend);
    near(pin(&s, bend), at, "it stays");
    move_by(&mut s, &[holder], 12.0, 0.0);
    near(pin(&s, bend), at, "and stays when the tee goes");
}
