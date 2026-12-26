//! What ends a join and what writes it again: moves, turns, flips, sides and views, a delete, copies and groups.

use diacraft_engine::draw::connector_info;
use serde_json::json;

use super::{
    act, angle, assert_free, assert_held, assert_sound, choose, drop_on, end, id, meet, move_by, near, pin, steps, tee, tee_and_bend, us, user, write,
};
use crate::run;

/// The bend goes where the tee goes, turns with it and follows its size.
#[test]
fn a_joined_part_follows_the_one_that_holds_it() {
    let mut s = us();
    let (tee, bend) = tee_and_bend(&mut s);
    move_by(&mut s, &[tee], 12.0, 0.0);
    near(pin(&s, bend), (114.5285, 61.9233), "the bend went along");
    run(&mut s, "shape.rotate", json!({"ids": [tee], "page": 1, "by": 90.0}));
    assert!(meet(&s, (bend, 0), (tee, 2)) && (angle(&s, bend) - 90.0).abs() < 0.0005, "{}", angle(&s, bend));
    choose(&mut s, tee, "Size", "6 in");
    assert!(meet(&s, (bend, 0), (tee, 2)), "the branch stands farther from the middle of a larger run");
    assert_held(&s, bend, 0, tee);
    assert_sound(&mut s, &[tee, bend]);
}

/// A part moved by itself lets go, in the one step of the move, and stays where it is when the other moves.
#[test]
fn a_part_moved_by_itself_lets_go() {
    let mut s = us();
    let (tee, bend) = tee_and_bend(&mut s);
    let before = steps(&s);
    let answer = move_by(&mut s, &[bend], 6.0, 6.0);
    assert!(answer["fitted"].is_null(), "{answer}");
    assert_eq!(steps(&s), before + 1);
    assert_free(&s, bend);
    near(pin(&s, bend), (108.5285, 67.9233), "the bend");
    move_by(&mut s, &[tee], 5.0, 0.0);
    near(pin(&s, bend), (108.5285, 67.9233), "the bend stays");
    // Along one axis alone the other becomes a number too.
    let mut s = us();
    let (_, bend) = tee_and_bend(&mut s);
    move_by(&mut s, &[bend], 0.0, 6.0);
    assert_free(&s, bend);
    near(pin(&s, bend), (102.5285, 67.9233), "along one axis");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(user(&s, bend, "JoinEnd"), 1.0, "an undo holds it again");
}

/// A part that lets go and ends beside a free end joins there in the same step; one that is hardly moved joins where it was.
#[test]
fn a_part_that_lets_go_beside_another_end_joins_there() {
    let mut s = us();
    let (tee, bend) = tee_and_bend(&mut s);
    let (outlet, inlet) = (end(&s, bend, 0).0, end(&s, tee, 1).0);
    let answer = move_by(&mut s, &[bend], inlet.0 - outlet.0, inlet.1 - outlet.1);
    assert_eq!((&answer["fitted"][0]["to"], &answer["fitted"][0]["to_end"]), (&json!(tee), &json!(1)), "{answer}");
    assert!(meet(&s, (bend, 0), (tee, 1)));
    let nudged = move_by(&mut s, &[bend], 0.2, 0.0);
    assert_eq!(nudged["fitted"][0]["to_end"], 1, "{nudged}");
    assert!(meet(&s, (bend, 0), (tee, 1)));
    assert_held(&s, bend, 0, tee);
}

/// A turn by itself lets go about the part's own middle, and a turn of both keeps them together.
#[test]
fn a_part_turned_by_itself_lets_go_and_one_turned_with_its_holder_does_not() {
    let mut s = us();
    let (tee, bend) = tee_and_bend(&mut s);
    let was = pin(&s, bend);
    run(&mut s, "shape.rotate", json!({"ids": [bend], "page": 1, "by": 30.0}));
    near(pin(&s, bend), was, "it turned about its middle");
    assert!((angle(&s, bend) - 30.0).abs() < 0.0005, "{}", angle(&s, bend));
    assert_free(&s, bend);
    run(&mut s, "edit.undo", json!({}));
    for (command, params) in [
        ("shape.rotate", json!({"ids": [tee, bend], "page": 1, "by": 30.0})),
        ("shape.move", json!({"ids": [tee, bend], "page": 1, "dx": 1.0, "dy": -0.5})),
        ("shape.flip", json!({"ids": [tee, bend], "page": 1, "axis": "vertical"})),
    ] {
        run(&mut s, command, params);
        assert!(meet(&s, (bend, 0), (tee, 2)), "{command}");
        assert_held(&s, bend, 0, tee);
        let (was, step) = (pin(&s, bend), 4.0);
        move_by(&mut s, &[tee], step, 0.0);
        near(pin(&s, bend), (was.0 + step, was.1), command);
    }
}

