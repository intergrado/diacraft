//! The documents of a session: `document.list`, `document.activate` and `document.run`, what a failing command leaves, the clipboard across a switch, the
//! limits and the refusals of a master window. The side documents are put in the session through `test_support`, as the commands that open them will.

use diacraft_engine::test_support::{active_id, add_side_master, add_side_stencil, close_side, side_document, side_held, side_undo_steps};
use diacraft_engine::{CommandSpec, EngineError, Result, Session, cmd::always};
use serde_json::{Value, json};

use crate::{blank_document, blank_session, check_session, run};

fn rectangle() -> Value {
    json!({"page": 1, "tool": "rectangle", "points": [[2.0, 2.0], [4.0, 3.0]]})
}

fn with_master() -> Session {
    let mut s = blank_session();
    assert_eq!(add_side_master(&mut s, "drawing", 7, "Master 7", blank_document()).unwrap(), "master:1");
    s
}

fn draw(s: &mut Session) -> u32 {
    run(s, "shape.draw", rectangle())["id"].as_u64().and_then(|id| u32::try_from(id).ok()).unwrap()
}

fn shapes(s: &Session, id: &str) -> usize {
    side_document(s, id).unwrap().page(1).unwrap().shapes.len()
}

fn refused(s: &mut Session, id: &str, params: Value) -> String {
    match s.execute(id, &params) {
        Err(e) => e.to_string(),
        Ok(v) => panic!("{id} {params} was not refused: {v}"),
    }
}

fn spec(id: &'static str, run: diacraft_engine::Run) -> CommandSpec {
    CommandSpec { id, label: "Test", menu: &[], shortcut: None, params: "none", enabled: always, run, journal: true }
}

#[test]
fn the_drawing_and_a_master_window_are_two_documents_and_the_active_one_takes_the_edits() {
    let mut s = with_master();
    let list = run(&mut s, "document.list", json!({}));
    assert_eq!(list["active"], "drawing");
    let documents = list["documents"].as_array().unwrap();
    assert_eq!(documents.len(), 2);
    assert_eq!(documents[0]["id"], "drawing");
    assert_eq!(documents[0]["kind"], "drawing");
    assert_eq!(documents[0]["active"], true);
    assert_eq!(documents[1]["id"], "master:1");
    assert_eq!(documents[1]["kind"], "master");
    assert_eq!(documents[1]["title"], "Master 7");
    assert_eq!(documents[1]["owner"], "drawing");
    assert_eq!(documents[1]["master"], 7);
    assert_eq!(documents[1]["active"], false);

    let drawing = side_document(&s, "drawing").unwrap();
    let before = s.revision();
    let answer = run(&mut s, "document.activate", json!({"document": "master:1"}));
    assert_eq!(answer["document"], "master:1");
    assert_eq!(answer["switched"], true);
    assert!(s.revision() > before, "a switch moves the revision, so a window draws the other document");
    assert_eq!(run(&mut s, "document.list", json!({}))["active"], "master:1");

    draw(&mut s);
    assert_eq!(shapes(&s, "master:1"), 1, "the shape went to the master's page");
    assert_eq!(shapes(&s, "drawing"), 0, "and not to the drawing");

    run(&mut s, "document.activate", json!({"document": "drawing"}));
    assert_eq!(side_document(&s, "drawing").unwrap(), drawing, "the drawing is as it was");
    assert_eq!(active_id(&s), "drawing");
    check_session(&s).unwrap();
}

#[test]
fn activating_the_active_document_changes_nothing() {
    let mut s = with_master();
    let before = s.revision();
    let answer = run(&mut s, "document.activate", json!({"document": "drawing"}));
    assert_eq!(answer["switched"], false);
    assert_eq!(s.revision(), before);
}

#[test]
fn a_command_run_in_a_document_works_on_that_document_and_leaves_the_active_one_active() {
    let mut s = with_master();
    draw(&mut s);
    let answer = run(&mut s, "document.run", json!({"document": "master:1", "command": "shape.draw", "params": rectangle()}));
    assert_eq!(answer["document"], "master:1");
    assert_eq!(answer["command"], "shape.draw");
    assert!(answer["result"]["id"].is_u64(), "{answer}");
    assert_eq!(active_id(&s), "drawing");
    assert_eq!(shapes(&s, "drawing"), 1);
    assert_eq!(shapes(&s, "master:1"), 1);
    assert_eq!(side_undo_steps(&s, "master:1"), Some(1));
    assert_eq!(side_undo_steps(&s, "drawing"), Some(1));
}

