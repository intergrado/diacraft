//! What one Undo and one Redo select again (the Undo).
//!
//! `edit.undo` answers `selected`, the `ID`s selected before the step that a shape of the page has now, in that order, and `page`; `edit.redo` those selected just after it. The engine has no
//! selection: a Delete and a Cut keep the `ID`s they were given, a drop that nothing is selected, and for every other step a frontend says it (`Session::note_selection`), without which the
//! answer is the name alone.

use diacraft_engine::history::Selected;
use diacraft_engine::test_support::{add_side_master, side_undo_steps};
use diacraft_engine::{History, Session};
use serde_json::{Value, json};

use crate::draw::container::container::members;
use crate::draw::protect::protect::{BOTH, a_class_in_a_container, box_at, contain, lock_delete, on_page};
use crate::draw::shapes::edit::{drop_shape, id_of};
use crate::{blank_document, blank_session, run, snapshot};

/// The name of the step a command makes.
fn label(cmd: &str) -> &'static str {
    if cmd == "shape.delete" { "Delete" } else { "Cut" }
}

/// What `edit.undo` answers for a step of a Delete or a Cut.
fn restores(cmd: &str, ids: &[u32], page: u32) -> Value {
    json!({"label": label(cmd), "selected": ids, "page": page})
}

fn undo(s: &mut Session) -> Value {
    run(s, "edit.undo", json!({}))
}

fn redo(s: &mut Session) -> Value {
    run(s, "edit.redo", json!({}))
}

/// Runs `cmd` on `ids` of page 1 and takes it back. → what `edit.undo` answers.
fn undone(s: &mut Session, cmd: &str, ids: &[u32]) -> Value {
    let was = snapshot(s);
    run(s, cmd, json!({"ids": ids, "page": 1}));
    assert_eq!(snapshot(s).undo_steps, was.undo_steps + 1, "{cmd}: one undo step");
    let answer = undo(s);
    assert_eq!(snapshot(s).document, was.document, "{cmd}: one Undo gives back exactly the drawing before");
    answer
}

/// First case (F751, F1008): a Classic container round a free rectangle and a locked one, deleted or cut with the container selected alone: one Undo answers the container.
#[test]
fn an_undo_of_a_delete_of_a_container_with_a_locked_member_answers_the_container() {
    for cmd in BOTH {
        let mut s = blank_session();
        let (free, kept) = (box_at(&mut s, 3.0, 4.0), box_at(&mut s, 6.0, 4.0));
        let c = contain(&mut s, &[free, kept]);
        lock_delete(&mut s, &[kept]);
        assert_eq!(undone(&mut s, cmd, &[c]), restores(cmd, &[c], 1), "{cmd}");
        assert!([free, kept, c].iter().all(|id| on_page(&s, *id)), "{cmd}");
        assert_eq!(members(&mut s, c), [free, kept], "{cmd}");
    }
}

/// Second case (F1207): a cross-functional flowchart with one locked lane and a drawn rectangle, seven shapes selected: one Undo answers the same seven,
/// in the order they were given.
#[test]
fn an_undo_of_a_cut_of_seven_shapes_of_a_flowchart_answers_the_same_seven_in_order() {
    let mut s = blank_session();
    let made = run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.5, "lanes": 2, "phases": 1}));
    let one = |name: &str| u32::try_from(made[name].as_u64().unwrap()).unwrap();
    let (frame, lane_list, phase_list) = (one("frame"), one("lane_list"), one("phase_list"));
    let lanes = crate::draw::container::lanes::swimlane::ids(&made["lanes"]);
    let phases = crate::draw::container::lanes::swimlane::ids(&made["phases"]);
    let drawn = box_at(&mut s, 9.0, 2.0);
    let seven = [drawn, frame, lane_list, lanes[0], lanes[1], phase_list, phases[0]];
    lock_delete(&mut s, &[lanes[1]]);
    for cmd in BOTH {
        assert_eq!(undone(&mut s, cmd, &seven), restores(cmd, &seven, 1), "{cmd}");
        assert!(seven.iter().all(|id| on_page(&s, *id)), "{cmd}");
    }
}

