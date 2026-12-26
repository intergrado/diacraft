use super::super::CLEAR_LOCK;
use super::*;

const BOTH: MoveLock = MoveLock { x: true, y: true };
const X: MoveLock = MoveLock { x: true, y: false };
const Y: MoveLock = MoveLock { x: false, y: true };

/// A lock takes its axis out of the distance, and says it held only an axis the move asked for.
#[test]
fn a_lock_takes_out_its_axis_and_says_so_only_where_the_move_asked_for_it() {
    assert_eq!(MoveLock::NONE.hold((1.0, 2.0)), ((1.0, 2.0), MoveLock::NONE));
    assert_eq!(X.hold((1.0, 2.0)), ((0.0, 2.0), X));
    assert_eq!(Y.hold((1.0, 2.0)), ((1.0, 0.0), Y));
    assert_eq!(BOTH.hold((1.0, 2.0)), ((0.0, 0.0), BOTH));
    assert_eq!(X.hold((0.0, 2.0)), ((0.0, 2.0), MoveLock::NONE), "an arrow up is not held by LockMoveX");
    assert_eq!(BOTH.hold((-3.0, 0.0)), ((0.0, 0.0), X));
}

/// The words name the shape, the axes and what it did; several shapes are named five at most and the rest counted.
#[test]
fn the_words_name_the_shape_its_axes_and_what_it_did() {
    let one = |axes, stayed| held_words(&[Held { id: 4, name: "Sheet.4".to_owned(), axes, stayed, phase: false }]).unwrap();
    assert_eq!(one(X, false), "Sheet.4 is locked against moving left and right, so it moved up or down only");
    assert_eq!(one(Y, false), "Sheet.4 is locked against moving up and down, so it moved left or right only");
    assert_eq!(one(X, true), "Sheet.4 is locked against moving left and right, so it was left where it was");
    assert_eq!(one(BOTH, true), "Sheet.4 is locked against moving in any direction, so it was left where it was");
    assert_eq!(held_words(&[]), None);
    let many: Vec<Held> = (1..=7).map(|id| Held { id, name: format!("Sheet.{id}"), axes: X, stayed: true, phase: false }).collect();
    let words = held_words(&many).unwrap();
    assert!(words.starts_with("7 shapes are locked against moving"), "{words}");
    assert!(words.contains("Sheet.5 (left and right), and 2 more") && !words.contains("Sheet.6"), "{words}");
}

/// Phases that kept their place are told in one sentence, however many, with no word of a lock; beside shapes that a lock holds it stands after theirs.
#[test]
fn a_phase_that_keeps_its_place_has_words_of_its_own_and_no_lock_to_clear() {
    let held = |id: u32, phase| Held { id, name: format!("Sheet.{id}"), axes: BOTH, stayed: true, phase };
    assert_eq!(held_words(&[held(4, true)]).unwrap(), PHASE_STAYS);
    assert_eq!(held_refusal(&[held(4, true), held(5, true)]).unwrap(), PHASE_STAYS);
    let both = [held(4, true), held(7, false)];
    let locked = "Sheet.7 is locked against moving in any direction, so it was left where it was";
    assert_eq!(held_words(&both).unwrap(), format!("{locked}. {PHASE_STAYS}"));
    assert_eq!(held_refusal(&both).unwrap(), format!("{locked}{CLEAR_LOCK}. {PHASE_STAYS}"));
}

/// Several shapes held are counted, the first five by name and the rest as a number.
#[test]
fn the_shapes_held_are_said_for_two_and_a_thousand() {
    let held = |n: u32| (1..=n).map(|id| Held { id, name: format!("Sheet.{id}"), axes: X, stayed: true, phase: false }).collect::<Vec<_>>();
    let start = |n: u32| format!("{n} shapes are locked against moving, so each moved only along an axis it is free on, or was left where it was: ");
    assert_eq!(held_words(&held(2)).unwrap(), format!("{}Sheet.1 (left and right), Sheet.2 (left and right)", start(2)));
    let words = held_words(&held(1_000)).unwrap();
    assert!(words.starts_with(&start(1_000)) && words.ends_with("Sheet.5 (left and right), and 995 more"), "{words}");
}
