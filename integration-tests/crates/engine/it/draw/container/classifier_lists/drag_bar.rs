//! For the shapes being moved: the insertion bar of a drag agrees with what the drop does.

use super::*;

// ---- for the shapes being moved: the bar agrees with what the drop does --------------------------------------------------------------------------

/// Where the insertion bar of the drag of `ids` by (`dx`, `dy`) inches would stand for the shape `id`, as the window asks it: read the drag once, hold the distance by the
/// shape's move locks, and ask where its middle would join. `copy` is a Ctrl-drag, whose originals stay.
fn bar_for(s: &Session, id: u32, ids: &[u32], (dx, dy): (f64, f64), copy: bool) -> bool {
    let drag = list_drag(doc(s), 1, ids, copy).unwrap();
    if drag.refused_at((dx, dy), AT_100) {
        return false;
    }
    let Some(mover) = drag.movers.iter().find(|m| m.id == id) else { return false };
    let Some(middle) = mover.goes((dx, dy)) else { return false };
    let words: Vec<&str> = mover.categories.iter().map(String::as_str).collect();
    let moving: &[u32] = if copy { &[] } else { ids };
    list_place(doc(s), 1, middle, &words, moving, AT_100).unwrap().is_some()
}

/// The distance that takes the middle of `id` to the point `to`.
fn to_point(s: &Session, id: u32, (x, y): (f64, f64)) -> (f64, f64) {
    let b = at(s, id);
    (x - (b.0 + b.2) / 2.0, y - (b.1 + b.3) / 2.0)
}

/// The bar and the move say the same of whether `id` joins the Class 1: `want`. A refused move joins nothing. → whether the move was made.
fn assert_agrees(what: &str, f: &mut Fx, id: u32, ids: &[u32], delta: (f64, f64), want: bool) -> bool {
    assert_eq!(bar_for(&f.s, id, ids, delta, false), want, "{what}: the bar");
    let before = snapshot(&f.s);
    let moved = f.s.execute("shape.move", &json!({ "ids": ids, "dx": delta.0, "dy": delta.1 }));
    if moved.is_err() {
        assert_eq!(snapshot(&f.s), before, "{what}: a refused move changes nothing: {moved:?}");
    }
    let joined = items(&mut f.s, 1).contains(&id);
    assert_eq!(joined, want, "{what}: the move: {moved:?}");
    moved.is_ok()
}

/// A Member free on the page, away from the Class.
fn free_member(f: &mut Fx) -> u32 {
    dropped(&mut f.s, "uml-class.member", 7.0, 2.0)
}

fn inside() -> (f64, f64) {
    (mid_x(), down(13.0))
}

#[test]
fn a_free_member_has_a_bar_and_joins() {
    for form in FORMS {
        let mut f = fx(form);
        let id = free_member(&mut f);
        let delta = to_point(&f.s, id, inside());
        assert_agrees(&format!("{form:?}: a free Member"), &mut f, id, &[id], delta, true);
    }
}

#[test]
fn a_connector_a_callout_and_a_held_pin_that_name_member_have_no_bar_and_join_nothing() {
    let addr = |name: &str| CellAddr::in_row("User", None, RowKey::name(name), "Value");
    let text = |t: &str| Cell::with_formula(&format!("\"{t}\""), Some(Value::from_text(t)));
    for form in FORMS {
        // A connector that names Member.
        let mut f = fx(form);
        let c = u32::try_from(
            run(&mut f.s, "connector.add", json!({ "from": { "x": 6.0, "y": 2.0 }, "to": { "x": 8.0, "y": 2.0 } }))["id"].as_u64().unwrap(),
        )
        .unwrap();
        put_cell(&mut f.s, c, addr("msvShapeCategories"), text("Member"));
        let delta = to_point(&f.s, c, inside());
        assert_agrees(&format!("{form:?}: a connector"), &mut f, c, &[c], delta, false);
        // A callout.
        let mut f = fx(form);
        let id = free_member(&mut f);
        put_cell(&mut f.s, id, addr("msvStructureType"), text("Callout"));
        let delta = to_point(&f.s, id, inside());
        assert_agrees(&format!("{form:?}: a callout"), &mut f, id, &[id], delta, false);
        // A pin a formula holds: SETATREF takes the write and GUARD refuses the whole move.
        for held in ["SETATREF(User.Spare)", "GUARD(7 in)"] {
            let mut f = fx(form);
            let id = free_member(&mut f);
            run(&mut f.s, "sheet.set_cell", json!({ "id": id, "page": 1, "cell": "PinX", "formula": held }));
            let delta = to_point(&f.s, id, inside());
            assert_agrees(&format!("{form:?}: PinX {held}"), &mut f, id, &[id], delta, false);
        }
    }
}

