//! Save As, Save and Export of BPMN files: the commands, the file they write, and what the session is told. The elements of
//! the drawing are made by the test, in the place of the reading of the drawing (`write::seams`): every shape of a page is a Task named by its text, and the texts `note`, `hidden` and
//! `unsaid` stand for what a reading leaves out.

use std::sync::Arc;

use diacraft_bpmn::model::Kind;
use diacraft_bpmn::write::model::{
    Artifact, Bounds, Collaboration, Common, Data, DataFlow, DataKind, Diagram, Direction, Edge, File, Gateway, Key, Lane, LaneSet, Look,
    MessageFlow, Node, NodeKind, Page, Participant, Plane, Position, Process, Repeats, Scope, Sequence, Shape, SubProcess, Task, Text, Trigger, Work,
};
use diacraft_doc::{Document, PartRole, ShapeType, TextPart};
use diacraft_engine::bpmnfile::write::seams::with_elements;
use diacraft_engine::bpmnfile::written::Class;
use diacraft_engine::file::OpenFile;
use diacraft_engine::{EngineError, Session};
use diacraft_testkit::package::{PageSpec, Pkg, VsdxBuilder, shape};
use serde_json::{Value, json};

use crate::support::native_common::{Dir, pinned};
use crate::{blank_session, run};

/// The words of the refusal of a drawing without an element.
const NO_ELEMENT: &str = "this drawing holds no BPMN shape";

// ------------------------------------------------------------------------------------------------------------------------------------------------ the elements of a drawing

fn text(value: &str) -> Text {
    Text::from(value)
}

fn common(key: Key, name: &str) -> Common {
    Common { key, name: text(name), documentation: text(""), categories: Vec::new(), rows: Vec::new(), settings: Arc::default() }
}

fn node(key: Key, name: &str, kind: NodeKind) -> Node {
    Node { common: common(key, name), kind, roles: Vec::new(), default: None, inputs: Vec::new(), outputs: Vec::new() }
}

fn activity(work: Work) -> NodeKind {
    NodeKind::Activity { work, repeats: Repeats::No, is_compensation: false }
}

fn task_node(key: Key, name: &str) -> Node {
    node(key, name, activity(Work::Task { task: Task::Plain, script: text("") }))
}

fn process(key: Key, name: &str, content: Scope) -> Process {
    Process { common: common(key, name), is_public: None, content, page_rows: Vec::new() }
}

fn bounds_shape(of: Key, at: usize) -> Shape {
    let x = 100.0 * f64::from(u32::try_from(at).unwrap() + 1);
    let bounds = Bounds { x, y: 100.0, width: 80.0, height: 60.0 };
    Shape { of, bounds, is_horizontal: None, is_expanded: None, has_marker: None, label: None, look: Look::default() }
}

fn edge(key: Key, at: usize) -> Edge {
    let y = 300.0 + 20.0 * f64::from(u32::try_from(at).unwrap());
    Edge {
        key,
        names_element: true,
        points: vec![(100.0, y), (300.0, y)],
        from: None,
        to: None,
        is_initiating: None,
        name: text(""),
        label: None,
        look: Look::default(),
    }
}

/// A page of the file of the ID `page`, with `shapes` and `edges` drawn on it.
fn drawn_page(page: u32, name: &str, plane: Plane, processes: Vec<Process>, shapes: &[Key], edges: &[Key]) -> Page {
    let diagram = Diagram {
        name: text(name),
        documentation: text(""),
        resolution: 96.0,
        page: Bounds { x: 0.0, y: 0.0, width: 816.0, height: 1056.0 },
        shapes: shapes.iter().enumerate().map(|(at, key)| bounds_shape(*key, at)).collect(),
        edges: edges.iter().enumerate().map(|(at, key)| edge(*key, at)).collect(),
    };
    Page { page, plane, collaboration: None, processes, diagram, settings: Arc::default() }
}

fn file_of(pages: Vec<Page>) -> File {
    File {
        name: text(""),
        version: text("0.3.1"),
        namespace: None,
        kept: Vec::new(),
        resources: Vec::new(),
        messages: Vec::new(),
        pages,
        settings: Arc::default(),
        roots: Vec::new(),
    }
}