/// Third case (F1212): one shape of a flowchart selected alone: one Undo answers that shape alone, not the connectors that went with it and came back.
#[test]
fn an_undo_of_a_delete_of_one_shape_of_a_flowchart_answers_that_shape_alone() {
    let mut s = blank_session();
    let first = drop_shape(&mut s, "process", 2.0, 6.0);
    let middle = drop_shape(&mut s, "process", 5.0, 6.0);
    let last = drop_shape(&mut s, "process", 8.0, 6.0);
    let joins: Vec<u32> = [(first, middle), (middle, last)]
        .iter()
        .map(|(from, to)| id_of(&run(&mut s, "connector.add", json!({"from": {"id": from}, "to": {"id": to}}))))
        .collect();
    for cmd in BOTH {
        assert_eq!(undone(&mut s, cmd, &[middle]), restores(cmd, &[middle], 1), "{cmd}");
        assert!(joins.iter().chain(&[first, middle, last]).all(|id| on_page(&s, *id)), "{cmd}");
    }
}

/// The Undo (F1007): a container round a classifier list with one locked item. The step selects the locked item after it, and one Undo gives back every shape
/// with the container alone selected, for a Class that DiaCraft made and for one of a file with the ties the reference writes.
#[test]
fn an_undo_after_the_one_locked_item_of_a_class_in_a_container_stayed_answers_the_container() {
    let (s, c, class, items) = a_class_in_a_container();
    let ours = (s, None, c, class, items);
    let file = crate::draw::container::classifier_lists::a_class_of_a_file_in_a_container();
    for (mut s, _dir, c, class, items) in [ours, file] {
        let member = items[0];
        lock_delete(&mut s, &[member]);
        for cmd in BOTH {
            let was = snapshot(&s);
            let answer = run(&mut s, cmd, json!({"ids": [c], "page": 1}));
            assert_eq!(answer["selected"], json!([member]), "{cmd}: the answer of the step stays as built: {answer}");
            assert_eq!(undo(&mut s), restores(cmd, &[c], 1), "{cmd}");
            assert_eq!(snapshot(&s).document, was.document, "{cmd}");
            assert!([c, class, member, items[1], items[2]].iter().all(|id| on_page(&s, *id)), "{cmd}");
        }
    }
}

/// The `ID`s given are answered in the order given, each once; the shapes a step did not name are not.
#[test]
fn the_ids_are_answered_in_the_order_the_step_was_given_each_once() {
    let mut s = blank_session();
    let (a, b, other) = (box_at(&mut s, 3.0, 4.0), box_at(&mut s, 6.0, 4.0), box_at(&mut s, 9.0, 4.0));
    for cmd in BOTH {
        assert_eq!(undone(&mut s, cmd, &[b, a, b]), restores(cmd, &[b, a], 1), "{cmd}");
        assert!(on_page(&s, other), "{cmd}");
    }
}

/// A member of a group is a shape the step was given as any other, and it is answered when it exists again.
#[test]
fn a_member_of_a_group_deleted_is_answered_after_the_undo() {
    let mut s = blank_session();
    let (a, b, c) = (box_at(&mut s, 3.0, 4.0), box_at(&mut s, 6.0, 4.0), box_at(&mut s, 3.0, 7.0));
    let group = id_of(&run(&mut s, "shape.group", json!({"ids": [a, b, c], "page": 1})));
    for cmd in BOTH {
        assert_eq!(undone(&mut s, cmd, &[a]), restores(cmd, &[a], 1), "{cmd}");
        assert!(s.document().unwrap().find_shape(diacraft_doc::Owner::Page(1), a).is_some(), "{cmd}");
        assert!(on_page(&s, group), "{cmd}");
    }
}

/// The page answered is the one the step was made on.
#[test]
fn the_page_answered_is_the_one_the_step_was_made_on() {
    let mut s = blank_session();
    let page = id_of(&run(&mut s, "page.add", json!({"name": "Second"})));
    let made = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": page, "x": 3.0, "y": 4.0}));
    let id = id_of(&made);
    for cmd in BOTH {
        run(&mut s, cmd, json!({"ids": [id], "page": page}));
        assert_eq!(undo(&mut s), restores(cmd, &[id], page), "{cmd}");
    }
    // And a step that names no page finds the one that holds the shapes.
    run(&mut s, "shape.delete", json!({"ids": [id]}));
    assert_eq!(undo(&mut s), restores("shape.delete", &[id], page));
}

