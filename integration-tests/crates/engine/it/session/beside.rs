//! A session beside others, as a window that holds one for each open drawing has them: a session that waits rests (`Session::rest`), and the one that comes to the front takes the copy
//! and the person's settings of the one that was there (`Session::take_copy_from`, `Session::take_person_settings_from`).

use std::sync::Arc;

use diacraft_doc::{Document, ForeignData, Owner, RawAttrs, ShapeType};
use diacraft_engine::test_support::{active_id, add_side_master, side_document, side_held, side_undo_steps};
use diacraft_engine::{ClipboardOffer, EngineError, Received, Session};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Value, json};

use crate::draw::copy::clip_shapes::fragment_of;
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::io::across::across::png;
use crate::support::native_common::{Dir, pinned};
use crate::{blank_document, blank_session, check_session, run, snapshot};

/// A drawing worked on step by step, with every answer kept. With `rests` the session rests after each step.
struct Worked {
    s: Session,
    rests: bool,
    answers: Vec<Value>,
}

impl Worked {
    /// Two shapes with a connector between them, a third whose width is a formula over the first's, and a container round the first: moved, sized, undone, redone, copied, pasted and
    /// deleted.
    fn new(rests: bool) -> Worked {
        let mut w = Worked { s: pinned(), rests, answers: Vec::new() };
        let a = w.dropped("rectangle", 2.0, 6.0);
        let b = w.dropped("rectangle", 7.0, 6.0);
        let reader = w.dropped("ellipse", 4.5, 2.5);
        let connector = id_of(&w.step("connector.add", json!({"from": {"id": a}, "to": {"id": b}})));
        w.step("connector.add", json!({"from": {"id": b}, "to": {"id": reader}}));
        w.step("sheet.set_cell", json!({"id": reader, "cell": "Width", "formula": format!("=Sheet.{a}!Width*0.75")}));
        w.step("container.add", json!({"ids": [a], "heading": "Stage"}));
        w.step("shape.move", json!({"ids": [b], "dx": 0.5, "dy": -1.25}));
        w.step("shape.resize", json!({"id": a, "x": 1.5, "y": 5.0, "width": 1.25, "height": 1.0}));
        w.step("edit.undo", json!({}));
        w.step("edit.redo", json!({}));
        w.step("edit.copy", json!({"ids": [a, b, connector]}));
        w.step("edit.paste", json!({}));
        w.step("shape.delete", json!({"ids": [b]}));
        w.step("shape.move", json!({"ids": [a], "dx": -0.25, "dy": 0.5}));
        w
    }

    fn step(&mut self, id: &str, params: Value) -> Value {
        let answer = run(&mut self.s, id, params);
        if self.rests {
            let before = snapshot(&self.s);
            self.s.rest();
            assert!(snapshot(&self.s) == before, "a rest after {id} changed the drawing, its history, its revision or the journal");
        }
        self.answers.push(answer.clone());
        answer
    }

    fn dropped(&mut self, master: &str, x: f64, y: f64) -> u32 {
        id_of(&self.step("shape.drop", json!({"master": master, "page": 1, "x": x, "y": y})))
    }
}

/// What the session holds with nothing kept that is made again when it is asked for: its documents and its stencils. (Its drawing has no file.)
fn bare(s: &Session) -> u64 {
    s.published_held() + s.held_memory().stencils
}

/// The kept count of the model is the count made whole, or more where the session says that it may be.
fn counted_as_whole(s: &Session, when: &str) {
    let (kept, exact) = (s.model_held().unwrap(), s.model_held_exact().unwrap());
    assert!(kept >= exact, "a count under what is held {when}: {kept} against {exact}");
    if s.model_held_drifted() == Some(false) {
        assert_eq!(kept, exact, "the count is exact {when}");
    }
}

/// Two shapes on page 1 of the active document with a connector between them, and a third whose width reads the first's. → the first
fn joined(s: &mut Session) -> u32 {
    let a = drop_shape(s, "rectangle", 2.0, 6.0);
    let b = drop_shape(s, "rectangle", 7.0, 6.0);
    let reader = drop_shape(s, "ellipse", 4.5, 2.5);
    run(s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}}));
    run(s, "sheet.set_cell", json!({"id": reader, "cell": "Width", "formula": format!("=Sheet.{a}!Width*0.75")}));
    a
}