fn shown_text(shape: &diacraft_doc::Shape) -> String {
    let parts = shape.text.as_ref().map(|text| text.parts.as_slice()).unwrap_or_default();
    parts.iter().filter_map(|part| if let TextPart::Chars(chars) = part { Some(chars.as_ref()) } else { None }).collect()
}

/// The stand-in of the reading of the drawing's elements.
pub(crate) fn tasks(doc: &Document, asked: &[u32], told: &mut diacraft_engine::bpmnfile::written::Told) -> File {
    let mut pages = Vec::new();
    for page in asked.iter().filter_map(|id| doc.page(*id)) {
        let mut nodes = Vec::new();
        for shape in page.shapes.iter().filter(|shape| !shape.del && shape.kind != ShapeType::Guide) {
            let words = shown_text(shape);
            match words.as_str() {
                "note" => told.add(Class::ShapesLeftOut, &words),
                "hidden" => told.add(Class::HiddenLeftOut, &words),
                "unsaid" => {}
                words => nodes.push(task_node(Key::Shape { page: page.id, shape: shape.id }, words)),
            }
        }
        if nodes.is_empty() {
            told.add(Class::PagesLeftOut, &page.name);
            continue;
        }
        let keys: Vec<Key> = nodes.iter().map(|node| node.common.key).collect();
        let content = Scope { nodes, ..Scope::default() };
        pages.push(drawn_page(page.id, &page.name, Plane::Process, vec![process(Key::PageProcess(page.id), &page.name, content)], &keys, &[]));
    }
    file_of(pages)
}