/// Two steps, two Undos: each answers what its own step was given.
#[test]
fn each_step_keeps_its_own_ids() {
    let mut s = blank_session();
    let (a, b) = (box_at(&mut s, 3.0, 4.0), box_at(&mut s, 6.0, 4.0));
    run(&mut s, "shape.delete", json!({"ids": [a], "page": 1}));
    run(&mut s, "edit.cut", json!({"ids": [b], "page": 1}));
    assert_eq!(undo(&mut s), restores("edit.cut", &[b], 1));
    assert_eq!(undo(&mut s), restores("shape.delete", &[a], 1));
}

/// With no frontend to say what was selected after the step, Redo answers its label alone, and an Undo after it answers the selection again.
#[test]
fn a_redo_answers_no_selection_and_the_undo_after_it_answers_it_again() {
    for cmd in BOTH {
        let mut s = blank_session();
        let a = box_at(&mut s, 3.0, 4.0);
        assert_eq!(undone(&mut s, cmd, &[a]), restores(cmd, &[a], 1), "{cmd}");
        assert_eq!(redo(&mut s), json!({"label": label(cmd)}), "{cmd}");
        assert_eq!(undo(&mut s), restores(cmd, &[a], 1), "{cmd}");
        assert_eq!(redo(&mut s), json!({"label": label(cmd)}), "{cmd}");
    }
}

/// Every step but a Delete, a Cut and a drop answers its label alone when no frontend says what was selected.
#[test]
fn a_step_that_is_no_delete_or_cut_answers_its_label_alone() {
    let mut s = blank_session();
    let a = box_at(&mut s, 3.0, 4.0);
    run(&mut s, "shape.move", json!({"ids": [a], "dx": 1.0, "dy": 0.0}));
    assert_eq!(undo(&mut s), json!({"label": "Move Object"}));
    assert_eq!(redo(&mut s), json!({"label": "Move Object"}));
    // A delete and a drop inside a batch are of the step of the batch, which has its own name.
    let steps = json!([
        {"command": "shape.delete", "params": {"ids": [a], "page": 1}},
        {"command": "shape.drop", "params": {"master": "rectangle", "page": 1, "x": 6.0, "y": 4.0}},
    ]);
    run(&mut s, "command.batch", json!({"label": "Tidy", "commands": steps}));
    assert_eq!(undo(&mut s), json!({"label": "Tidy"}));
}

/// The Undo of a drop leaves nothing selected: the step says so itself, for a master that is a shape, for one whose drop builds a structure by a rule of its own, and for one of the
/// drawing's own masters.
#[test]
fn an_undo_of_a_drop_answers_that_nothing_is_selected_whatever_the_master_makes() {
    let mut s = blank_session();
    box_at(&mut s, 3.0, 4.0);
    let own = s.document().unwrap().masters.iter().next().unwrap().id.to_string();
    let drops = [
        json!({"master": "rectangle", "page": 1, "x": 6.0, "y": 4.0}),
        json!({"master": "bpmn.pool", "page": 1, "x": 5.0, "y": 4.0}),
        json!({"master": own, "stencil": "document", "page": 1, "x": 6.0, "y": 4.0}),
    ];
    for params in drops {
        let steps = snapshot(&s).undo_steps;
        run(&mut s, "shape.drop", params.clone());
        let made = snapshot(&s).undo_steps - steps;
        assert!(made > 0, "{params}: the drop is a step");
        for _ in 0..made {
            let answer = undo(&mut s);
            assert_eq!((&answer["selected"], &answer["page"]), (&json!([]), &json!(1)), "{params}: {answer}");
        }
    }
}

/// Two rectangles on page 1, and the number of the step of a move of the first.
fn a_move() -> (Session, u32, u32, u64) {
    let mut s = blank_session();
    let (a, b) = (box_at(&mut s, 3.0, 4.0), box_at(&mut s, 6.0, 4.0));
    let step = moved(&mut s, a);
    (s, a, b, step)
}

/// Moves `id`. → the number of the step.
fn moved(s: &mut Session, id: u32) -> u64 {
    run(s, "shape.move", json!({"ids": [id], "dx": 0.25, "dy": 0.0}));
    s.history().unwrap().newest().unwrap()
}

