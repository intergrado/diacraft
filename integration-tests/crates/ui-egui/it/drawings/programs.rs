//! A program names the drawing it means: an open drawing that is not in front is worked on where it is, and what the person looks at stays as it is.
//!
//! Each window here has the drawing 1 in front and the drawing 2 behind it, and a program sends its requests through the control channel.

use std::sync::Arc;
use std::sync::mpsc::Sender;

use diacraft_doc::{ForeignData, RawAttrs, ShapeType};
use diacraft_engine::Session;
use diacraft_engine::draw::text_view;
use diacraft_engine::file_access::AutomationRoots;
use diacraft_testkit::fixtures::landscape_session;
use diacraft_testkit::strategies::junk_values;
use diacraft_ui_egui::commands::ui_commands;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::{ControlRequest, DiacraftApp, Stage};
use serde_json::{Value, json};

use crate::support::{Rest, TempDir, Window, call, run_command, send};

/// What the refusal of a command for the drawing behind says.
const SHOW_IT_FIRST: &str = "This works on the drawing in front: show drawing 2 first (window.showView).";

type Channel = Sender<ControlRequest>;

/// A window with the drawing 1 in front and the drawing 2 behind it, and its control channel. `build` gives the window its options.
fn two_drawings(build: impl FnOnce(DiacraftApp) -> DiacraftApp) -> (Window, Channel) {
    let (tx, rx) = std::sync::mpsc::channel();
    let app = build(DiacraftApp::new(landscape_session(), Some(rx)).with_inline_pictures(bundled_drawer()));
    let mut w = crate::support::window(app, [1100.0, 700.0]);
    w.state_mut().open_behind(landscape_session()).unwrap();
    w.rest();
    assert_eq!(numbers(&w), (1, vec![1, 2]));
    (w, tx)
}

/// The number of the drawing in front, and those of all drawings.
fn numbers(w: &Window) -> (u64, Vec<u64>) {
    let state = w.state().window_state();
    let list = state["drawings"]["list"].as_array().unwrap();
    (state["drawings"]["active"].as_u64().unwrap(), list.iter().map(|drawing| drawing["drawing"].as_u64().unwrap()).collect())
}

/// Runs `command` in the drawing `drawing`, or with no number in the one in front.
fn ask(w: &mut Window, tx: &Channel, drawing: impl Into<Option<u64>>, command: &str, params: Value) -> Result<Value, String> {
    let mut request = json!({"command": command, "params": params});
    if let Some(number) = drawing.into() {
        request["drawing"] = json!(number);
    }
    call(w, tx, "engine.execute", request)
}

fn run(w: &mut Window, tx: &Channel, drawing: impl Into<Option<u64>>, command: &str, params: Value) -> Value {
    ask(w, tx, drawing, command, params).unwrap_or_else(|e| panic!("`{command}` failed: {e}"))
}