/// A drawing with one shape on it, which is copied.
fn copied(master: &str) -> Session {
    let mut s = blank_session();
    let id = drop_shape(&mut s, master, 3.0, 3.0);
    run(&mut s, "edit.copy", json!({"ids": [id]}));
    s
}

/// Copies the first shape of the session's page once more.
fn copy_again(s: &mut Session) {
    let id = top(doc(s))[0];
    run(s, "edit.copy", json!({"ids": [id]}));
}

/// What the window does after a copy: hands the shapes to the system clipboard, and hears that it took them.
fn publish(s: &mut Session) {
    let fragment = fragment_of(s);
    s.clipboard_offered(&fragment).unwrap();
    s.clipboard_published(&fragment).unwrap();
}

fn undo_steps(s: &Session) -> usize {
    s.history().unwrap().undo_len()
}

fn top(d: &Document) -> Vec<u32> {
    d.page(1).unwrap().shapes.iter().map(|shape| shape.id).collect()
}

#[test]
fn a_session_at_rest_answers_as_before() {
    // Each has a folder of its own, so that the two files have one name.
    let (plain_dir, rested_dir) = (Dir::new(), Dir::new());
    for ext in ["diacraft", "vsdx", "odg"] {
        let name = format!("drawing.{ext}");
        let (mut plain, mut rested) = (Worked::new(false), Worked::new(true));
        assert_eq!(rested.answers, plain.answers, "every command answers the same");
        assert!(rested.s.document() == plain.s.document(), "and leaves the same drawing");
        for (w, dir) in [(&mut plain, &plain_dir), (&mut rested, &rested_dir)] {
            run(&mut w.s, "file.save_as", json!({"path": dir.path(&name)}));
        }
        assert!(plain_dir.read(&name) == rested_dir.read(&name), "the .{ext} file is another one");
        let steps = undo_steps(&plain.s);
        assert!(steps > 10 && undo_steps(&rested.s) == steps, "{steps} steps");
        for left in (0..steps).rev() {
            plain.step("edit.undo", json!({}));
            rested.step("edit.undo", json!({}));
            assert!(rested.s.document() == plain.s.document(), ".{ext}: the drawing with {left} steps left to undo");
        }
        check_session(&rested.s).unwrap();
    }
}

#[test]
fn a_rest_gives_back_what_it_held() {
    let (mut s, mut twin) = (Worked::new(false).s, Worked::new(false).s);
    assert!(s.snap_page(1).is_some());
    let before = s.budget().held();
    assert!(before > bare(&s) && s.calc_index_held() > 0 && s.snap_reads().len() == 1, "the control: the session keeps what its edits made");
    let kept = (s.model_held(), s.published_held());

    s.rest();
    let after = s.budget().held();
    assert_eq!(after, bare(&s), "nothing is counted but the documents and the stencils: it was {before}");
    assert_eq!((s.calc_index_held(), s.snap_reads().len()), (0, 0));
    assert_eq!((s.model_held(), s.published_held()), kept, "the count of the model has not moved");
    counted_as_whole(&s, "after the rest");
    s.rest();
    assert_eq!(s.budget().held(), after, "a second rest finds nothing to give back");

    let id = top(doc(&s))[0];
    for each in [&mut s, &mut twin] {
        run(each, "shape.move", json!({"ids": [id], "dx": 0.25, "dy": 0.25}));
        counted_as_whole(each, "after the next edit");
    }
    assert!(doc(&s) == doc(&twin));
    assert_eq!((s.model_held(), s.published_held()), (twin.model_held(), twin.published_held()));
    assert!(s.calc_index_held() > 0 && s.budget().held() > bare(&s), "the next edit makes what it needs again");
    assert!(s.budget().held() <= twin.budget().held(), "and no more than a session holds that never rested");
}

