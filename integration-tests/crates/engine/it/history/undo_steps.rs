//! Several steps in one call of `edit.undo` and `edit.redo`, and the names `edit.history` answers.

use std::sync::Arc;

use diacraft_doc::{ForeignData, Media, Shape};
use diacraft_engine::{EngineError, History, Session, find_command, param_keys};
use serde_json::{Value, json};

use crate::draw::protect::protect::on_page;
use crate::draw::shapes::edit::drop_shape;
use crate::{blank_session, run, snapshot};

/// A session with `n` rectangles dropped one by one, each a step.
fn dropped(n: u32) -> Session {
    let mut s = blank_session();
    for k in 0..n {
        drop_shape(&mut s, "rectangle", 2.0 + 2.0 * f64::from(k), 4.0);
    }
    s
}

/// What `edit.history` answers.
fn history(s: &mut Session) -> Value {
    run(s, "edit.history", json!({}))
}

/// The answer of `edit.history` with these names.
fn names(undo: &[&str], redo: &[&str]) -> Value {
    json!({"undo": undo, "redo": redo})
}

/// Why `cmd` with `params` is refused.
fn refusal(s: &mut Session, cmd: &str, params: &Value) -> String {
    s.execute(cmd, params).expect_err("refused").to_string()
}

#[test]
fn the_commands_of_the_history_take_steps_or_nothing() {
    let keys = |id: &str| param_keys(find_command(id).unwrap().params).unwrap();
    assert_eq!(keys("edit.undo"), ["steps", "window"], "an Undo may also show the master's window it opens");
    assert_eq!(keys("edit.redo"), ["steps"]);
    let spec = find_command("edit.history").unwrap();
    assert_eq!((spec.label, spec.menu, spec.params, spec.journal), ("Show Undo Steps", &["Edit"][..], "none", false));
}

/// Line by line.
#[test]
fn several_steps_are_taken_back_and_put_again_newest_first() {
    let mut s = blank_session();
    let mut after = Vec::new();
    let [a, b, c, d] = [2.0, 4.0, 6.0, 8.0].map(|x| {
        let id = drop_shape(&mut s, "rectangle", x, 4.0);
        after.push(snapshot(&s).document);
        id
    });
    let four = ["Drop On Page"; 4];
    assert_eq!(history(&mut s), names(&four, &[]));

    let answer = run(&mut s, "edit.undo", json!({"steps": 3}));
    assert_eq!(answer, json!({"label": "Drop On Page", "selected": [], "page": 1, "steps": 3}));
    assert_eq!(snapshot(&s).document, after[0], "A alone");
    assert!(on_page(&s, a) && ![b, c, d].iter().any(|id| on_page(&s, *id)));
    assert_eq!(history(&mut s), names(&four[..1], &four[..3]));

    assert_eq!(run(&mut s, "edit.redo", json!({})), json!({"label": "Drop On Page"}), "B alone, and no `steps`");
    assert_eq!(snapshot(&s).document, after[1]);
    assert_eq!(run(&mut s, "edit.redo", json!({"steps": 2})), json!({"label": "Drop On Page", "steps": 2}), "C, then D");
    assert_eq!(snapshot(&s).document, after[3]);

    let before = snapshot(&s);
    let words = refusal(&mut s, "edit.undo", &json!({"steps": 5}));
    assert!(words.contains("the history holds 4 steps to undo, fewer than the 5 asked for"), "{words}");
    assert_eq!(snapshot(&s), before);
    assert!([a, b, c, d].iter().all(|id| on_page(&s, *id)));

    run(&mut s, "shape.delete", json!({"ids": [a], "page": 1}));
    run(&mut s, "shape.move", json!({"ids": [b], "dx": 1.0, "dy": 0.0}));
    let answer = run(&mut s, "edit.undo", json!({"steps": 2}));
    assert_eq!(answer, json!({"label": "Delete", "selected": [a], "page": 1, "steps": 2}), "the answer of the last step taken");
    assert_eq!(snapshot(&s).document, after[3]);
}