#[test]
fn undo_in_a_document_undoes_that_documents_step() {
    let mut s = with_master();
    draw(&mut s);
    run(&mut s, "document.run", json!({"document": "master:1", "command": "shape.draw", "params": rectangle()}));
    run(&mut s, "document.run", json!({"document": "master:1", "command": "edit.undo"}));
    assert_eq!(shapes(&s, "master:1"), 0, "the master's step is undone");
    assert_eq!(shapes(&s, "drawing"), 1, "the drawing's is not");
    assert_eq!(side_undo_steps(&s, "master:1"), Some(0));
    assert_eq!(side_undo_steps(&s, "drawing"), Some(1));
    assert_eq!(active_id(&s), "drawing");
}

fn switch_draw_then_fail(s: &mut Session, _: &Value) -> Result<Value> {
    s.execute("document.activate", &json!({"document": "master:1"}))?;
    s.execute("shape.draw", &rectangle())?;
    Err(EngineError::Failed { cmd: "test.fail".into(), msg: "gave up".into() })
}

fn switch_draw_then_panic(s: &mut Session, _: &Value) -> Result<Value> {
    s.execute("document.activate", &json!({"document": "master:1"}))?;
    s.execute("shape.draw", &rectangle())?;
    panic!("boom")
}

#[test]
fn a_command_that_fails_or_panics_after_a_switch_leaves_every_document_as_it_was() {
    for (id, body) in [("test.fail", switch_draw_then_fail as diacraft_engine::Run), ("test.panic", switch_draw_then_panic as diacraft_engine::Run)] {
        let mut s = with_master();
        draw(&mut s);
        let drawing = side_document(&s, "drawing").unwrap();
        let master = side_document(&s, "master:1").unwrap();
        let (revision, journal) = (s.revision(), s.journal().len());
        let held = s.published_held();
        assert!(s.run_spec(&spec(id, body), &json!({})).is_err());
        assert_eq!(active_id(&s), "drawing", "{id}: the drawing is active again");
        assert_eq!(side_document(&s, "drawing").unwrap(), drawing, "{id}");
        assert_eq!(side_document(&s, "master:1").unwrap(), master, "{id}");
        assert_eq!(side_undo_steps(&s, "master:1"), Some(0), "{id}");
        assert_eq!(side_undo_steps(&s, "drawing"), Some(1), "{id}");
        assert_eq!((s.revision(), s.journal().len(), s.published_held()), (revision, journal, held), "{id}");
        check_session(&s).unwrap();
        // The session works as it did.
        run(&mut s, "document.run", json!({"document": "master:1", "command": "shape.draw", "params": rectangle()}));
        assert_eq!(shapes(&s, "master:1"), 1, "{id}");
    }
}

#[test]
fn a_command_that_fails_in_a_document_run_leaves_every_document_as_it_was() {
    let mut s = with_master();
    draw(&mut s);
    let drawing = side_document(&s, "drawing").unwrap();
    let master = side_document(&s, "master:1").unwrap();
    let journal = s.journal().len();
    let words = refused(
        &mut s,
        "document.run",
        json!({"document": "master:1", "command": "shape.draw", "params": {"page": 99, "tool": "rectangle", "points": [[1.0, 1.0], [2.0, 2.0]]}}),
    );
    assert!(!words.is_empty());
    assert_eq!(active_id(&s), "drawing");
    assert_eq!(side_document(&s, "drawing").unwrap(), drawing);
    assert_eq!(side_document(&s, "master:1").unwrap(), master);
    assert_eq!(s.journal().len(), journal);
}

