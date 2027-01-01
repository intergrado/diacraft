//! Mermaid diagrams through the command line itself. The files are written here.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::{TempDir, cli, json_lines, s, text};

/// A word that stands in every place of the text a person gives a name in.
const SECRET: &str = "Zanzibar";

const NOTES: [(&str, u64); 3] = [("mermaid_subgraphs_unframed", 1), ("mermaid_style_unsupported", 1), ("mermaid_click_ignored", 1)];

fn source() -> Vec<u8> {
    format!("flowchart LR\nsubgraph {SECRET}\n{SECRET}1[{SECRET}] --> B\nend\nclick B \"https://example.com/{SECRET}\"\nstyle B {SECRET}:1")
        .into_bytes()
}

fn run(command: &str, input: &std::path::Path, out: &std::path::Path) -> Value {
    let r = cli(&[command, s(input), "--out", s(out)], None);
    assert!(r.status.success(), "{}", text(&r.stderr));
    assert!(!text(&r.stdout).contains(SECRET) && !text(&r.stderr).contains(SECRET), "{}{}", text(&r.stdout), text(&r.stderr));
    json_lines(&r.stdout).remove(0)
}

fn counted(line: &Value) -> Vec<(&str, u64)> {
    let notes = line["imported"]["notes"].as_array().unwrap();
    assert!(notes.iter().all(|note| note["cases"] == json!([])), "{}", line["imported"]);
    notes.iter().map(|note| (note["class"].as_str().unwrap(), note["count"].as_u64().unwrap())).collect()
}

/// What the open left out is told by class and count, and never in words of the file: the output of a run over many files holds nothing of them.
#[test]
fn a_conversion_keeps_the_shapes_and_tells_what_was_left_out() {
    let d = TempDir::new("mermaid-convert");
    let bytes = source();
    let input = d.write("flow.MMD", &bytes);
    for extension in ["diacraft", "vsdx", "odg", "drawio"] {
        let out = d.path(&format!("out.{extension}"));
        let line = run("convert", &input, &out);
        assert_eq!((&line["in"], &line["format"]), (&json!("mermaid"), &json!(extension)));
        assert_eq!(counted(&line), NOTES, "{extension}");
        let mut session = Session::new();
        session.execute("file.open", &json!({"path": out})).unwrap();
        assert_eq!(session.document().unwrap().pages.get(0).unwrap().shapes.len(), 3, "{extension}");
    }
    assert_eq!(std::fs::read(input).unwrap(), bytes);
}

#[test]
fn a_flowchart_is_drawn_as_a_picture() {
    let d = TempDir::new("mermaid-pictures");
    let input = d.write("flow.mermaid", &source());
    for extension in ["png", "svg", "pdf", "html"] {
        let line = run("export", &input, &d.path(&format!("out.{extension}")));
        assert_eq!(counted(&line), NOTES, "{extension}");
    }
}

#[test]
fn a_text_that_is_not_read_is_refused_in_words_and_writes_nothing() {
    let d = TempDir::new("mermaid-refused");
    for (bytes, words) in [(b"gantt\ntitle A".as_slice(), "a.mmd is a Mermaid gantt diagram"), (b"graph\nA ->> B", "line 2")] {
        let input = d.write("a.mmd", bytes);
        for (command, out) in [("convert", "a.diacraft"), ("export", "a.png")] {
            let r = cli(&[command, s(&input), "--out", s(&d.path(out))], None);
            assert_eq!(r.status.code(), Some(1));
            assert!(text(&r.stderr).contains(words), "{}", text(&r.stderr));
            assert!(!d.path(out).exists());
        }
    }
}

