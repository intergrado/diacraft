//! Copy as Mermaid and Copy Page as Mermaid, through the commands a person uses.

use diacraft_engine::Session;
use diacraft_engine::external::Kind;
use serde_json::{Value, json};

use crate::draw::shapes::edit::doc;
use crate::io::formats::drawiofile::drawio_paste::{paste, shapes_of, words_of};
use crate::support::native_common::Dir;
use crate::{blank_session, run};

/// `A` to `B`, and `B` to `C`.
const V1: &str = "flowchart LR\nA[Start] --> B{Is it?}\nB -->|Yes| C([End])";

const NOTHING_TO_SHOW: &str = "this page holds no shape that a flowchart can show";

/// A drawing opened from the flowchart `source`.
fn opened(source: &str) -> Session {
    let dir = Dir::new();
    let path = dir.write("source.mmd", source.as_bytes());
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    s
}

/// The id of the shape of page 1 that says `text`.
fn id_of(s: &Session, text: &str) -> u64 {
    let d = doc(s);
    u64::from(d.page(1).unwrap().shapes.iter().find(|shape| words_of(d, 1, shape.id) == text).unwrap().id)
}

/// The id of the connector of page 1 that is glued to both `from` and `to`.
fn connector(s: &Session, from: u64, to: u64) -> u64 {
    let page = doc(s).page(1).unwrap();
    let glued = |connector: u32, shape: u64| page.connects.iter().any(|c| c.from_sheet == connector && u64::from(c.to_sheet) == shape);
    u64::from(page.shapes.iter().find(|shape| glued(shape.id, from) && glued(shape.id, to)).unwrap().id)
}

/// The lines of `text` after the header, each with no blanks before it.
fn statements(text: &str) -> Vec<&str> {
    text.lines().skip(1).map(str::trim_start).collect()
}

/// `ids` of the drawing copied as a flowchart.
fn copied(s: &mut Session, ids: &[u64]) -> Value {
    run(s, "edit.copy_mermaid", json!({"ids": ids, "page": 1}))
}

fn text_of(answer: &Value) -> &str {
    answer["text"].as_str().unwrap()
}

/// The words a call of `command` is refused in.
fn refused(s: &mut Session, command: &str, params: Value) -> String {
    s.execute(command, &params).unwrap_err().to_string()
}

/// Two nodes and the connector between them are copied, and pasted into a new drawing they are the same two shapes and connector.
#[test]
fn the_shapes_named_and_the_connector_named_with_them_are_copied_and_pasted_back() {
    let mut s = opened(V1);
    let (a, b) = (id_of(&s, "Start"), id_of(&s, "Is it?"));
    let ids = [a, b, connector(&s, a, b)];
    let answer = copied(&mut s, &ids);
    let text = text_of(&answer);
    assert_eq!(statements(text), ["A[\"Start\"]", "B{\"Is it?\"}", "A --> B"], "{text}");
    assert_eq!(
        (answer["page"].as_u64(), answer["copied"].as_u64(), answer["nodes"].as_u64(), answer["links"].as_u64()),
        (Some(1), Some(3), Some(2), Some(1)),
        "{answer}"
    );
    assert_eq!((answer["bytes"].as_u64(), answer["notes"].as_array().map(Vec::len)), (Some(text.len() as u64), Some(0)), "{answer}");

    let mut new = blank_session();
    let pasted = paste(&mut new, &shapes_of(Kind::Text, text.as_bytes()), json!({"page": 1}));
    assert_eq!(pasted.len(), 3);
    let words: Vec<String> = pasted.iter().map(|&id| words_of(doc(&new), 1, id)).collect();
    assert!(words.iter().any(|w| w == "Start") && words.iter().any(|w| w == "Is it?"), "{words:?}");
    assert_eq!(doc(&new).page(1).unwrap().connects.len(), 2, "both ends glued");
}

/// A connector between two shapes named comes with them, though it is not named. A connector named with one end outside the selection joins no two nodes: it is left out and counted.
#[test]
fn a_connector_between_the_shapes_comes_and_one_that_leads_out_is_counted() {
    let mut s = opened(V1);
    let (a, b, c) = (id_of(&s, "Start"), id_of(&s, "Is it?"), id_of(&s, "End"));
    let between = text_of(&copied(&mut s, &[a, b])).to_owned();
    assert_eq!(statements(&between), ["A[\"Start\"]", "B{\"Is it?\"}", "A --> B"]);

    let out = connector(&s, b, c);
    let answer = copied(&mut s, &[a, out]);
    assert_eq!(statements(text_of(&answer)), ["A[\"Start\"]"], "{answer}");
    assert_eq!(answer["notes"], json!(["1 line that does not join two shapes was left out."]));
    assert_eq!(answer["links"].as_u64(), Some(0));
}