/// Drops a rectangle and gives its `ID`.
fn drop_one(w: &mut Window, tx: &Channel, drawing: impl Into<Option<u64>>, x: f64) -> u32 {
    let made = run(w, tx, drawing, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": 3.0}));
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

/// How many shapes and undo steps the drawing `drawing` has.
fn counts(w: &Window, drawing: u64) -> (usize, usize) {
    let session = w.state().session_numbered(drawing).unwrap();
    (shapes(session), session.history().unwrap().undo_len())
}

fn inspect(w: &mut Window, tx: &Channel, drawing: impl Into<Option<u64>>) -> Value {
    let params = drawing.into().map_or_else(|| json!({}), |number| json!({"drawing": number}));
    call(w, tx, "document.inspect", params).unwrap()
}

/// What a person sees of the drawing in front, and what they would lose of it.
fn seen(w: &Window) -> Value {
    let (app, state) = (w.state(), w.state().window_state());
    let history = app.session().history().unwrap();
    json!({
        "page": state["page"], "zoom": state["zoomPercent"], "selection": state["selection"], "tool": state["tool"],
        "views": state["views"], "active": state["drawings"]["active"],
        "notice": app.notice(), "title": app.window_title(), "undo": history.undo_len(), "redo": history.redo_len(), "revision": app.session().revision(),
        "pages": app.session().document().unwrap().pages.len(), "shapes": shapes(app.session()),
    })
}

fn shapes(session: &Session) -> usize {
    session.document().unwrap().pages.iter().map(|page| page.shapes.len()).sum()
}

fn show(w: &mut Window, tx: &Channel, drawing: usize) {
    let view = w.state().window_state()["drawings"]["list"][drawing - 1]["views"][0].clone();
    run(w, tx, None, "window.showView", json!({"view": view}));
    w.rest();
}

#[test]
fn a_request_with_no_drawing_means_the_front_one() {
    let (mut w, tx) = two_drawings(|app| app);
    drop_one(&mut w, &tx, None, 2.0);
    assert_eq!((counts(&w, 1), counts(&w, 2)), ((1, 1), (0, 0)));
    // The number of the drawing in front, and `null`, say the same, for every command.
    drop_one(&mut w, &tx, 1, 4.0);
    call(&mut w, &tx, "engine.execute", json!({"command": "page.add", "drawing": null})).unwrap();
    run(&mut w, &tx, 1, "view.zoom", json!({"percent": 61}));
    assert_eq!(w.state().window_state()["zoomPercent"], 61.0);
    assert_eq!((inspect(&mut w, &tx, 1), inspect(&mut w, &tx, None)["pages"].as_array().unwrap().len()), (inspect(&mut w, &tx, None), 2));
    assert_eq!(call(&mut w, &tx, "document.inspect", json!({"drawing": null})).unwrap(), inspect(&mut w, &tx, None));
    // A new drawing of a program takes the place of the one in front, and no tab more is there.
    run(&mut w, &tx, 1, "file.new", json!({}));
    run(&mut w, &tx, None, "file.new", json!({}));
    assert_eq!((numbers(&w), counts(&w, 1), counts(&w, 2)), ((1, vec![1, 2]), (0, 0), (0, 0)));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn an_edit_of_a_hidden_drawing_leaves_the_front_on_the_screen() {
    let (mut w, tx) = two_drawings(|app| app);
    let shape = drop_one(&mut w, &tx, None, 2.0);
    for cell in ["LockMoveX", "LockMoveY"] {
        run(&mut w, &tx, None, "sheet.set_cell", json!({"id": shape, "page": 1, "cell": cell, "formula": "1"}));
    }
    run_command(&mut w, "view.zoom", json!({"percent": 61}));
    run_command(&mut w, "tool.rectangle", json!({}));
    run_command(&mut w, "edit.select", json!({"ids": [shape]}));
    // The front's own notice: the words of a lock.
    let other = drop_one(&mut w, &tx, None, 6.0);
    run(&mut w, &tx, None, "shape.move_by", json!({"ids": [shape, other], "page": 1, "dx": 0.5, "dy": 0.0}));
    let before = seen(&w);
    assert!(before["notice"].is_string() && before["selection"] == json!([shape]), "the control: {before}");

    let made = drop_one(&mut w, &tx, 2, 5.0);
    assert_eq!(seen(&w), before, "after a drop");
    run(&mut w, &tx, 2, "shape.set_text", json!({"id": made, "page": 1, "text": "Hidden"}));
    run(
        &mut w,
        &tx,
        2,
        "command.batch",
        json!({"commands": [{"command": "page.add"}, {"command": "page.rename", "params": {"id": 1, "name": "First"}}]}),
    );
    run(&mut w, &tx, 2, "edit.undo", json!({}));
    run(&mut w, &tx, 2, "edit.redo", json!({}));
    ask(&mut w, &tx, 2, "shape.delete", json!({"ids": [999], "page": 1})).unwrap_err();
    w.rest();
    assert_eq!(seen(&w), before, "the page, the zoom, the selection, the notice, the title and the undo steps of the drawing in front");

    // The drawing behind has its own undo steps, and its changes are not saved.
    let list = w.state().window_state()["drawings"]["list"].clone();
    assert_eq!((&list[1]["unsaved"], &list[1]["drawing"]), (&json!(true), &json!(2)));
    assert_eq!(inspect(&mut w, &tx, 2)["history"], json!({"undo": 3, "redo": 0}));
    // It is drawn as it is now when it is shown.
    show(&mut w, &tx, 2);
    let page = w.state().session().document().unwrap().pages.get(0).unwrap().name.to_string();
    assert_eq!((page.as_str(), shapes(w.state().session())), ("First", 1));
    assert_eq!(w.state().window_title().chars().next(), Some('*'), "{}", w.state().window_title());
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn an_unknown_number_changes_nothing() {
    let (mut w, tx) = two_drawings(|app| app);
    drop_one(&mut w, &tx, None, 2.0);
    let (before, behind) = (seen(&w), inspect(&mut w, &tx, 2));
    for drawing in junk_values().into_iter().chain([json!(3), json!(1.5), json!("1"), json!({"drawing": 1})]) {
        if drawing.is_null() || drawing == json!(1) {
            continue;
        }
        let shown: String = drawing.to_string().chars().take(40).collect();
        let requests = [
            ("engine.execute", json!({"command": "page.add", "params": {}, "drawing": drawing})),
            ("engine.execute", json!({"command": "file.new", "drawing": drawing})),
            ("document.inspect", json!({"drawing": drawing})),
        ];
        for (method, params) in requests {
            let error = call(&mut w, &tx, method, params).unwrap_err();
            let words = if drawing.is_u64() {
                format!("No drawing {drawing} is open: the window's state lists them under drawings, which are 1, 2 now.")
            } else {
                "`drawing` must be a whole number: a number the window's state lists under drawings".to_owned()
            };
            assert_eq!(error, words, "{method} {shown}");
        }
    }
    assert_eq!((seen(&w), inspect(&mut w, &tx, 2)), (before, behind));
    assert_eq!(w.state().ui_panics(), 0);
}

/// Every command of the window works on what is on the screen, and `file.new` and `file.open` on the drawing in front: none reaches a drawing behind it, whatever their parameters.
#[test]
fn each_refused_command_says_what_to_do() {
    let (mut w, tx) = two_drawings(|app| app);
    let (before, behind) = (seen(&w), inspect(&mut w, &tx, 2));
    // The command that closes a drawing names it in its own parameters.
    let ids: Vec<&str> = ui_commands().map(|command| command.id).filter(|id| *id != "window.closeDrawing").chain(["file.new", "file.open"]).collect();
    assert!(["window.showView", "app.about", "print.start", "tool.rectangle", "view.zoomIn"].iter().all(|id| ids.contains(id)));
    let asked: Vec<_> =
        ids.iter().map(|id| (*id, send(&tx, "engine.execute", json!({"command": id, "drawing": 2, "params": {"junk": 1}})))).collect();
    // The window answers 64 requests in a frame.
    for _ in 0..=ids.len() / 64 {
        w.step();
    }
    for (id, answer) in asked {
        let error = answer.try_recv().unwrap_or_else(|_| panic!("`{id}` was not answered")).unwrap_err();
        assert_eq!(error, format!("command `{id}` is not available right now: {SHOW_IT_FIRST}"));
    }
    assert_eq!((seen(&w), inspect(&mut w, &tx, 2)), (before, behind));
    // What the words say works, and the drawing's own View settings are no command of the window.
    run(&mut w, &tx, 2, "window.settings.set", json!({"grid": false}));
    show(&mut w, &tx, 2);
    assert_eq!((numbers(&w).0, w.state().window_state()["grid"].clone()), (2, json!(false)));
    run(&mut w, &tx, 2, "view.zoomIn", json!({}));
}

#[test]
fn a_key_that_no_request_takes_is_refused_as_before() {
    let (mut w, tx) = two_drawings(|app| app);
    for (method, params, words) in [
        ("engine.execute", json!({"command": "page.add", "drawings": 2}), "unknown key `drawings`; `engine.execute` takes: command, params, drawing"),
        ("document.inspect", json!({"x": 1}), "unknown parameter `x`; the command takes: language"),
        ("document.inspect", json!({"x": [1, 2], "drawing": 2}), "unknown parameter `x`; the command takes: language"),
        ("document.inspect", json!({"x": 1, "drawing": 1}), "unknown parameter `x`; the command takes: language"),
        ("ui.inspect", json!({"drawing": 2}), "unknown key `drawing`; `ui.inspect` takes no parameters"),
        ("engine.commands", json!({"drawing": 2}), "unknown key `drawing`; `engine.commands` takes no parameters"),
    ] {
        let error = call(&mut w, &tx, method, params.clone()).unwrap_err();
        assert!(error.contains(words), "{method} {params}: {error}");
    }
    // The number stands beside the command's parameters and never in them.
    let error = ask(&mut w, &tx, None, "page.add", json!({"drawing": 2})).unwrap_err();
    assert!(error.contains("unknown parameter `drawing`"), "{error}");
}

/// The newest copy of the window is pasted, whichever drawing it was made in, with no system clipboard.
#[test]
fn a_copy_goes_from_one_drawing_to_another() {
    let (mut w, tx) = two_drawings(|app| app);
    w.state_mut().open_behind(landscape_session()).unwrap();
    let words = |w: &Window, drawing: u64| -> Vec<String> {
        let doc = w.state().session_numbered(drawing).unwrap().document().unwrap();
        doc.page(1).unwrap().shapes.iter().map(|shape| text_view(doc, 1, shape.id).unwrap().chars).collect()
    };
    let named = |w: &mut Window, tx: &Channel, drawing: u64, text: &str| {
        let id = drop_one(w, tx, drawing, 3.0);
        run(w, tx, drawing, "shape.set_text", json!({"id": id, "page": 1, "text": text}));
        run(w, tx, drawing, "edit.copy", json!({"ids": [id], "page": 1}));
    };
    let empty = ask(&mut w, &tx, 2, "edit.paste", json!({})).unwrap_err();
    assert!(empty.contains("the clipboard is empty"), "{empty}");

    named(&mut w, &tx, 2, "from behind");
    assert_eq!(w.state().command_enabled("edit.paste"), Ok(()), "the person can paste it in front");
    run(&mut w, &tx, None, "edit.paste", json!({}));
    assert_eq!(words(&w, 1), ["from behind"]);
    named(&mut w, &tx, 1, "from the front");
    run(&mut w, &tx, 2, "edit.paste", json!({}));
    assert_eq!(words(&w, 2), ["from behind", "from the front"], "the newest, and not the drawing's own");
    named(&mut w, &tx, 2, "behind again");
    run(&mut w, &tx, 3, "command.batch", json!({"commands": [{"command": "edit.paste"}]}));
    assert_eq!(words(&w, 3), ["behind again"], "from one drawing behind to another, in a batch");
    assert_eq!(numbers(&w), (1, vec![1, 2, 3]));
}

/// A copy that only its own drawing can hold is not pasted elsewhere, and an older one does not stand in for it.
#[test]
fn a_copy_that_cannot_leave_its_drawing_is_refused_in_words() {
    let (mut w, tx) = two_drawings(|app| app);
    let mut held = landscape_session();
    let id = held.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0})).unwrap()["id"].clone();
    held.edit("an embedded object", |doc| {
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let shape = Arc::make_mut(page.shapes.get_mut(0).unwrap());
        let attrs = RawAttrs::from_pairs([("ForeignType", "Object")]);
        shape.kind = ShapeType::Foreign;
        shape.foreign = Some(Arc::new(ForeignData { attrs, rel_id: Some(Arc::from("rId7")), ..ForeignData::default() }));
        Ok(())
    })
    .unwrap();
    w.state_mut().open_behind(held).unwrap();
    let older = drop_one(&mut w, &tx, None, 2.0);
    run(&mut w, &tx, None, "edit.copy", json!({"ids": [older], "page": 1}));
    run(&mut w, &tx, 3, "edit.copy", json!({"ids": [id], "page": 1}));
    for drawing in [1, 2] {
        let before = counts(&w, drawing);
        let error = ask(&mut w, &tx, drawing, "edit.paste", json!({})).unwrap_err();
        assert!(error.contains("embedded object"), "{drawing}: {error}");
        assert_eq!(counts(&w, drawing), before, "{drawing}");
    }
    run(&mut w, &tx, 2, "page.add", json!({}));
    assert_eq!(w.state().notice(), None);
}

#[test]
fn a_panic_in_a_hidden_drawing_is_answered_and_the_front_stays() {
    let (mut w, tx) = two_drawings(|app| {
        app.with_probe(|stage| {
            if stage == Stage::Behind("page.add") {
                panic!("boom behind");
            }
        })
    });
    drop_one(&mut w, &tx, None, 2.0);
    let (mut before, behind) = (seen(&w), inspect(&mut w, &tx, 2));
    let error = ask(&mut w, &tx, 2, "page.add", json!({})).unwrap_err();
    assert!(error.contains("internal error in the control channel: boom behind"), "{error}");
    let now = seen(&w);
    assert!(now["notice"].as_str().is_some_and(|notice| notice.contains("boom behind")), "the person is told of a bug: {now}");
    before["notice"] = now["notice"].clone();
    assert_eq!((now, w.state().ui_panics()), (before, 1));
    // Both drawings are where they were, and the next requests are served.
    assert_eq!((numbers(&w), inspect(&mut w, &tx, 2)), ((1, vec![1, 2]), behind));
    drop_one(&mut w, &tx, 2, 4.0);
    drop_one(&mut w, &tx, None, 4.0);
    assert_eq!((counts(&w, 1), counts(&w, 2)), ((2, 2), (1, 1)));
}

#[test]
fn the_granted_folders_hold_for_a_hidden_drawing() {
    let dir = TempDir::new("programs-roots");
    for folder in ["write", "outside"] {
        std::fs::create_dir_all(dir.file(folder)).unwrap();
    }
    let roots = AutomationRoots::new(&[], &[dir.file("write").as_path()]).unwrap();
    let (mut w, tx) = two_drawings(|app| app.with_automation_roots(roots));
    drop_one(&mut w, &tx, 2, 3.0);
    let front = w.state().window_title();
    let refused = dir.file("outside").join("plan.vsdx");
    let error = ask(&mut w, &tx, 2, "file.save_as", json!({"path": refused})).unwrap_err();
    assert!(error.contains("--automation-write-root") && !refused.exists(), "{error}");
    let granted = dir.file("write").join("plan.vsdx");
    run(&mut w, &tx, 2, "file.save_as", json!({"path": granted}));
    assert!(granted.exists());
    let list = w.state().window_state()["drawings"]["list"].clone();
    assert_eq!((&list[1]["title"], &list[1]["unsaved"]), (&json!("plan.vsdx"), &json!(false)), "the file is the hidden drawing's");
    assert_eq!((w.state().window_title(), w.state().notice()), (front, None), "and the one in front has its own name");
    let error = ask(&mut w, &tx, 2, "insert.picture", json!({"path": refused.with_extension("png")})).unwrap_err();
    assert!(error.contains("--automation-read-root"), "{error}");
}

/// The person's settings are one for the window: a drawing behind has them as they are now, and a change made there is there in front.
#[test]
fn the_persons_settings_go_to_a_hidden_drawing_and_come_back() {
    let (mut w, tx) = two_drawings(|app| app);
    let author = |w: &mut Window, tx: &Channel, drawing: Option<u64>| run(w, tx, drawing, "comment.author", json!({}))["name"].clone();
    run(&mut w, &tx, None, "comment.author", json!({"name": "Ann Front"}));
    run(&mut w, &tx, 2, "comment.add", json!({"text": "A word", "page": 1}));
    let comments = run(&mut w, &tx, 2, "comment.list", json!({}));
    assert!(comments.to_string().contains("Ann Front"), "{comments}");
    run(&mut w, &tx, 2, "comment.author", json!({"name": "Bo Behind"}));
    run(&mut w, &tx, 2, "theme.apply_to_new_shapes", json!({"on": false}));
    assert_eq!(author(&mut w, &tx, None), "Bo Behind");
    assert!(!w.state().session().apply_theme_to_new_shapes());
    show(&mut w, &tx, 2);
    assert_eq!(author(&mut w, &tx, None), "Bo Behind");
}