#[test]
fn a_command_that_adds_a_document_and_fails_leaves_none() {
    fn add_and_fail(s: &mut Session, _: &Value) -> Result<Value> {
        add_side_master(s, "drawing", 3, "Doomed", blank_document())?;
        s.execute("document.activate", &json!({"document": "master:1"}))?;
        Err(EngineError::Failed { cmd: "test.fail".into(), msg: "gave up".into() })
    }
    let mut s = blank_session();
    draw(&mut s);
    let drawing = side_document(&s, "drawing").unwrap();
    let held = s.published_held();
    assert!(s.run_spec(&spec("test.fail", add_and_fail), &json!({})).is_err());
    assert_eq!(run(&mut s, "document.list", json!({}))["documents"].as_array().unwrap().len(), 1);
    assert_eq!(active_id(&s), "drawing");
    assert_eq!(side_document(&s, "drawing").unwrap(), drawing);
    assert_eq!(s.published_held(), held);
    // The number it took is not given again.
    assert_eq!(add_side_master(&mut s, "drawing", 3, "Again", blank_document()).unwrap(), "master:2");
}

#[test]
fn what_was_copied_in_one_document_pastes_in_another() {
    let mut s = with_master();
    let id = draw(&mut s);
    run(&mut s, "edit.copy", json!({"ids": [id]}));
    run(&mut s, "document.activate", json!({"document": "master:1"}));
    let pasted = run(&mut s, "edit.paste", json!({"page": 1}));
    assert_eq!(pasted["created"], 1);
    assert_eq!(shapes(&s, "master:1"), 1);
    // And back: what was copied is still there.
    run(&mut s, "document.activate", json!({"document": "drawing"}));
    assert_eq!(run(&mut s, "edit.paste", json!({"page": 1}))["created"], 1);
    assert_eq!(shapes(&s, "drawing"), 2);
}

#[test]
fn the_ninth_master_window_is_refused_in_words() {
    let mut s = blank_session();
    for n in 1..=8 {
        assert_eq!(add_side_master(&mut s, "drawing", n, "Master", blank_document()).unwrap(), format!("master:{n}"));
    }
    let e = add_side_master(&mut s, "drawing", 9, "Master", blank_document()).unwrap_err().to_string();
    assert!(e.contains("At most 8 master windows are open at once: close one first."), "{e}");
    assert_eq!(run(&mut s, "document.list", json!({}))["documents"].as_array().unwrap().len(), 9);
    // Closing one makes room, and its number is not given again.
    close_side(&mut s, "master:4").unwrap();
    assert_eq!(add_side_master(&mut s, "drawing", 9, "Master", blank_document()).unwrap(), "master:9");
}

#[test]
fn an_id_that_names_no_document_is_refused_in_words() {
    let mut s = with_master();
    let long = "x".repeat(65);
    for text in
        [long.as_str(), "master:x", "master:", "master:0", "master:01", "master:99999999999", "stencil:", "stencil:a b", "Drawing", "", "master:1 "]
    {
        for command in ["document.activate", "document.run"] {
            let params = if command == "document.run" { json!({"document": text, "command": "edit.undo"}) } else { json!({"document": text}) };
            let words = refused(&mut s, command, params);
            assert!(words.contains("document") || words.contains("master") || words.contains("stencil"), "{text:?}: {words}");
        }
    }
    let words = refused(&mut s, "document.activate", json!({"document": long}));
    assert!(words.contains("at most 64 bytes"), "{words}");
    // A well-formed id of a document that is not open.
    let words = refused(&mut s, "document.activate", json!({"document": "master:2"}));
    assert!(words.contains("No document master:2 is open"), "{words}");
    let words = refused(&mut s, "document.run", json!({"document": "stencil:file-1", "command": "edit.undo"}));
    assert!(words.contains("No document stencil:file-1 is open"), "{words}");
    check_session(&s).unwrap();
}