#[test]
fn one_step_asked_for_is_the_same_as_none_but_for_the_steps_of_the_answer() {
    let mut s = dropped(3);
    for cmd in ["edit.undo", "edit.redo"] {
        let bare = run(&mut s, cmd, json!({}));
        let left = snapshot(&s).document;
        run(&mut s, if cmd == "edit.undo" { "edit.redo" } else { "edit.undo" }, json!({}));
        let mut asked = run(&mut s, cmd, json!({"steps": 1}));
        assert_eq!(asked.as_object_mut().and_then(|a| a.remove("steps")), Some(json!(1)), "{cmd}");
        assert_eq!(asked, bare, "{cmd}");
        assert_eq!(snapshot(&s).document, left, "{cmd}");
    }
    let answer = run(&mut s, "edit.undo", json!({"steps": null}));
    assert!(answer.get("steps").is_none(), "a `null` is left out: {answer}");
}

#[test]
fn a_bad_count_of_steps_is_refused_with_nothing_changed() {
    let mut s = dropped(3);
    run(&mut s, "edit.undo", json!({}));
    let before = snapshot(&s);
    let asked: [(&str, u32, &str); 2] = [
        ("edit.undo", 2, "the history holds 2 steps to undo, fewer than the 3 asked for"),
        ("edit.redo", 1, "the history holds 1 step to redo, fewer than the 2 asked for"),
    ];
    for (cmd, held, too_many) in asked {
        let counts = [
            (json!(0), "`steps` must be 1 or more"),
            (json!(1.5), "`steps` must be a whole number"),
            (json!("3"), "`steps` must be a whole number"),
            (json!(-1), "`steps` must be a whole number"),
            (json!(held + 1), too_many),
        ];
        for (steps, said) in counts {
            let words = refusal(&mut s, cmd, &json!({"steps": steps}));
            assert!(words.contains(said), "{cmd} {steps}: {words}");
            assert_eq!(snapshot(&s), before, "{cmd} {steps}: nothing changed, nothing in the journal");
        }
    }
}

#[test]
fn a_history_with_no_step_refuses_in_the_words_of_one_undo_whatever_is_asked() {
    let mut s = blank_session();
    for (cmd, said) in [("edit.undo", "nothing to undo"), ("edit.redo", "nothing to redo")] {
        for params in [json!({"steps": 0}), json!({"steps": 9})] {
            let error = s.execute(cmd, &params).expect_err("refused");
            assert_eq!(error, EngineError::Disabled { cmd: cmd.to_owned(), reason: said.to_owned() }, "{cmd} {params}");
        }
    }
}

#[test]
fn a_call_of_several_steps_is_one_entry_of_the_journal_and_replays_to_the_same() {
    let mut s = dropped(4);
    run(&mut s, "edit.undo", json!({"steps": 3}));
    run(&mut s, "edit.redo", json!({"steps": 2}));
    let journal = s.journal().to_vec();
    assert_eq!(journal[journal.len() - 2..], [("edit.undo".to_owned(), json!({"steps": 3})), ("edit.redo".to_owned(), json!({"steps": 2}))]);
    assert_eq!(journal.len(), 6, "four drops and two calls: {journal:?}");

    let mut replayed = blank_session();
    for (cmd, params) in &journal {
        run(&mut replayed, cmd, params.clone());
    }
    let (held, again) = (snapshot(&s), snapshot(&replayed));
    assert_eq!((again.undo_steps, again.redo_steps), (held.undo_steps, held.redo_steps));
    assert_eq!(history(&mut replayed), history(&mut s));
}

#[test]
fn a_new_edit_after_several_undos_leaves_no_redo() {
    let mut s = dropped(4);
    run(&mut s, "edit.undo", json!({"steps": 3}));
    drop_shape(&mut s, "rectangle", 9.0, 2.0);
    assert_eq!(history(&mut s), names(&["Drop On Page", "Drop On Page"], &[]));
}

/// The bytes the steps of each direction are charged.
fn bytes(s: &Session) -> (u64, u64) {
    s.history().map_or((0, 0), |h| (h.undo_bytes(), h.redo_bytes()))
}