/// The copy of a selection holds no title and description of the page, which are of the whole page, while the copy of the page is the text the export writes.
#[test]
fn the_page_copy_is_the_exported_text_and_a_selection_holds_no_alt_text() {
    let dir = Dir::new();
    let mut s = opened("flowchart LR\nA --> B");
    run(&mut s, "page.alt_text", json!({"page": 1, "title": "A title"}));
    let page = run(&mut s, "edit.copy_page_mermaid", json!({}));
    run(&mut s, "file.export", json!({"path": dir.path("flow.mmd")}));
    let exported = String::from_utf8(dir.read("flow.mmd")).unwrap();
    assert_eq!(text_of(&page), exported);
    assert!(exported.contains("accTitle: A title"), "{exported}");
    assert_eq!((page["nodes"].as_u64(), page["links"].as_u64()), (Some(2), Some(1)));

    let (a, b) = (id_of(&s, "A"), id_of(&s, "B"));
    let selection = copied(&mut s, &[a, b]);
    assert!(!text_of(&selection).contains("accTitle"), "{selection}");
}

/// A Process of its own at (`x`, `y`) on page 1 that says `text`: its id.
fn process(s: &mut Session, x: f64, y: f64, text: &str) -> u64 {
    let id = run(s, "shape.drop", json!({"master": "process", "page": 1, "x": x, "y": y}))["id"].as_u64().unwrap();
    run(s, "shape.set_text", json!({"id": id, "text": text}));
    id
}

/// What a container or a group holds is copied with it, and a shape outside is not.
#[test]
fn a_container_and_a_group_bring_what_they_hold() {
    let mut s = blank_session();
    let (x, y) = (process(&mut s, 3.0, 6.0, "x"), process(&mut s, 3.0, 4.0, "y"));
    let around = run(&mut s, "container.add", json!({"ids": [x, y], "heading": "Set"}))["id"].as_u64().unwrap();
    process(&mut s, 8.0, 5.0, "z");
    run(&mut s, "connector.add", json!({"from": {"id": x}, "to": {"id": y}}));
    let answer = copied(&mut s, &[around]);
    let lines = statements(text_of(&answer)).join("\n");
    assert!(lines.contains("subgraph n") && lines.contains("[\"Set\"]") && lines.contains("[\"x\"]") && lines.contains("[\"y\"]"), "{answer}");
    assert!(!lines.contains("[\"z\"]"), "{answer}");
    assert_eq!((answer["nodes"].as_u64(), answer["links"].as_u64()), (Some(2), Some(1)), "{answer}");

    let mut s = opened("flowchart LR\nA --> B\nC");
    let (a, b) = (id_of(&s, "A"), id_of(&s, "B"));
    let joined = connector(&s, a, b);
    let group = run(&mut s, "shape.group", json!({"page": 1, "ids": [a, b, joined]}))["id"].as_u64().unwrap();
    let answer = copied(&mut s, &[group]);
    assert_eq!(statements(text_of(&answer)), ["A[\"A\"]", "B[\"B\"]", "A --> B"], "{answer}");
}

/// With nothing named there is no copy, and never the page instead; a page or a selection with no node is refused.
#[test]
fn nothing_named_and_a_page_with_no_node_are_refused() {
    let mut s = opened(V1);
    let (a, b) = (id_of(&s, "Start"), id_of(&s, "Is it?"));
    for params in [json!({}), json!({"ids": []}), json!({"ids": null, "page": 1})] {
        let words = refused(&mut s, "edit.copy_mermaid", params.clone());
        assert!(words.contains("nothing is selected"), "{params}: {words}");
    }
    let line = connector(&s, a, b);
    assert!(refused(&mut s, "edit.copy_mermaid", json!({"ids": [line]})).contains(NOTHING_TO_SHOW));
    assert!(refused(&mut s, "edit.copy_mermaid", json!({"ids": [999_999]})).contains("999999"), "an unknown shape is told");
    assert!(refused(&mut blank_session(), "edit.copy_page_mermaid", json!({})).contains(NOTHING_TO_SHOW));
}

/// The document, its history and the session's own copy are as they were.
#[test]
fn a_copy_changes_nothing_and_leaves_the_sessions_copy() {
    let mut s = opened(V1);
    let (a, b) = (id_of(&s, "Start"), id_of(&s, "Is it?"));
    run(&mut s, "edit.copy", json!({"ids": [a], "page": 1}));
    let state = |s: &Session| (s.document().cloned(), s.history().map(|h| (h.undo_len(), h.redo_len())), format!("{:?}", s.clipboard()));
    let before = state(&s);
    copied(&mut s, &[a, b]);
    run(&mut s, "edit.copy_page_mermaid", json!({"page": 1}));
    assert_eq!(state(&s), before);
}