/// `export --page` and `convert` write the text `file.export` writes, and each sentence that applies is a line on standard error.
#[test]
fn a_page_is_written_as_a_flowchart_and_what_was_left_out_is_said() {
    let d = TempDir::new("mermaid-written");
    let input = d.path("t.vsdx");
    let mut session = Session::new();
    let mut run_on = |id: &str, params: Value| session.execute(id, &params).unwrap();
    run_on("file.new", json!({}));
    run_on("shape.drop", json!({"master": "process", "page": 1, "x": 2.0, "y": 4.0}));
    let second = run_on("page.add", json!({"name": "Second"}))["id"].as_u64().unwrap();
    run_on("shape.drop", json!({"master": "uml-usecase.actor", "page": second, "x": 2.0, "y": 4.0}));
    run_on("shape.drop", json!({"master": "star_7", "page": second, "x": 6.0, "y": 4.0}));
    run_on("shape.set_text", json!({"id": 1, "page": second, "text": "User"}));
    run_on("file.save_as", json!({"path": input}));

    let written = |page: Option<u64>| {
        let mut opened = Session::new();
        opened.execute("file.open", &json!({"path": input})).unwrap();
        let out = d.path("by-command.mmd");
        let mut params = json!({"path": out});
        if let Some(page) = page {
            params["page"] = json!(page);
        }
        opened.execute("file.export", &params).unwrap();
        std::fs::read(&out).unwrap()
    };

    let out = d.path("t2.mmd");
    let r = cli(&["export", s(&input), "--out", s(&out), "--page", "2"], None);
    assert!(r.status.success(), "{}", text(&r.stderr));
    assert_eq!(std::fs::read(&out).unwrap(), written(Some(second)));
    for sentence in
        ["1 shape was written as a box, because a Mermaid flowchart has no such shape.", "1 shape with no text and no connector was left out."]
    {
        assert!(text(&r.stderr).lines().any(|line| line == sentence), "{}", text(&r.stderr));
    }
    assert_eq!(json_lines(&r.stdout).remove(0)["written"]["mermaid"], json!(true));

    let out = d.path("t.mmd");
    let r = cli(&["convert", s(&input), "--out", s(&out)], None);
    assert!(r.status.success(), "{}", text(&r.stderr));
    assert_eq!(std::fs::read(&out).unwrap(), written(None));
    assert!(!text(&r.stderr).contains("Mermaid") && !text(&r.stderr).contains("left out"), "{}", text(&r.stderr));
}

/// A sequence diagram converts with its two lifelines, its bar, its note and its two messages, and what is left out is counted with no word of the file.
#[test]
fn a_sequence_diagram_is_converted_to_a_drawing() {
    let d = TempDir::new("mermaid-sequence");
    let bytes = format!(
        "sequenceDiagram\n{SECRET}->>+B: {SECRET}\nNote over B: {SECRET}\nB-->>-{SECRET}: ok\nlink B: {SECRET} @ https://example.com/{SECRET}"
    )
    .into_bytes();
    let input = d.write("talk.mmd", &bytes);
    let out = d.path("talk.vsdx");
    let line = run("convert", &input, &out);
    assert_eq!((&line["in"], &line["format"]), (&json!("mermaid"), &json!("vsdx")));
    assert_eq!(counted(&line), [("mermaid_click_ignored", 1)]);
    let mut session = Session::new();
    session.execute("file.open", &json!({"path": out})).unwrap();
    assert_eq!(session.document().unwrap().pages.get(0).unwrap().shapes.len(), 6);
    assert_eq!(std::fs::read(input).unwrap(), bytes);
}

/// A class diagram converts with its two classes, the member of one and their relation, and what is left out is counted with no word of the file.
#[test]
fn a_class_diagram_is_converted_to_a_drawing() {
    let d = TempDir::new("mermaid-class");
    let bytes = format!("classDiagram\nclass {SECRET}{{\n+{SECRET} int\n}}\n{SECRET} <|-- B\nlink B \"https://example.com/{SECRET}\" \"{SECRET}\"")
        .into_bytes();
    let input = d.write("shop.mmd", &bytes);
    let out = d.path("shop.vsdx");
    let line = run("convert", &input, &out);
    assert_eq!((&line["in"], &line["format"]), (&json!("mermaid"), &json!("vsdx")));
    assert_eq!(counted(&line), [("mermaid_click_ignored", 1)]);
    let mut session = Session::new();
    session.execute("file.open", &json!({"path": out})).unwrap();
    assert_eq!(session.document().unwrap().pages.get(0).unwrap().shapes.len(), 4);
    assert_eq!(std::fs::read(input).unwrap(), bytes);
}