/// What a frontend says was selected before a step and after it is what the Undo and the Redo of the step answer, again and again, and each step has its own.
#[test]
fn an_undo_and_a_redo_answer_what_the_frontend_said_was_selected() {
    let (mut s, a, b, first) = a_move();
    s.note_selection(first, Some(Selected::of(1, &[b, a, b])), None);
    s.note_selection(first, None, Some(Selected::of(1, &[a])));
    let second = moved(&mut s, b);
    s.note_selection(second, Some(Selected::of(1, &[])), Some(Selected::of(1, &[b])));
    let answer = |selected: &[u32]| json!({"label": "Move Object", "selected": selected, "page": 1});
    for _ in 0..2 {
        assert_eq!(undo(&mut s), answer(&[]));
        assert_eq!(undo(&mut s), answer(&[b, a]));
        assert_eq!(redo(&mut s), answer(&[a]));
        assert_eq!(redo(&mut s), answer(&[b]));
    }
}

/// A Delete, a Cut and a drop say themselves what an Undo selects, and a frontend does not say it over: what it says of the selection after them is kept.
#[test]
fn what_the_frontend_says_was_selected_before_a_delete_a_cut_or_a_drop_does_not_count() {
    for cmd in BOTH {
        let (mut s, a, b, _) = a_move();
        run(&mut s, cmd, json!({"ids": [a], "page": 1}));
        let step = s.history().unwrap().newest().unwrap();
        s.note_selection(step, Some(Selected::of(1, &[b])), Some(Selected::of(1, &[b])));
        assert_eq!(undo(&mut s), restores(cmd, &[a], 1), "{cmd}");
        assert_eq!(redo(&mut s), restores(cmd, &[b], 1), "{cmd}");
    }
    let (mut s, _, b, _) = a_move();
    let made = drop_shape(&mut s, "rectangle", 9.0, 4.0);
    let step = s.history().unwrap().newest().unwrap();
    s.note_selection(step, Some(Selected::of(1, &[b])), Some(Selected::of(1, &[made])));
    assert_eq!(undo(&mut s), json!({"label": "Drop On Page", "selected": [], "page": 1}));
    assert_eq!(redo(&mut s), json!({"label": "Drop On Page", "selected": [made], "page": 1}));
}

/// An `ID` that no shape of the page has any more is left out, and so are all of them on a page that is gone.
#[test]
fn an_id_that_is_on_the_page_no_more_is_left_out() {
    let (mut s, a, b, step) = a_move();
    s.note_selection(step, Some(Selected::of(1, &[a, 900, b])), Some(Selected::of(77, &[a])));
    assert_eq!(undo(&mut s), json!({"label": "Move Object", "selected": [a, b], "page": 1}));
    assert_eq!(redo(&mut s), json!({"label": "Move Object", "selected": [], "page": 77}));
}

/// A note is no command and no edit: the journal, the revision, the drawing and its steps stay as they are.
#[test]
fn a_note_changes_nothing_but_the_step() {
    let (mut s, a, _, step) = a_move();
    let was = snapshot(&s);
    s.note_selection(step, Some(Selected::of(1, &[a])), Some(Selected::of(1, &[a])));
    assert_eq!(snapshot(&s), was);
    Session::isolated().note_selection(1, Some(Selected::of(1, &[a])), None);
}

/// The history is charged four bytes for each `ID` of both lists, and the lists go with the steps that are let go.
#[test]
fn the_bytes_of_the_history_count_the_lists() {
    let (mut s, a, b, step) = a_move();
    let held = |s: &Session| s.history().map(|h| (h.undo_bytes(), h.redo_bytes())).unwrap();
    let was = held(&s).0;
    s.note_selection(step, Some(Selected::of(1, &[a, b])), Some(Selected::of(1, &[a])));
    assert_eq!(held(&s).0, was + 12);
    undo(&mut s);
    let with_lists = held(&s).1;
    s.note_selection(step, None, Some(Selected::of(1, &[])));
    assert_eq!(held(&s).1, with_lists - 4, "a step to redo is told of as well");
}

/// A number that no step has does nothing: a step past the limit of steps, one that a new edit took the place of, and one never made.
#[test]
fn a_note_for_a_step_that_was_let_go_does_nothing() {
    let (mut s, a, b, first) = a_move();
    s.set_history_limits(History::MIN_STEPS, u64::MAX);
    let mut last = first;
    for _ in 0..History::MIN_STEPS {
        last = moved(&mut s, a);
    }
    undo(&mut s);
    let instead = moved(&mut s, a);
    let was = s.history().unwrap().total_bytes();
    for gone in [first, last, instead + 1] {
        s.note_selection(gone, Some(Selected::of(1, &[b])), Some(Selected::of(1, &[b])));
    }
    assert_eq!(s.history().unwrap().total_bytes(), was);
    while s.history().unwrap().undo_len() > 0 {
        assert_eq!(undo(&mut s), json!({"label": "Move Object"}));
    }
}