#[test]
fn a_rest_with_a_master_window_open_keeps_the_window() {
    let mut s = blank_session();
    assert_eq!(add_side_master(&mut s, "drawing", 7, "Master 7", blank_document()).unwrap(), "master:1");
    let mut first = Vec::new();
    for id in ["master:1", "drawing"] {
        run(&mut s, "document.activate", json!({"document": id}));
        first.push((id, joined(&mut s)));
    }
    let state = |s: &mut Session| {
        let list = run(s, "document.list", json!({}));
        let documents = ["drawing", "master:1"].map(|id| (side_document(s, id).unwrap(), side_undo_steps(s, id).unwrap(), side_held(s, id).unwrap()));
        (list, active_id(s), documents, s.revision(), s.journal().len())
    };
    for active in ["master:1", "drawing"] {
        run(&mut s, "document.activate", json!({"document": active}));
        for (id, shape) in &first {
            let edit = json!({"document": id, "command": "shape.move", "params": {"ids": [shape], "dx": 0.0, "dy": -0.5}});
            run(&mut s, "document.run", edit);
        }
        let before = state(&mut s);
        assert!(s.budget().held() > bare(&s), "the control: something is kept");
        s.rest();
        assert_eq!(s.budget().held(), bare(&s), "with {active} active: what was kept for the drawing and for its window is given back");
        assert!(state(&mut s) == before, "with {active} active: the window stays, and both documents with their steps");
        let sum: u64 = before.2.iter().map(|(_, _, held)| held).sum();
        assert_eq!(s.published_held(), sum, "the count is the sum of the two documents");
    }
    // Each is worked on and undone as before.
    for (id, shape) in first {
        run(&mut s, "document.activate", json!({"document": id}));
        let was = side_document(&s, id).unwrap();
        run(&mut s, "shape.move", json!({"ids": [shape], "dx": 1.0, "dy": 0.0}));
        assert!(side_document(&s, id).unwrap() != was);
        run(&mut s, "edit.undo", json!({}));
        assert!(side_document(&s, id).unwrap() == was, "{id}");
    }
    check_session(&s).unwrap();
}

#[test]
fn a_copy_goes_to_another_session() {
    let dir = Dir::new();
    let mut a = blank_session();
    let shape = drop_shape(&mut a, "rectangle", 2.0, 6.0);
    run(&mut a, "layer.add", json!({"name": "Wiring", "color": "#00ff00"}));
    run(&mut a, "layer.assign", json!({"ids": [shape], "layers": ["Wiring"]}));
    let picture = id_of(&run(&mut a, "insert.picture", json!({"path": dir.write("p.png", &png(40)), "x": 8.0, "y": 2.0})));
    run(&mut a, "edit.copy", json!({"ids": [shape, picture]}));
    let (theirs, serial, bytes) = (snapshot(&a), a.copy_serial(), fragment_of(&a));

    let mut b = blank_session();
    drop_shape(&mut b, "diamond", 1.0, 1.0);
    let before = snapshot(&b);
    let masters = doc(&b).masters.len();
    assert!(b.take_copy_from(&a).unwrap(), "the copy is taken");
    assert!(snapshot(&b) == before, "which edits nothing");
    let answer = run(&mut b, "edit.paste", json!({}));
    assert_eq!(answer["created"], 2, "{answer}");
    let pasted: Vec<u32> = answer["ids"].as_array().unwrap().iter().map(|id| u32::try_from(id.as_u64().unwrap()).unwrap()).collect();
    let d = doc(&b);
    let shapes: Vec<_> = pasted.iter().map(|id| d.shape(&d.find_shape(Owner::Page(1), *id).unwrap()).unwrap().clone()).collect();
    assert!(shapes[0].master.is_some_and(|id| d.master(id).is_some()), "the shape has its master");
    assert_eq!(d.masters.len(), masters + 1, "which came with it");
    let shown = shapes[1].foreign.as_ref().and_then(|foreign| foreign.picture.as_ref()).unwrap();
    assert_eq!(shown.bytes.as_ref(), png(40).as_slice(), "the picture came with its shape");
    let layers = run(&mut b, "layer.list", json!({}));
    assert_eq!((&layers["layers"][0]["name"], &layers["layers"][0]["color"]), (&json!("Wiring"), &json!("#00ff00")), "{layers}");

    run(&mut b, "edit.undo", json!({}));
    assert!(b.document() == before.document.as_ref(), "one Undo takes back the shapes with all they brought");
    assert!(snapshot(&a) == theirs, "the first drawing is as it was");
    assert_eq!((a.copy_serial(), fragment_of(&a)), (serial, bytes), "and its copy too");
    assert!(!b.take_copy_from(&a).unwrap(), "the same copy is not taken twice");
}