pub(crate) fn standing<T>(run: impl FnOnce() -> T) -> T {
    with_elements(tasks, run)
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the drawings

/// Draws a rectangle of the text `words` on the page `page`, its left side at `x` in, → its `ID`.
pub(crate) fn rectangle(s: &mut Session, page: u32, x: f64, words: &str) -> u32 {
    let made = run(s, "shape.draw", json!({"page": page, "tool": "rectangle", "points": [[x, 1.0], [x + 1.0, 1.5]]}));
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    if !words.is_empty() {
        run(s, "shape.set_text", json!({"page": page, "id": id, "text": words}));
    }
    id
}

fn first_page(s: &Session) -> u32 {
    s.document().unwrap().first_foreground_page().unwrap().id
}

fn add_page(s: &mut Session, name: &str) -> u32 {
    u32::try_from(run(s, "page.add", json!({ "name": name }))["id"].as_u64().unwrap()).unwrap()
}

/// A session with the clock pinned and a task called "Pay" on its page.
pub(crate) fn session() -> Session {
    diacraft_engine::measure::use_bundled_fonts();
    let mut s = blank_session();
    s.pin_clock(Some(crate::support::native_common::PINNED));
    rectangle(&mut s, 1, 1.0, "Pay");
    s
}

fn undo_steps(s: &Session) -> usize {
    s.history().unwrap().undo_len()
}

fn refused(s: &mut Session, command: &str, params: Value) -> String {
    s.execute(command, &params).unwrap_err().to_string()
}

fn classes(answer: &Value) -> Vec<(String, u64)> {
    let notes = answer["written"]["notes"].as_array().unwrap();
    notes.iter().map(|note| (note["class"].as_str().unwrap().to_owned(), note["count"].as_u64().unwrap())).collect()
}

fn class(name: &str, count: u64) -> (String, u64) {
    (name.to_owned(), count)
}

/// The names of the nodes of each page of the model `bytes`.
fn read_names(bytes: &[u8]) -> Vec<Vec<String>> {
    let read = diacraft_bpmn::read(bytes, 1 << 30).unwrap();
    read.pages.iter().map(|page| page.nodes.iter().map(|node| node.label.name.to_string()).collect()).collect()
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the tests

/// A blank drawing and one of plain shapes hold no element, so that they are refused and nothing is written.
#[test]
fn a_drawing_without_a_bpmn_shape_is_refused_and_no_file_is_written() {
    let dir = Dir::new();
    for mut s in [blank_session(), session()] {
        for command in ["file.save_as", "file.export", "file.check_compatibility"] {
            let words = refused(&mut s, command, json!({"path": dir.path("a.bpmn")}));
            assert!(words.contains(NO_ELEMENT), "{command}: {words}");
        }
        assert!(s.path().is_none());
    }
    assert!(dir.files().is_empty());
}

#[test]
fn save_as_writes_every_page_and_the_file_is_the_drawings_own() {
    let dir = Dir::new();
    let mut s = session();
    let second = add_page(&mut s, "Second");
    rectangle(&mut s, second, 2.0, "Ship");
    let path = dir.path("plan.Bpmn");
    let saved = standing(|| run(&mut s, "file.save_as", json!({"path": path})));
    assert_eq!((&saved["format"], &saved["variant"], &saved["kind"]), (&json!("bpmn"), &json!("bpmn"), &json!("drawing")));
    assert_eq!(saved["pages"], json!([{"id": first_page(&s), "name": "Page-1"}, {"id": second, "name": "Second"}]));
    assert_eq!((&saved["elements"], &saved["flows"], &saved["dirty"]), (&json!(2), &json!(0), &json!(false)));
    assert_eq!((&saved["written"]["name"], &saved["written"]["pages"]), (&json!("plan.Bpmn"), &json!(2)));
    assert_eq!(classes(&saved), []);
    let file = dir.read("plan.Bpmn");
    assert_eq!(saved["bytes"], json!(file.len()));
    assert_eq!(read_names(&file), [["Pay"], ["Ship"]]);
    let status = run(&mut s, "file.status", json!({}));
    assert_eq!(status, json!({"dirty": false, "has_file": true, "format": "bpmn", "variant": "bpmn", "kind": "drawing"}));
    assert_eq!(s.source().unwrap().bytes(), b"", "no byte of the file is kept");

    // A Save writes it again, whole, from the drawing.
    rectangle(&mut s, second, 4.0, "Bill");
    assert!(s.is_dirty());
    let again = standing(|| run(&mut s, "file.save", json!({})));
    assert_eq!(again["elements"], json!(3));
    assert_eq!(read_names(&dir.read("plan.Bpmn")), [vec!["Pay"], vec!["Ship", "Bill"]]);
    assert!(!s.is_dirty());
    assert_eq!(dir.files(), ["plan.Bpmn"], "nothing is left beside it");
}

#[test]
fn a_save_of_a_bpmn_file_refuses_a_choice_of_pages() {
    let dir = Dir::new();
    let mut s = session();
    for params in [json!({"page": 1}), json!({"pages": "all"}), json!({"pages": [1]})] {
        let mut params = params;
        params["path"] = json!(dir.path("a.bpmn"));
        let words = standing(|| refused(&mut s, "file.save_as", params.clone()));
        assert!(words.contains("a BPMN save holds every page: file.export writes the pages you choose"), "{params}: {words}");
    }
    let words = refused(&mut s, "file.save_as", json!({"path": dir.path("a.vsdx"), "pages": "all"}));
    assert!(words.contains("`pages` is for file.export"), "{words}");
    assert!(dir.files().is_empty());
}

#[test]
fn a_stencil_is_not_saved_as_a_process_model() {
    let dir = Dir::new();
    let mut s = session();
    run(&mut s, "file.save_as", json!({"path": dir.path("s.diacraft-stencil")}));
    assert!(!s.save_as_allows("bpmn"));
    for command in ["file.save_as", "file.export"] {
        let words = standing(|| refused(&mut s, command, json!({"path": dir.path("a.bpmn")})));
        assert!(words.contains("a stencil is not saved as a process model"), "{command}: {words}");
    }
    assert_eq!(dir.files(), ["s.diacraft-stencil"]);
}

/// A `.vsdm` of one rectangle with a VBA project beside it.
fn vsdm_with_vba() -> Vec<u8> {
    let cells = r#"<Cell N="PinX" V="2"/><Cell N="PinY" V="2"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="1"/><Cell N="LocPinY" V="0.5"/>"#;
    let project = "/visio/vbaProject.bin"; // brand-ok: a part name the format defines
    let document = "/visio/document.xml"; // brand-ok: a part name the format defines
    let relation = "http://schemas.microsoft.com/office/2006/relationships/vbaProject";
    VsdxBuilder::new()
        .document_type(diacraft_vsdx::Variant::from_extension("vsdm").unwrap().content_type())
        .page(PageSpec::new(1, "Page-1").sheet(r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/>"#).shapes(&shape(1, cells)))
        .with(Pkg::new().default_type("bin", "application/vnd.ms-office.vbaProject").part_without_override(project, b"not code, never run").rel(
            document,
            "rId50",
            relation,
            "vbaProject.bin",
        ))
        .build()
}

fn holds_macros(s: &Session) -> bool {
    s.document().is_some_and(|doc| doc.parts.iter().any(|part| part.role == PartRole::MacroProject))
}

#[test]
fn a_macro_project_is_left_out_only_when_asked_and_an_export_says_so() {
    let dir = Dir::new();
    let mut s = pinned();
    run(&mut s, "file.open", json!({"path": dir.write("m.vsdm", &vsdm_with_vba())}));
    assert!(holds_macros(&s));
    let words = standing(|| s.execute("file.save_as", &json!({"path": dir.path("a.bpmn")})));
    assert!(matches!(&words, Err(EngineError::MacrosNotAllowed { .. })), "{words:?}");
    assert_eq!(dir.files(), ["m.vsdm"]);

    let (steps, dirty) = (undo_steps(&s), s.is_dirty());
    let copy = standing(|| run(&mut s, "file.export", json!({"path": dir.path("copy.bpmn")})));
    assert_eq!(classes(&copy), [class("bpmn_write_macros_left_out", 1)]);
    assert_eq!((undo_steps(&s), s.is_dirty()), (steps, dirty));
    assert_eq!(s.path().unwrap().file_name().unwrap(), "m.vsdm", "a copy gives the drawing no file");

    let saved = standing(|| run(&mut s, "file.save_as", json!({"path": dir.path("a.bpmn"), "drop_macros": true})));
    assert_eq!(saved["macros_dropped"], json!(1));
    assert_eq!(classes(&saved), [], "the choice was the caller's");
    rectangle(&mut s, 1, 4.0, "Ship");
    let again = standing(|| run(&mut s, "file.save", json!({})));
    assert_eq!(again["macros_dropped"], json!(1), "a Save leaves it out as the Save As did");
    assert!(holds_macros(&s), "the drawing keeps it");
}

/// The refusals are with the next test; here the order of the tabs and what an export leaves as it was.
#[test]
fn an_export_writes_the_pages_chosen_in_the_order_of_the_tabs_as_a_copy() {
    let dir = Dir::new();
    let mut s = session();
    let first = first_page(&s);
    let second = add_page(&mut s, "Second");
    rectangle(&mut s, second, 2.0, "Ship");
    let third = add_page(&mut s, "Third");
    rectangle(&mut s, third, 2.0, "Bill");
    let (steps, dirty) = (undo_steps(&s), s.is_dirty());
    let done = standing(|| run(&mut s, "file.export", json!({"path": dir.path("a.bpmn"), "pages": [third, first]})));
    assert_eq!(done["pages"], json!([{"id": first, "name": "Page-1"}, {"id": third, "name": "Third"}]));
    assert_eq!((&done["format"], &done["variant"], &done["elements"]), (&json!("bpmn"), &json!("bpmn"), &json!(2)));
    assert_eq!(read_names(&dir.read("a.bpmn")), [["Pay"], ["Bill"]]);
    let one = standing(|| run(&mut s, "file.export", json!({"path": dir.path("b.bpmn"), "page": second})));
    assert_eq!(one["pages"], json!([{"id": second, "name": "Second"}]));
    assert_eq!((undo_steps(&s), s.is_dirty(), s.path().is_none()), (steps, dirty, true));
}

#[test]
fn an_export_refuses_what_it_cannot_write_and_writes_no_file() {
    let dir = Dir::new();
    let mut s = session();
    let first = first_page(&s);
    let back = add_page(&mut s, "Back");
    run(&mut s, "page.type", json!({"page": back, "type": "background"}));
    let cases = [
        (json!({"page": first, "pages": "all"}), "`page` and `pages` cannot be given together"),
        (json!({"page": 99}), "no page has id 99"),
        (json!({"pages": [first, 99]}), "no page has id 99"),
        (json!({"pages": [back]}), "is a background page"),
        (json!({"dpi": 96}), "`dpi` is not for a BPMN file"),
        (json!({"text": "outlines"}), "`text` is not for a BPMN file"),
        (json!({"transparent": true}), "`transparent` is not for a BPMN file"),
        (json!({"compressed": true}), "`compressed` is not for a BPMN file"),
        (json!({"title": "Plan"}), "`title` is not for a BPMN file"),
    ];
    for (mut params, words) in cases {
        params["path"] = json!(dir.path("a.bpmn"));
        let said = standing(|| refused(&mut s, "file.export", params.clone()));
        assert!(said.contains(words), "{params}: {said}");
    }
    assert!(dir.files().is_empty());

    // The drawing's own file is never written by an export.
    standing(|| run(&mut s, "file.save_as", json!({"path": dir.path("own.bpmn")})));
    let written = dir.read("own.bpmn");
    let said = standing(|| refused(&mut s, "file.export", json!({"path": dir.path("own.bpmn")})));
    assert!(said.contains("the drawing's own file"), "{said}");
    assert_eq!(dir.read("own.bpmn"), written);
}

#[test]
fn a_file_changed_on_the_disk_is_replaced_only_with_force() {
    let dir = Dir::new();
    let mut s = session();
    let path = dir.path("a.bpmn");
    standing(|| run(&mut s, "file.save_as", json!({"path": path})));
    dir.write("a.bpmn", b"something else wrote this");
    rectangle(&mut s, 1, 4.0, "Ship");
    let refusal = standing(|| s.execute("file.save", &json!({})));
    assert!(matches!(&refusal, Err(EngineError::ChangedOnDisk { .. })), "{refusal:?}");
    assert_eq!(dir.read("a.bpmn"), b"something else wrote this");
    standing(|| run(&mut s, "file.save", json!({"force": true})));
    assert_eq!(read_names(&dir.read("a.bpmn")), [["Pay", "Ship"]]);
}

/// Where the folder cannot be written (not for the superuser, who can write anywhere).
#[cfg(unix)]
#[test]
fn a_write_that_fails_leaves_the_old_file() {
    use std::os::unix::fs::PermissionsExt;
    let dir = Dir::new();
    let mut s = session();
    let locked = dir.path("locked");
    std::fs::create_dir(&locked).unwrap();
    let target = format!("{locked}/x.bpmn");
    std::fs::write(&target, b"as it was").unwrap();
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o555)).unwrap();
    if std::fs::write(format!("{locked}/probe"), b"x").is_err() {
        for command in ["file.save_as", "file.export"] {
            let failed = standing(|| s.execute(command, &json!({"path": target})));
            assert!(matches!(&failed, Err(EngineError::Failed { .. })), "{command}: {failed:?}");
            assert_eq!(std::fs::read(&target).unwrap(), b"as it was", "{command}");
            assert_eq!(std::fs::read_dir(&locked).unwrap().count(), 1, "no temporary file");
            assert!(s.path().is_none() && s.is_dirty());
        }
    }
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// A save in three calls: the file is made and written on another thread, and the session is told of it as the command tells it.
#[test]
fn a_save_made_on_another_thread_is_the_file_and_the_answer_of_the_command() {
    let beside = |s: &mut Session, command: &str, params: &Value| {
        let job = s.begin_save(command, params).unwrap();
        let work = || {
            let mut made = job.make().unwrap();
            made.write().unwrap();
            made
        };
        let made = std::thread::scope(|scope| scope.spawn(|| standing(work)).join().unwrap());
        s.finish_save(made).unwrap()
    };
    let (one, two) = (Dir::new(), Dir::new());
    let (mut today, mut apart) = (session(), session());
    for (words, command, lacks_drawn) in [("Ship", "file.save_as", false), ("note", "file.save", true)] {
        for s in [&mut today, &mut apart] {
            rectangle(s, 1, 3.0, words);
        }
        let params = |dir: &Dir| match command {
            "file.save_as" => json!({"path": dir.path("a.bpmn"), "simulation": false}),
            _ => json!({}),
        };
        let answer = standing(|| run(&mut today, command, params(&one)));
        assert_eq!(answer["dirty"], json!(lacks_drawn), "{command}: {answer}");
        assert_eq!(beside(&mut apart, command, &params(&two)), answer, "{command}");
        assert_eq!(one.read("a.bpmn"), two.read("a.bpmn"), "{command}");
        assert_eq!((today.is_dirty(), apart.is_dirty()), (lacks_drawn, lacks_drawn), "{command}");
        assert_eq!(today.source().and_then(OpenFile::bpmn), apart.source().and_then(OpenFile::bpmn), "{command}");
        assert_eq!(today.document(), apart.document(), "{command}");
    }

    // A macro project is refused before anything is made.
    let mut s = pinned();
    run(&mut s, "file.open", json!({"path": one.write("m.vsdm", &vsdm_with_vba())}));
    let refused = s.begin_save("file.save_as", &json!({"path": one.path("m.bpmn")})).err();
    assert!(matches!(refused, Some(EngineError::MacrosNotAllowed { .. })), "{refused:?}");
}

/// The drawing stays unsaved while its file lacks something a person drew.
#[test]
fn the_drawing_stays_unsaved_while_its_file_lacks_something_drawn() {
    let dir = Dir::new();
    let mut s = session();
    let first = first_page(&s);
    let note = rectangle(&mut s, first, 3.0, "note");
    let hidden = rectangle(&mut s, first, 5.0, "hidden");
    let second = add_page(&mut s, "Second");
    rectangle(&mut s, second, 1.0, "note");
    let saved = standing(|| run(&mut s, "file.save_as", json!({"path": dir.path("a.bpmn")})));
    assert_eq!(
        classes(&saved),
        [class("bpmn_write_pages_left_out", 1), class("bpmn_write_shapes_left_out", 2), class("bpmn_write_hidden_left_out", 1)]
    );
    assert_eq!(saved["dirty"], json!(true));
    assert!(s.is_dirty());
    assert_eq!(run(&mut s, "file.status", json!({}))["dirty"], json!(true));

    // With what was left out gone, a Save clears the mark.
    run(&mut s, "shape.delete", json!({"ids": [note, hidden]}));
    run(&mut s, "page.delete", json!({"id": second}));
    let clean = standing(|| run(&mut s, "file.save", json!({})));
    assert_eq!((classes(&clean), &clean["dirty"]), (Vec::new(), &json!(false)));
    assert!(!s.is_dirty());
    // A blank page is named and lacks nothing.
    add_page(&mut s, "Blank");
    let blank = standing(|| run(&mut s, "file.save", json!({})));
    assert_eq!(classes(&blank), [class("bpmn_write_pages_left_out", 1)]);
    assert_eq!(blank["dirty"], json!(false));
    assert!(!s.is_dirty());
}

/// A page that is left out lacks something drawn when it holds a shape, whatever the reading says of the shape.
#[test]
fn a_page_left_out_that_holds_a_shape_keeps_the_drawing_unsaved() {
    let dir = Dir::new();
    let mut s = session();
    let second = add_page(&mut s, "Second");
    rectangle(&mut s, second, 1.0, "unsaid");
    let saved = standing(|| run(&mut s, "file.save_as", json!({"path": dir.path("a.bpmn")})));
    assert_eq!(classes(&saved), [class("bpmn_write_pages_left_out", 1)]);
    assert_eq!(saved["dirty"], json!(true));
    assert!(s.is_dirty());
}

#[test]
fn the_question_before_a_save_names_the_writer_and_what_is_not_held() {
    let dir = Dir::new();
    let mut s = session();
    rectangle(&mut s, 1, 3.0, "note");
    let before = (undo_steps(&s), s.is_dirty());
    let answer = standing(|| run(&mut s, "file.check_compatibility", json!({"path": dir.path("a.bpmn")})));
    assert_eq!((&answer["writer"], &answer["format"], &answer["variant"]), (&json!("bpmn_model"), &json!("bpmn"), &json!("bpmn")));
    assert_eq!(classes(&answer), [class("bpmn_write_shapes_left_out", 1)]);
    assert!(dir.files().is_empty());
    assert_eq!((undo_steps(&s), s.is_dirty()), before);
    assert!(s.path().is_none());
}

/// What the file read back holds is counted against what was written, for every kind of thing a file can hold.
#[test]
fn everything_the_file_holds_is_read_back_and_counted() {
    let dir = Dir::new();
    let mut s = drawing_of_everything();
    let saved = with_elements(everything, || run(&mut s, "file.save_as", json!({"path": dir.path("all.bpmn")})));
    assert_eq!((&saved["elements"], &saved["flows"]), (&json!(12), &json!(5)));
    let read = diacraft_bpmn::read(&dir.read("all.bpmn"), 1 << 30).unwrap();
    assert!(read.pages.iter().flat_map(|page| &page.nodes).any(|node| matches!(node.kind, Kind::Store)));
}

/// The drawing of [`everything`], for a diagram shows what the drawing has the shape of: eleven shapes and four lines on the first page, and one shape on the page of the
/// sub-process.
fn drawing_of_everything() -> Session {
    let mut s = session();
    let mut drawn = vec![1];
    drawn.extend((1..11).map(|at| rectangle(&mut s, 1, f64::from(at), "")));
    for y in [3.0, 4.0, 5.0, 6.0] {
        let line = run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1.0, y], [3.0, y]]}));
        drawn.push(u32::try_from(line["id"].as_u64().unwrap()).unwrap());
    }
    let second = add_page(&mut s, "Check");
    let inside = rectangle(&mut s, second, 1.0, "");
    assert_eq!((drawn, second, inside), ((1..=15).collect(), 2, 1), "the ids that the file names");
    s
}