#[test]
fn several_steps_in_one_call_leave_what_as_many_calls_leave() {
    let mut s = dropped(3);
    let last_dropped = drop_shape(&mut s, "rectangle", 9.0, 2.0);
    run(&mut s, "shape.delete", json!({"ids": [last_dropped], "page": 1}));
    for (cmd, back) in [("edit.undo", "edit.redo"), ("edit.redo", "edit.undo")] {
        if cmd == "edit.redo" {
            run(&mut s, "edit.undo", json!({"steps": 3}));
        }
        let at_once = run(&mut s, cmd, json!({"steps": 3}));
        let together = (snapshot(&s).document, history(&mut s), bytes(&s));
        run(&mut s, back, json!({"steps": 3}));
        let mut last = Value::Null;
        for _ in 0..3 {
            last = run(&mut s, cmd, json!({}));
        }
        assert_eq!((snapshot(&s).document, history(&mut s), bytes(&s)), together, "{cmd}: the drawing, the names and the bytes");
        assert_eq!((at_once.get("label"), at_once.get("selected")), (last.get("label"), last.get("selected")), "{cmd}");
        run(&mut s, back, json!({"steps": 3}));
    }
}

/// Puts a picture of a megabyte on page 1, as an edit: the step before it holds little, and taking it back leaves a step that holds the picture.
fn add_picture(s: &mut Session, k: u8) {
    let picture = Shape {
        id: 10_000 + u32::from(k),
        foreign: Some(Arc::new(ForeignData {
            picture: Some(Arc::new(Media {
                part: Arc::from(format!("/pictures/image{k}.png")),
                content_type: Arc::from("image/png"),
                bytes: Arc::from(vec![k; 1_000_000]),
            })),
            ..ForeignData::default()
        })),
        ..Shape::default()
    };
    s.edit("add a picture", move |doc| {
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        page.shapes.push(Arc::new(picture));
        Ok(())
    })
    .unwrap();
}

#[test]
fn steps_too_large_for_the_history_let_go_of_the_farthest_redo_steps() {
    let mut s = blank_session();
    s.set_history_limits(History::DEFAULT_LIMIT, 2_500_000);
    for k in 0..5 {
        add_picture(&mut s, k);
    }
    assert_eq!(s.history().map(History::undo_len), Some(5), "a step before a picture holds little");

    run(&mut s, "edit.undo", json!({"steps": 5}));
    assert_eq!(s.history().map(History::redo_len), Some(2), "two pictures fit the bytes of the Redo steps");
    let before = snapshot(&s);
    let words = refusal(&mut s, "edit.redo", &json!({"steps": 3}));
    assert!(words.contains("the history holds 2 steps to redo, fewer than the 3 asked for"), "{words}");
    assert_eq!(snapshot(&s), before);

    run(&mut s, "edit.redo", json!({"steps": 2}));
    assert_eq!(s.document().and_then(|d| d.pages.get(0)).map(|p| p.shapes.len()), Some(2), "the nearest two pictures are back");
    let words = refusal(&mut s, "edit.redo", &json!({}));
    assert!(words.contains("the farther steps were let go"), "{words}");
}

#[test]
fn inside_a_batch_several_steps_are_refused_as_one_is() {
    let mut s = dropped(3);
    run(&mut s, "edit.undo", json!({}));
    let before = snapshot(&s);
    for (cmd, steps) in [("edit.undo", 1), ("edit.undo", 2), ("edit.redo", 1)] {
        let batch = json!({"commands": [{"command": cmd, "params": {"steps": steps}}]});
        let words = refusal(&mut s, "command.batch", &batch);
        assert!(words.contains("cannot run inside a batch"), "{cmd} {steps}: {words}");
        assert_eq!(snapshot(&s), before, "{cmd} {steps}");
    }
}

#[test]
fn the_history_of_a_new_drawing_is_two_empty_lists_and_the_query_is_no_step() {
    let mut s = blank_session();
    let before = snapshot(&s);
    assert_eq!(history(&mut s), names(&[], &[]));
    assert_eq!(snapshot(&s), before, "nothing changed, nothing in the journal");

    drop_shape(&mut s, "rectangle", 2.0, 4.0);
    let before = snapshot(&s);
    assert_eq!(history(&mut s), names(&["Drop On Page"], &[]));
    assert_eq!(snapshot(&s), before);

    let error = Session::isolated().execute("edit.history", &json!({})).expect_err("needs a drawing");
    assert_eq!(error, EngineError::Disabled { cmd: "edit.history".to_owned(), reason: "no document open".to_owned() });
}