/// A flip, Swap Sides and a view turn the ends of a part, and the joins at them, its own and those it holds, are written again in the same step.
#[test]
fn a_flip_and_swap_sides_write_the_joins_again() {
    let mut s = us();
    let (tee, bend) = tee_and_bend(&mut s);
    let trap = id(&drop_on(&mut s, "p-trap", bend, 1));
    assert_held(&s, trap, 0, bend);
    let together = |s: &diacraft_engine::Session| meet(s, (bend, 0), (tee, 2)) && meet(s, (trap, 0), (bend, 1));
    assert!(together(&s));
    let edits = [
        ("shape.run_action", json!({"id": tee, "page": 1, "row": "SwapSides"})),
        ("shape.run_action", json!({"id": bend, "page": 1, "row": "SwapSides"})),
        ("shape.flip", json!({"ids": [bend], "page": 1, "axis": "horizontal"})),
        ("shape.flip", json!({"ids": [bend], "page": 1, "axis": "vertical"})),
        ("shape.flip", json!({"ids": [tee], "page": 1, "axis": "horizontal"})),
        ("sheet.set_cell", json!({"id": tee, "page": 1, "cell": "FlipY", "formula": "1"})),
    ];
    for (command, params) in edits {
        let before = steps(&s);
        run(&mut s, command, params.clone());
        assert_eq!(steps(&s), before + 1, "{command} {params}");
        assert!(together(&s), "{command} {params}");
        assert_held(&s, bend, 0, tee);
        assert_held(&s, trap, 0, bend);
        assert_sound(&mut s, &[tee, bend, trap]);
    }
    // The branch of a tee that was swapped looks the other way: so does what hangs on it.
    assert_eq!((user(&s, tee, "Swap"), user(&s, bend, "Swap")), (1.0, 0.0));
}

/// A view that takes the direction of the end that holds a part, or that a part is held by, lets go and leaves the part where it was; another view keeps the join.
#[test]
fn a_view_that_takes_the_direction_of_a_joined_end_lets_go() {
    let mut s = us();
    let tee = tee(&mut s);
    let bend = id(&drop_on(&mut s, "quarter-bend", tee, 0));
    assert_held(&s, bend, 1, tee);
    let (was, before) = (pin(&s, bend), steps(&s));
    act(&mut s, bend, "View1");
    assert_free(&s, bend);
    assert_eq!(steps(&s), before + 1);
    near(pin(&s, bend), was, "it stays where it was");
    // Held by its outlet, which a plan shows, the same bend keeps its join.
    let mut s = us();
    let (tee, bend) = tee_and_bend(&mut s);
    act(&mut s, bend, "View2");
    assert_held(&s, bend, 0, tee);
    assert!(meet(&s, (bend, 0), (tee, 2)));
    // The tee from above shows its branch and neither of its other ends.
    let wye = id(&drop_on(&mut s, "wye", tee, 1));
    assert_held(&s, wye, 0, tee);
    act(&mut s, tee, "View1");
    assert_held(&s, bend, 0, tee);
    assert!(meet(&s, (bend, 0), (tee, 2)));
    assert_free(&s, wye);
    assert!(drop_on(&mut s, "cap", tee, 0)["fitted"].is_null(), "nothing joins an end that looks at the reader");
}

/// A part whose holder is deleted stays where it is and is free, and so does what hangs on it.
#[test]
fn a_part_whose_holder_is_deleted_stays_and_is_free() {
    let mut s = us();
    let (tee, bend) = tee_and_bend(&mut s);
    let trap = id(&drop_on(&mut s, "p-trap", bend, 1));
    let was = pin(&s, trap);
    let before = steps(&s);
    run(&mut s, "shape.delete", json!({"ids": [tee], "page": 1}));
    assert_eq!(steps(&s), before + 1);
    near(pin(&s, bend), (102.5285, 61.9233), "the bend");
    near(pin(&s, trap), was, "the trap");
    assert_free(&s, bend);
    assert_held(&s, trap, 0, bend);
    assert_sound(&mut s, &[bend, trap]);
}