/// A file of every kind of element and flow, on two pages: the drawing's first page, and the page of a collapsed sub-process.
fn everything(doc: &Document, _: &[u32], _: &mut diacraft_engine::bpmnfile::written::Told) -> File {
    let key = |shape| Key::Shape { page: 1, shape };
    let (pool, hollow, lane, start, task, gate, sub, object, store, note, group) =
        (key(1), key(2), key(3), key(4), key(5), key(6), key(7), key(8), key(9), key(10), key(11));
    let (flow, message, leader, input, output) = (key(12), key(13), Key::Leader { page: 1, shape: 10 }, key(14), key(15));
    let inner = Key::Shape { page: 2, shape: 1 };
    let child = Scope { nodes: vec![task_node(inner, "Inside")], ..Scope::default() };
    let sub_work = Work::SubProcess { sort: SubProcess::Plain, is_triggered: false, content: child, page_rows: Vec::new() };
    let data_flow = |of, data| DataFlow { common: common(of, ""), data, is_half: false };
    let mut work = task_node(task, "Work");
    work.inputs = vec![data_flow(input, object)];
    work.outputs = vec![data_flow(output, store)];
    let content = Scope {
        lanes: vec![LaneSet { lanes: vec![Lane { common: common(lane, "Clerk"), members: vec![start, task, gate, sub] }], ..LaneSet::default() }],
        nodes: vec![
            node(start, "Begin", NodeKind::Event { position: Position::Start, triggers: vec![Trigger::None], is_parallel: false, attached_to: None }),
            work,
            node(gate, "", NodeKind::Gateway(Gateway::Exclusive)),
            node(sub, "Check", activity(sub_work)),
        ],
        data: vec![
            Data { common: common(object, "Order"), kind: DataKind::Object { is_collection: false, state: text(""), shared: None } },
            Data { common: common(store, "Books"), kind: DataKind::Store { shared: None } },
        ],
        flows: vec![Sequence { common: common(flow, ""), source: start, target: task, condition: None }],
        artifacts: vec![
            Artifact::Annotation { common: common(note, ""), text: text("Mind this") },
            Artifact::Group { common: common(group, ""), value: text("Money") },
            Artifact::Association { common: common(leader, ""), source: note, target: task, direction: Direction::None },
        ],
    };
    let participants = vec![
        Participant { common: common(pool, "Shop"), process: Some(Key::PoolProcess { page: 1, shape: 1 }), is_many: false },
        Participant { common: common(hollow, "Bank"), process: None, is_many: false },
    ];
    let flows = vec![MessageFlow { common: common(message, ""), source: task, target: hollow, message: None }];
    let collaboration =
        Collaboration { common: common(Key::Collaboration(1), ""), participants, flows, artifacts: Vec::new(), page_rows: Vec::new() };
    let name = doc.page(1).map_or_else(|| Arc::from("Page-1"), |page| Arc::clone(&page.name));
    let shapes = [pool, hollow, lane, start, task, gate, sub, object, store, note, group];
    let mut first = drawn_page(
        1,
        &name,
        Plane::Collaboration,
        vec![process(Key::PoolProcess { page: 1, shape: 1 }, "Shop", content)],
        &shapes,
        &[flow, message, leader, input, output],
    );
    first.collaboration = Some(collaboration);
    let inside = drawn_page(2, "Check", Plane::Activity(sub), Vec::new(), &[inner], &[]);
    file_of(vec![first, inside])
}