/// A shape whose own pin a GUARD holds stays on that axis and joins nothing: a free Member moved with it has its bar and joins.
#[test]
fn a_guarded_pin_holds_its_own_shape_and_the_others_keep_their_bar() {
    for form in FORMS {
        let mut f = fx(form);
        let (id, guarded) = (free_member(&mut f), dropped(&mut f.s, "uml-class.member", 7.0, 1.0));
        run(&mut f.s, "sheet.set_cell", json!({ "id": guarded, "page": 1, "cell": "PinY", "formula": "GUARD(1 in)" }));
        let delta = to_point(&f.s, id, inside());
        assert_agrees(&format!("{form:?}: moved with a guarded pin"), &mut f, id, &[id, guarded], delta, true);
        assert!(!items(&mut f.s, 1).contains(&guarded), "{form:?}: a pin a formula holds joins nothing");
    }
}

#[test]
fn a_move_lock_holds_the_bar_where_the_shape_goes() {
    for form in FORMS {
        // Held left and right: the shape cannot reach the Class from the side.
        let mut f = fx(form);
        let id = free_member(&mut f);
        run(&mut f.s, "shape.protect", json!({ "ids": [id], "locks": { "move_x": true } }));
        let delta = to_point(&f.s, id, inside());
        assert_agrees(&format!("{form:?}: LockMoveX from the side"), &mut f, id, &[id], delta, false);
        // Held left and right, and above the Class already: the move down is free, and it joins.
        let mut f = fx(form);
        let id = dropped(&mut f.s, "uml-class.member", mid_x(), 9.0);
        run(&mut f.s, "shape.protect", json!({ "ids": [id], "locks": { "move_x": true } }));
        let delta = (3.0, down(13.0) - 9.0);
        assert_agrees(&format!("{form:?}: LockMoveX from above"), &mut f, id, &[id], delta, true);
        // Held both ways: nowhere to go.
        let mut f = fx(form);
        let id = free_member(&mut f);
        run(&mut f.s, "shape.protect", json!({ "ids": [id], "locks": { "move_x": true, "move_y": true } }));
        let delta = to_point(&f.s, id, inside());
        assert_agrees(&format!("{form:?}: both move locks"), &mut f, id, &[id], delta, false);
    }
}

/// A Member written into the box of the Class 1 (a ShapeSheet write is no move: it joins nothing), then given the Protection `locks`. → its id.
fn written_inside(f: &mut Fx, locks: &Json) -> u32 {
    let id = free_member(f);
    let (x, y) = inside();
    run(&mut f.s, "sheet.set_cell", json!({ "id": id, "page": 1, "cell": "PinX", "formula": format!("{x} in") }));
    run(&mut f.s, "sheet.set_cell", json!({ "id": id, "page": 1, "cell": "PinY", "formula": format!("{y} in") }));
    if locks.as_object().is_some_and(|l| !l.is_empty()) {
        run(&mut f.s, "shape.protect", json!({ "ids": [id], "locks": locks }));
    }
    assert!(!items(&mut f.s, 1).contains(&id), "a write in the ShapeSheet joins nothing");
    id
}

/// A shape that the move locks leave where it is, standing in a Class without being its item, does not join it in a move of several shapes, as
/// a move of it alone changes nothing; the bar shows none for it. With no lock it joins (so the shape does stand where one would).
#[test]
fn a_shape_the_locks_leave_where_it_is_joins_no_list_in_a_move_of_several() {
    for form in FORMS {
        let cases = [
            (json!({}), (0.1, 0.0), true),
            (json!({ "move_x": true, "move_y": true }), (0.1, 0.05), false),
            (json!({ "move_x": true }), (0.1, 0.0), false),
            (json!({ "move_y": true }), (0.0, 0.05), false),
        ];
        for (locks, delta, joins) in cases {
            let what = format!("{form:?}: {locks} moved by {delta:?}");
            let mut f = fx(form);
            let held = written_inside(&mut f, &locks);
            let free = dropped(&mut f.s, "uml-class.member", 9.0, 2.0);
            let (was, was_free) = (at(&f.s, held), at(&f.s, free));
            let steps = undo_steps(&f.s);
            assert_eq!(bar_for(&f.s, held, &[held, free], delta, false), joins, "{what}: the bar");
            run(&mut f.s, "shape.move", json!({ "ids": [held, free], "dx": delta.0, "dy": delta.1 }));
            assert_ne!(at(&f.s, free), was_free, "{what}: the free shape moved");
            assert_eq!(items(&mut f.s, 1).contains(&held), joins, "{what}: membership");
            if !joins {
                assert_eq!(at(&f.s, held), was, "{what}: it stays where it was");
            }
            assert_eq!(undo_steps(&f.s), steps + 1, "{what}: one step");
        }
    }
}