#[test]
fn a_master_window_refuses_what_belongs_to_the_drawing() {
    let mut s = with_master();
    run(&mut s, "document.activate", json!({"document": "master:1"}));
    let words = refused(&mut s, "file.save", json!({}));
    assert!(words.contains("A master window is saved with its drawing"), "{words}");
    assert!(refused(&mut s, "file.save_as", json!({"path": "x.vsdx"})).contains("saved with its drawing"));
    assert!(refused(&mut s, "file.new", json!({})).contains("A master window of this drawing is open"));
    assert!(refused(&mut s, "file.open", json!({"path": "x.vsdx"})).contains("A master window of this drawing is open"));
    for (id, params) in
        [("page.add", json!({})), ("page.duplicate", json!({"id": 1})), ("page.delete", json!({"id": 1})), ("page.move", json!({"id": 1, "to": 0}))]
    {
        let words = refused(&mut s, id, params);
        assert!(words.contains("A master window has exactly one page"), "{id}: {words}");
    }
    // The drawing is replaced by nothing while its master window is open, whichever document is active.
    run(&mut s, "document.activate", json!({"document": "drawing"}));
    assert!(refused(&mut s, "file.new", json!({})).contains("A master window of this drawing is open"));
    run(&mut s, "page.add", json!({"name": "Second"}));
}

#[test]
fn a_document_run_refuses_the_commands_that_open_close_or_switch_documents() {
    let mut s = with_master();
    for command in ["document.activate", "document.run", "file.open", "file.new", "master.edit", "master.close", "stencil.open", "stencil.close"] {
        let words = refused(&mut s, "document.run", json!({"document": "master:1", "command": command, "params": {}}));
        assert!(words.contains("cannot run inside a document.run call"), "{command}: {words}");
    }
    assert_eq!(active_id(&s), "drawing");
}

#[test]
fn a_document_run_of_an_unknown_command_is_refused() {
    let mut s = with_master();
    assert!(refused(&mut s, "document.run", json!({"document": "master:1", "command": "no.such"})).contains("unknown command"));
}

#[test]
fn the_session_holds_the_sum_of_its_documents() {
    let mut s = blank_session();
    let alone = s.published_held();
    let ledger = s.held_memory().process;
    let mut big = blank_document();
    for _ in 0..40 {
        big.add_page(None).unwrap();
    }
    let id = add_side_master(&mut s, "drawing", 1, "Big", big).unwrap();
    let extra = side_held(&s, &id).unwrap();
    assert!(extra > 0);
    assert_eq!(s.published_held(), alone + extra, "the count adds the side document's");
    assert_eq!(s.held_memory().process, ledger + extra, "and so does the process's ledger, for a document that no file holds");
    run(&mut s, "document.activate", json!({"document": &id}));
    assert_eq!(s.published_held(), alone + extra, "a switch moves nothing");
    run(&mut s, "document.activate", json!({"document": "drawing"}));
    close_side(&mut s, &id).unwrap();
    assert_eq!(s.published_held(), alone);
    assert_eq!(s.held_memory().process, ledger);
}

#[test]
fn a_session_with_no_side_document_counts_as_it_did() {
    let mut s = blank_session();
    draw(&mut s);
    assert_eq!(s.published_held(), s.model_held().unwrap());
    let list = run(&mut s, "document.list", json!({}));
    assert_eq!(list["documents"].as_array().unwrap().len(), 1);
    // A switch to the only document is no switch.
    assert_eq!(run(&mut s, "document.activate", json!({"document": "drawing"}))["switched"], false);
}

#[test]
fn a_stencil_is_run_in_but_never_made_the_active_document() {
    let mut s = blank_session();
    let id = add_side_stencil(&mut s, "file-1", "Stencil", blank_document()).unwrap();
    assert_eq!(id, "stencil:file-1");
    let words = refused(&mut s, "document.activate", json!({"document": &id}));
    assert!(words.contains("no page to show"), "{words}");
    run(&mut s, "document.run", json!({"document": &id, "command": "shape.draw", "params": rectangle()}));
    assert_eq!(shapes(&s, &id), 1);
    assert_eq!(active_id(&s), "drawing");
}

#[test]
fn a_side_document_has_the_shorter_history() {
    let mut s = with_master();
    run(&mut s, "document.activate", json!({"document": "master:1"}));
    for _ in 0..205 {
        draw(&mut s);
    }
    assert_eq!(side_undo_steps(&s, "master:1"), Some(200));
    check_session(&s).unwrap();
}