#[test]
fn the_newer_copy_stays() {
    let (mut a, mut b) = (copied("rectangle"), copied("ellipse"));
    let own = fragment_of(&b);
    assert!(!b.take_copy_from(&a).unwrap(), "the second session copied after the first");
    assert_eq!(fragment_of(&b), own);
    assert!(a.take_copy_from(&b).unwrap(), "the older copy gives way");
    assert!(!a.take_copy_from(&b).unwrap() && !b.take_copy_from(&a).unwrap(), "both have the one copy now");
    assert!(!b.clipboard().unwrap().is_foreign(), "it is still the copy of a shape of its own in the drawing it was made in");

    // A copy that a failed batch took back is no copy: what the session has is as old as it was.
    let id = top(doc(&a))[0];
    let copy = json!({"command": "edit.copy", "params": {"ids": [id]}});
    copy_again(&mut b);
    a.execute("command.batch", &json!({"commands": [copy, {"command": "page.rename", "params": {"id": 999, "name": "Nowhere"}}]})).unwrap_err();
    assert!(a.take_copy_from(&b).unwrap(), "the copy the batch made is gone, and the other session's is the newer one");

    // A paste makes no copy, and a cut makes one.
    run(&mut a, "edit.paste", json!({}));
    assert!(!b.take_copy_from(&a).unwrap(), "the copy pasted is the one both have");
    run(&mut a, "edit.cut", json!({"ids": [id]}));
    assert!(b.take_copy_from(&a).unwrap());

    // Shapes read from the system clipboard are the session's copy from then on, newer than what was copied before.
    let elsewhere = fragment_of(&copied("hexagon"));
    assert_eq!(b.receive_clipboard(ClipboardOffer::Shapes(&elsewhere)).unwrap(), Received::Replaced);
    assert!(!b.take_copy_from(&a).unwrap() && a.take_copy_from(&b).unwrap());

    // With nothing copied there is nothing to take, and anything is newer than nothing.
    let mut c = blank_session();
    assert!(!a.take_copy_from(&c).unwrap());
    assert!(c.take_copy_from(&a).unwrap());
    run(&mut c, "file.new", json!({}));
    assert!(c.clipboard().is_none() && c.take_copy_from(&a).unwrap(), "a new drawing starts with no copy");
}

/// Of two sessions a window pastes the copy made or read last, and any copy before none.
#[test]
fn a_session_says_whether_its_copy_is_the_newer_one() {
    let (mut a, b, none) = (copied("rectangle"), copied("ellipse"), blank_session());
    let newer = |a: &Session, b: &Session| (a.has_newer_copy_than(b), b.has_newer_copy_than(a));
    assert_eq!((newer(&a, &b), newer(&a, &none), newer(&none, &blank_session())), ((false, true), (true, false), (false, false)));
    assert!(a.take_copy_from(&b).unwrap());
    assert_eq!(newer(&a, &b), (false, false), "both have the one copy");
    copy_again(&mut a);
    assert_eq!(newer(&a, &b), (true, false));
}