/// A held shape only does not arrive. It is still one of the shapes the move names, so a Class both move locks hold that is dragged with a Member takes it no more
/// than before, and the bar, which leaves the named shapes out, says the same.
#[test]
fn a_held_class_named_in_a_move_takes_no_new_item_and_the_bar_says_the_same() {
    for form in FORMS {
        let mut f = fx(form);
        run(&mut f.s, "shape.protect", json!({ "ids": [1], "locks": { "move_x": true, "move_y": true } }));
        let free = free_member(&mut f);
        let delta = to_point(&f.s, free, inside());
        let moved = assert_agrees(&format!("{form:?}: a held Class dragged with a Member"), &mut f, free, &[free, 1], delta, false);
        assert!(moved, "{form:?}: the move was made, only the held Class stayed");
    }
}

/// A second Class on the page, for the items of the first to be moved into. → its id.
fn second_class(f: &mut Fx) -> u32 {
    dropped(&mut f.s, "uml-class.class", 7.0, 5.0)
}

#[test]
fn an_item_of_a_locked_list_has_no_bar_and_the_move_that_takes_it_out_gives_none() {
    for form in FORMS {
        let mut f = fx(form);
        let other = second_class(&mut f);
        let free = free_member(&mut f);
        run(&mut f.s, "container.lock", json!({ "ids": [1], "locked": true }));
        let delta = to_point(&f.s, 6, (7.0, 4.8));
        assert!(!bar_for(&f.s, 6, &[6], delta, false), "{form:?}: an item of a locked list goes nowhere");
        let moved = f.s.execute("shape.move", &json!({ "ids": [6], "dx": delta.0, "dy": delta.1 }));
        assert!(moved.unwrap_err().to_string().contains("moved out of it"), "{form:?}");
        // Moved with it, the free Member that would have joined joins nothing: the move is refused.
        let delta = to_point(&f.s, free, (7.0, 4.8));
        assert!(bar_for(&f.s, free, &[free], delta, false), "{form:?}: alone it has a bar over Class {other}");
        assert!(!bar_for(&f.s, free, &[free, 6], delta, false), "{form:?}: with the locked item it has none");
        // A move that keeps the item inside its list is not refused.
        let drag = list_drag(doc(&f.s), 1, &[6], false).unwrap();
        assert!(!drag.refused_at((0.0, 0.01), AT_100) && drag.refused_at(delta, AT_100), "{form:?}");
        // A copy of the item is no item of a list: it joins the other Class.
        let delta = to_point(&f.s, 6, (7.0, 4.8));
        assert!(bar_for(&f.s, 6, &[6], delta, true), "{form:?}: a copy-drag");
        run(&mut f.s, "shape.duplicate", json!({ "ids": [6], "dx": delta.0, "dy": delta.1 }));
        assert_eq!(items(&mut f.s, other).len(), 4, "{form:?}: the copy joined");
    }
}

#[test]
fn an_item_on_a_locked_layer_list_and_one_whose_class_moves_have_no_bar() {
    for form in FORMS {
        let mut f = fx(form);
        second_class(&mut f);
        let delta = to_point(&f.s, 6, (7.0, 4.8));
        assert!(!bar_for(&f.s, 6, &[1, 6], delta, false), "{form:?}: moved with its Class it stays an item of it");
        lock_layer_of(&mut f.s, 1);
        assert!(!bar_for(&f.s, 6, &[6], delta, false), "{form:?}: its list is on a locked layer, so it stays");
    }
}

#[test]
fn a_member_of_a_locked_container_moved_onto_a_class_has_a_bar_and_joins_it() {
    for form in FORMS {
        let mut f = fx(form);
        let free = free_member(&mut f);
        let c = u32::try_from(run(&mut f.s, "container.add", json!({ "ids": [free] }))["id"].as_u64().unwrap()).unwrap();
        run(&mut f.s, "container.lock", json!({ "ids": [c], "locked": true }));
        let delta = to_point(&f.s, free, inside());
        assert!(assert_agrees(&format!("{form:?}: moved out of a locked container"), &mut f, free, &[free], delta, true));
        assert_eq!(codes(doc(&f.s), free).get(&4), Some(&vec![c]), "{form:?}: the locked container keeps it");
    }
}