#[test]
fn a_query_run_in_a_document_is_no_journal_entry_and_a_command_is_one() {
    let mut s = with_master();
    let before = s.journal().len();
    run(&mut s, "document.run", json!({"document": "master:1", "command": "document.inspect"}));
    assert_eq!(s.journal().len(), before, "a query leaves the journal alone");
    run(&mut s, "document.run", json!({"document": "master:1", "command": "shape.draw", "params": rectangle()}));
    assert_eq!(s.journal().len(), before + 1);
    assert_eq!(s.journal().last().map(|(id, _)| id.as_str()), Some("document.run"));
}

#[test]
fn the_document_commands_with_no_drawing_open() {
    let mut s = Session::isolated();
    let list = run(&mut s, "document.list", json!({}));
    assert_eq!(list["documents"], json!([]));
    assert_eq!(list["active"], Value::Null);
    assert!(refused(&mut s, "document.activate", json!({"document": "drawing"})).contains("no document open"));
}

#[test]
fn the_params_docs_name_the_keys_of_the_document_commands() {
    let keys = |id: &str| diacraft_engine::param_keys(diacraft_engine::find_command(id).unwrap().params).unwrap();
    assert_eq!(keys("document.activate"), ["document"]);
    assert_eq!(keys("document.run"), ["document", "command", "params"]);
    assert!(keys("document.list").is_empty());
}

#[test]
fn a_master_window_of_a_stencil_that_is_active_keeps_the_drawing_from_being_replaced() {
    let mut s = blank_session();
    add_side_stencil(&mut s, "file-1", "Stencil", blank_document()).unwrap();
    assert_eq!(add_side_master(&mut s, "stencil:file-1", 2, "Master 2", blank_document()).unwrap(), "master:1");
    // The drawing has no window of its own: it is replaced as it was, the stencil staying open.
    run(&mut s, "document.activate", json!({"document": "master:1"}));
    let words = refused(&mut s, "file.new", json!({}));
    assert!(words.contains("A master window is active"), "{words}");
    assert!(refused(&mut s, "file.open", json!({"path": "x.vsdx"})).contains("A master window is active"));
    assert_eq!(active_id(&s), "master:1");
    run(&mut s, "document.activate", json!({"document": "drawing"}));
    run(&mut s, "file.new", json!({}));
    assert_eq!(active_id(&s), "drawing");
}

/// A window that shows a document beside the active one reads it: nothing is made active, nothing moves, and the same allocation says that the document has not changed.
#[test]
fn a_document_is_read_without_being_made_active() {
    let mut s = with_master();
    draw(&mut s);
    run(&mut s, "document.activate", json!({"document": "master:1"}));
    let revision = s.revision();
    let drawing = std::sync::Arc::clone(s.document_in("drawing").expect("the drawing is open"));
    assert_eq!(drawing.page(1).unwrap().shapes.len(), 1);
    assert!(std::ptr::eq(s.drawing_document().unwrap(), &*drawing), "no copy is made");
    assert!(std::ptr::eq(s.document().unwrap(), &**s.document_in("master:1").unwrap()));
    for id in ["", "master:9", "stencil:file-1", "page"] {
        assert!(s.document_in(id).is_none(), "{id:?}");
    }
    assert_eq!((active_id(&s), s.revision()), ("master:1".to_owned(), revision));
    draw(&mut s);
    assert!(std::sync::Arc::ptr_eq(&drawing, s.document_in("drawing").unwrap()), "an edit of the master leaves the drawing as it was");
}

/// The name of the master alone, as the question of its window says it: the window's title names what the master belongs to as well.
#[test]
fn a_master_window_knows_what_its_master_is_called() {
    let mut s = blank_session();
    let made = run(&mut s, "master.new", json!({"name": "Box (large)"}));
    run(&mut s, "master.edit", json!({"master": made["id"]}));
    assert_eq!(s.master_window_name("master:1").as_deref(), Some("Box (large)"));
    assert_eq!(s.master_windows().next().unwrap().title, "Box (large) (Document Stencil)");
    for id in ["drawing", "master:2", ""] {
        assert_eq!(s.master_window_name(id), None, "{id:?}");
    }
    run(&mut s, "document.activate", json!({"document": "drawing"}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(s.master_window_name("master:1"), None, "the drawing has the master no more");
}