#[test]
fn a_copy_the_format_does_not_carry_is_refused_in_words() {
    let object = ForeignData { attrs: RawAttrs::from_pairs([("ForeignType", "Object")]), rel_id: Some(Arc::from("rId7")), ..ForeignData::default() };
    let shape =
        ShapeBuilder::new(1).kind(ShapeType::Foreign).foreign(object).cell("PinX", "3").cell("PinY", "3").cell("Width", "1").cell("Height", "1");
    let mut b = copied("ellipse");
    publish(&mut b);
    let mut a = Session::with_test_document(DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build()).unwrap();
    run(&mut a, "edit.copy", json!({"ids": [1]}));
    let why = a.clipboard_fragment().unwrap().unwrap().not_carried.unwrap();
    let (before, own) = (snapshot(&b), fragment_of(&b));
    let refused = b.take_copy_from(&a).unwrap_err();
    let EngineError::Failed { msg, .. } = &refused else { panic!("{refused:?}") };
    assert!(msg == &why && msg.contains("embedded object"), "{msg}");
    assert!(snapshot(&b) == before);
    assert_eq!(fragment_of(&b), own, "the session has the copy it had");
    assert_eq!(b.receive_clipboard(ClipboardOffer::Unavailable).unwrap(), Received::Local);
    assert_eq!(run(&mut b, "edit.paste", json!({}))["created"], 1, "and pastes it");
}

/// The window's Cut copies first, and takes the shapes off once the system clipboard has the copy: between the two it waits in the session it was made in.
#[test]
fn a_cut_is_not_carried() {
    let mut a = blank_session();
    let id = drop_shape(&mut a, "rectangle", 3.0, 3.0);
    run(&mut a, "edit.cut", json!({"ids": [id], "page": 1, "copy_only": true}));
    let fragment = fragment_of(&a);
    a.clipboard_offered(&fragment).unwrap();
    let (theirs, serial) = (snapshot(&a), a.copy_serial());

    let mut b = blank_session();
    let made = b.copy_serial();
    assert!(b.take_copy_from(&a).unwrap(), "the shapes are carried");
    assert_eq!(b.copy_serial(), made, "no copy or cut was made in the second session");
    assert!(snapshot(&a) == theirs && a.copy_serial() == serial, "the cut waits on where it was made, and nothing has overtaken it");
    assert_eq!(run(&mut b, "edit.paste", json!({}))["created"], 1);
    let pasted = snapshot(&b);
    assert_eq!(top(doc(&a)), [id], "no shape is taken off yet");

    // The system clipboard has taken the copy: the cut ends in its own session, in one step.
    a.clipboard_published(&fragment).unwrap();
    assert!(a.holds_published_copy());
    run(&mut a, "edit.cut", json!({"ids": [id], "page": 1, "keep_clipboard": true}));
    assert!(top(doc(&a)).is_empty() && undo_steps(&a) == theirs.undo_steps + 1);
    assert!(snapshot(&b) == pasted, "and nothing of it reaches the other");
}

/// A window asks the system clipboard only for its word where the session's copy is the one it took. Which copy it took last is known to the session that was in front.
#[test]
fn a_copy_taken_stands_in_for_the_system_clipboard_only_where_the_other_sessions_does() {
    let (mut a, mut b) = (copied("rectangle"), blank_session());
    publish(&mut a);
    assert!(b.take_copy_from(&a).unwrap() && b.holds_published_copy(), "the system clipboard holds this very copy");
    assert_eq!(b.receive_clipboard(ClipboardOffer::Own).unwrap(), Received::Local);
    assert_eq!(b.receive_clipboard(ClipboardOffer::Shapes(&fragment_of(&a))).unwrap(), Received::Local, "found there again, it is pasted a step on");

    // The first session puts something else there, such as text: it is not this copy that a paste finds, though both sessions have it still.
    a.clipboard_handed_over();
    assert!(!b.take_copy_from(&a).unwrap() && !b.holds_published_copy());

    // A copy that never went to the system clipboard.
    publish(&mut b);
    copy_again(&mut a);
    b.take_copy_from(&a).unwrap();
    assert!(!b.holds_published_copy(), "what the system clipboard holds is not known to be this copy");
    assert_eq!(b.receive_clipboard(ClipboardOffer::Unavailable).unwrap(), Received::Local, "with no system clipboard to ask it is pasted");
}

