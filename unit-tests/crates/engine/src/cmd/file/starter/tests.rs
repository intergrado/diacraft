use super::*;

/// A drawing on view with an edit that can be undone.
fn on_view() -> Session {
    let mut s = Session::new();
    s.execute("file.new", &json!({ "units": "us" })).unwrap();
    s.execute("page.rename", &json!({ "id": 1, "name": "Before" })).unwrap();
    s
}

/// A content that names a master that does not exist is refused by the template's name and the step's reason, and the drawing on view is as it was: half a process is never opened.
#[test]
fn content_that_names_no_master_is_refused_in_words_and_the_drawing_on_view_stays() {
    let spec = template::find("bpmn_leave_request").unwrap();
    let mut s = on_view();
    let (before, revision, open) = (s.document().unwrap().clone(), s.revision(), s.stencils().open_builtins().to_vec());
    let refused = start_drawn(&mut s, "file.new", spec, Units::Us, |drawing, _| {
        for master in ["bpmn.pool", "bpmn.no-such-master"] {
            drawing.execute("shape.drop", &json!({ "page": 1, "master": master, "stencil": "bpmn", "x": 5.0, "y": 5.0 }))?;
        }
        Ok(())
    })
    .map_err(|e| not_made("file.new", spec.id, e))
    .err()
    .unwrap();
    let words = "`file.new` failed: the template `bpmn_leave_request` was not made: no master `bpmn.no-such-master` in the built-in stencil `bpmn`";
    assert!(refused.to_string().starts_with(words), "{refused}");
    assert_eq!(s.document(), Some(&before));
    assert_eq!((s.revision(), s.stencils().open_builtins().to_vec()), (revision, open));
    assert_eq!(s.history().unwrap().undo_len(), 1);
}

/// The kind of an error says what is to be done about it, and stays: a stencil that has not come is waited for, and is no failure of the template.
#[test]
fn what_stopped_a_process_keeps_its_kind_and_a_stencil_to_wait_for_keeps_its_words() {
    let told = |e: EngineError| not_made("file.new", "bpmn_leave_request", e);
    let lead = "the template `bpmn_leave_request` was not made: ";
    let (cmd, stencil) = ("shape.drop".to_owned(), "bpmn".to_owned());
    assert_eq!(told(not_loaded(&cmd, &stencil, "wait")), not_loaded("file.new", "bpmn", "wait"));
    assert_eq!(told(stencil_unavailable(&cmd, &stencil, "gone")), stencil_unavailable("file.new", "bpmn", format!("{lead}gone")));
    assert_eq!(told(internal(&cmd, "a bug")), internal("file.new", format!("{lead}a bug")));
    assert_eq!(told(failed(&cmd, "no room")), failed("file.new", format!("{lead}no room")));
    assert_eq!(told(crate::error::bad(&cmd, "no such")), failed("file.new", format!("{lead}no such")));
}