/// A copy made without the part that holds it is free where it is put, and copies made together are joined to each other.
#[test]
fn copies_made_together_are_joined_and_one_made_alone_is_free() {
    let mut s = us();
    let (tee, bend) = tee_and_bend(&mut s);
    let made = |answer: &serde_json::Value| -> Vec<u32> { answer["ids"].as_array().unwrap().iter().map(|id| id.as_u64().unwrap() as u32).collect() };
    let alone = made(&run(&mut s, "shape.duplicate", json!({"ids": [bend], "page": 1, "dx": 0.0, "dy": -2.0})))[0];
    assert_free(&s, alone);
    near(pin(&s, alone), (102.5285, 37.9233), "the copy");
    move_by(&mut s, &[tee], 1.0, 0.0);
    near(pin(&s, alone), (102.5285, 37.9233), "the copy stays");
    // A copy put just where it was made of is free too.
    run(&mut s, "edit.copy", json!({"ids": [bend], "page": 1}));
    let place = pin(&s, bend);
    let there = made(&run(&mut s, "edit.paste", json!({"page": 1, "x": place.0 / 12.0, "y": place.1 / 12.0})))[0];
    assert_free(&s, there);
    for (dx, dy) in [(-4.0, 0.0), (0.0, 0.0)] {
        let both = made(&run(&mut s, "shape.duplicate", json!({"ids": [tee, bend], "page": 1, "dx": dx, "dy": dy})));
        let (tee, bend) = (both[0], both[1]);
        assert!(meet(&s, (bend, 0), (tee, 2)), "{dx}");
        assert_held(&s, bend, 0, tee);
        let was = pin(&s, bend);
        move_by(&mut s, &[tee], 0.0, 3.0);
        near(pin(&s, bend), (was.0, was.1 + 3.0), "the copy follows the copy");
    }
    // A copy of the page holds the same joins.
    let page = run(&mut s, "page.duplicate", json!({"id": 1}))["id"].as_u64().unwrap();
    let copied = s.document().unwrap().page(page as u32).unwrap();
    let reads_an_end = |cell: &diacraft_doc::Cell| cell.formula.text().is_some_and(|text| text.contains("Connections.X"));
    let held = copied.shapes.iter().filter(|shape| shape.sheet.cell("PinX").is_some_and(reads_an_end)).count();
    assert_eq!(held, 3, "the bend and the bends of the two pairs");
}

/// A part in a group is none, so it lets go where the group puts it, and so does one whose holder went into a group.
#[test]
fn a_part_that_goes_into_a_group_lets_go() {
    for together in [true, false] {
        let mut s = us();
        let (tee, bend) = tee_and_bend(&mut s);
        assert_held(&s, bend, 0, tee);
        let was = pin(&s, bend);
        let ids = if together { vec![tee, bend] } else { vec![tee] };
        run(&mut s, "shape.group", json!({"ids": ids, "page": 1}));
        // A shape in a group reads its place from the group, and none of its cells reads the tee.
        for cell in ["PinX", "PinY", "Angle"] {
            assert!(!super::formula(&s, bend, cell).unwrap_or_default().contains(&format!("Sheet.{tee}!")), "{cell}");
        }
        assert_eq!(user(&s, bend, "JoinEnd"), 0.0);
        if !together {
            near(pin(&s, bend), was, "the bend outside the group");
        }
        assert_sound(&mut s, &[tee, bend]);
    }
}

/// A formula that a person writes over that of a join stays, and the join is let go of.
#[test]
fn what_a_person_writes_into_a_joined_part_stays() {
    let mut s = us();
    let (_, bend) = tee_and_bend(&mut s);
    write(&mut s, bend, "PinX", "ThePage!PageWidth/2");
    assert_eq!(super::formula(&s, bend, "PinX").as_deref(), Some("ThePage!PageWidth/2"));
    assert_eq!(user(&s, bend, "JoinEnd"), 0.0);
    for cell in ["PinY", "Angle"] {
        assert!(super::formula(&s, bend, cell).is_none_or(|text| !text.contains("Sheet.")), "{cell}");
    }
    near((pin(&s, bend).1, 0.0), (61.9233, 0.0), "the other axis keeps its place");
}

/// A pipe between two fittings stretches and turns neither, and the end of a pipe goes with the fitting it is glued to when that lets go.
#[test]
fn a_pipe_between_two_fittings_stretches() {
    let mut s = us();
    let (tee, bend) = tee_and_bend(&mut s);
    let pipe = id(&drop_on(&mut s, "pipe", bend, 1));
    let top = end(&s, pipe, 1).0;
    let cap = id(&drop_on(&mut s, "cap", pipe, 1));
    assert!(meet(&s, (cap, 0), (pipe, 1)));
    move_by(&mut s, &[bend], 3.0, 2.0);
    assert_free(&s, bend);
    near(end(&s, pipe, 1).0, end(&s, cap, 0).0, "the pipe ends at the cap, which stays as it was");
    near(end(&s, cap, 0).0, top, "the cap");
    near(end(&s, pipe, 0).0, end(&s, bend, 1).0, "and begins at the bend");
    let glue = connector_info(s.document().unwrap(), 1, pipe);
    assert!(glue.begin.is_some() && glue.end.is_some(), "{glue:?}");
    assert_sound(&mut s, &[tee, bend, pipe, cap]);
}