#[test]
fn the_persons_settings_go_over() {
    let dir = Dir::new();
    let costs = dir.write("costs.csv", b"ID,Name\n1,Ann\n2,Bo\n");
    let mut a = blank_session();
    run(&mut a, "data.import", json!({"kind": "csv", "path": costs, "key": ["ID"]}));
    let linked = dir.path("linked.diacraft");
    run(&mut a, "file.save_as", json!({"path": linked}));
    run(&mut a, "comment.author", json!({"name": "Zed Zulu", "initials": "ZZ"}));
    run(&mut a, "theme.apply_to_new_shapes", json!({"on": false}));
    run(&mut a, "language.editing", json!({"languages": ["fr-FR", "de-DE"]}));

    let mut b = blank_session();
    run(&mut b, "file.open", json!({"path": linked}));
    b.set_editing_languages(&["ja-JP".to_owned()]);
    let trusted = |s: &mut Session| run(s, "data.refresh_status", json!({}))["sets"][0]["trusted"].clone();
    assert_eq!(trusted(&mut b), json!(false), "the control: this session picked no file");
    let before = snapshot(&b);
    b.take_person_settings_from(&a);
    assert!(snapshot(&b) == before, "no setting is a change of the drawing");

    assert_eq!(b.comment_author(), ("Zed Zulu".to_owned(), "ZZ".to_owned()));
    assert!(!b.apply_theme_to_new_shapes());
    let tags = |s: &Session| s.editing_languages().iter().map(|tag| tag.as_str().to_owned()).collect::<Vec<_>>();
    assert_eq!(tags(&b), ["fr-FR", "de-DE"]);
    let preferred = || diacraft_doc::lang::preferred_language().map(|tag| tag.as_str().to_owned());
    assert_eq!(preferred(), Some("fr-FR".to_owned()), "a drawing that states no language is read in the preferred one");
    assert_eq!(b.take_editing_change(), Some(vec!["fr-FR".to_owned(), "de-DE".to_owned()]), "a change that is not saved yet is not lost");
    assert_eq!(trusted(&mut b), json!(true), "a yes to a file holds whatever drawing is in front");

    // The preferred language is the program's: another session has set it since, and this one's list is the same as before.
    blank_session().set_editing_languages(&["es-ES".to_owned()]);
    b.take_person_settings_from(&a);
    assert_eq!((tags(&b), preferred()), (vec!["fr-FR".to_owned(), "de-DE".to_owned()], Some("fr-FR".to_owned())));
}

/// A program's yes to a file is good for the folders it was let read and no others, in the session that takes it over too.
#[cfg(unix)]
#[test]
fn a_programs_yes_goes_over_with_the_folders_it_was_kept_to() {
    use diacraft_engine::file_access::{AutomationRoots, confine_automation};

    let dir = Dir::new();
    for folder in ["read", "outside"] {
        std::fs::create_dir(dir.path(folder)).unwrap();
    }
    let costs = dir.write("read/costs.csv", b"ID,Name\n1,Ann\n2,Bo\n");
    let outside = dir.write("outside/costs.csv", b"ID,Name\n1,Ann\n2,Bo\n3,Cy\n");
    let roots = AutomationRoots::new(&[dir.path("read").as_ref()], &[]).unwrap().unwrap();
    let mut a = blank_session();
    confine_automation(Some(&roots), || run(&mut a, "data.import", json!({"kind": "csv", "path": costs, "key": ["ID"]})));
    let linked = dir.path("linked.diacraft");
    run(&mut a, "file.save_as", json!({"path": linked}));
    let mut b = blank_session();
    run(&mut b, "file.open", json!({"path": linked}));
    let refreshed = |s: &mut Session| run(s, "data.refresh", json!({}))["results"][0]["status"].clone();
    assert_eq!(refreshed(&mut b), json!("needs_trust"), "the control: nobody has said yes to it in this session");
    b.take_person_settings_from(&a);
    assert_eq!(refreshed(&mut b), json!("completed"), "the file stands in the program's folder");
    std::fs::remove_file(&costs).unwrap();
    std::os::unix::fs::symlink(&outside, &costs).unwrap();
    assert_eq!(refreshed(&mut b), json!("needs_trust"), "a link leads out of it now, and nobody has said yes to that file");
}