/// The marks taken round a command say which steps it made: one for an edit and for a batch, and none for a query, a command that fails, an Undo and a Redo, though these two change which step
/// is the newest.
#[test]
fn the_marks_round_a_command_say_which_steps_it_made() {
    let (mut s, a, b, first) = a_move();
    let made_by = |s: &mut Session, cmd: &str, params: Value| -> Vec<u64> {
        let before = s.step_mark().unwrap();
        // A command that fails is one of the cases.
        let _ = s.execute(cmd, &params);
        s.step_mark().unwrap().since(&before).collect()
    };
    let steps = json!([
        {"command": "shape.move", "params": {"ids": [a], "dx": 1.0, "dy": 0.0}},
        {"command": "shape.delete", "params": {"ids": [b], "page": 1}},
    ]);
    assert_eq!(made_by(&mut s, "command.batch", json!({"label": "Tidy", "commands": steps})), [first + 1]);
    assert_eq!(made_by(&mut s, "edit.undo", json!({})), [0_u64; 0]);
    assert_eq!(made_by(&mut s, "edit.redo", json!({})), [0_u64; 0]);
    assert_eq!(made_by(&mut s, "document.inspect", json!({})), [0_u64; 0]);
    assert_eq!(made_by(&mut s, "shape.move", json!({"ids": [900], "dx": 1.0, "dy": 0.0})), [0_u64; 0]);
    assert_eq!(made_by(&mut s, "shape.move", json!({"ids": [a], "dx": 1.0, "dy": 0.0})), [first + 2]);
    assert!(Session::isolated().step_mark().is_none(), "no document, no history");
}

/// The history of a master window numbers its own steps, so a mark of one document says nothing of another's: going to the master window makes no step, and what is noted while it is active is
/// kept with its own step and not with the drawing's step of the same number.
#[test]
fn the_steps_of_a_master_window_are_told_apart_from_the_drawings() {
    let mut s = blank_session();
    let window = add_side_master(&mut s, "drawing", 7, "Master 7", blank_document()).unwrap();
    let drawn = json!({"page": 1, "tool": "rectangle", "points": [[2.0, 2.0], [4.0, 3.0]]});
    let a = id_of(&run(&mut s, "shape.draw", drawn.clone()));
    s.note_selection(1, Some(Selected::of(1, &[])), Some(Selected::of(1, &[a])));
    for _ in 0..2 {
        run(&mut s, "document.run", json!({"document": window, "command": "shape.draw", "params": drawn}));
    }
    let drawing = s.step_mark().unwrap();
    run(&mut s, "document.activate", json!({"document": window}));
    assert_eq!(s.step_mark().unwrap().since(&drawing).count(), 0, "its history has made two steps and the drawing's one");
    s.note_selection(1, Some(Selected::of(1, &[a])), Some(Selected::of(1, &[])));
    run(&mut s, "document.activate", json!({"document": "drawing"}));
    assert_eq!(side_undo_steps(&s, &window), Some(2));
    assert_eq!(undo(&mut s)["selected"], json!([]));
    assert_eq!(redo(&mut s)["selected"], json!([a]));
}

/// A Delete or a Cut that makes no step leaves the step before it with what it had: a cut of nothing but locked shapes (which still copies) and a copy by `edit.cut`.
#[test]
fn a_cut_that_makes_no_step_leaves_the_step_before_it_as_it_was() {
    let mut s = blank_session();
    let (a, locked) = (box_at(&mut s, 3.0, 4.0), box_at(&mut s, 6.0, 4.0));
    lock_delete(&mut s, &[locked]);
    run(&mut s, "shape.move", json!({"ids": [a], "dx": 1.0, "dy": 0.0}));
    run(&mut s, "edit.cut", json!({"ids": [locked], "page": 1}));
    run(&mut s, "edit.cut", json!({"ids": [a], "page": 1, "copy_only": true}));
    assert_eq!(undo(&mut s), json!({"label": "Move Object"}));
}
