//! **The language of the Japanese and Chinese labels that a reader of a format with no language makes**.

use diacraft_doc::{CellAddr, Lookup, RowKey, Shape, TextPart};
use diacraft_engine::Session;
use diacraft_testkit::mxfile::{mxfile, plain_page};
use diacraft_testkit::scenejson::{encoded, rect};
use serde_json::json;

use crate::run;
use crate::support::native_common::Dir;

/// The labels of each drawing here: Chinese, Japanese and Latin, with the language that each gets.
const LABELS: [(&str, Option<&str>); 3] = [("检查阀门", Some("zh-CN")), ("水温を測る", Some("ja-JP")), ("Valve check", None)];

/// The characters that `shape` shows of its own, and the `Character` row of its first ones.
fn shown(shape: &Shape) -> Option<(String, u32)> {
    let text = shape.text.as_deref()?;
    let (mut words, mut row, mut first) = (String::new(), 0, None);
    for part in text.parts.iter() {
        match part {
            TextPart::Cp(ix) => row = *ix,
            TextPart::Chars(chars) => {
                first.get_or_insert(row);
                words.push_str(chars);
            }
            TextPart::Fld { text, .. } => {
                first.get_or_insert(row);
                words.push_str(text);
            }
            _ => {}
        }
    }
    Some((words.trim().to_owned(), first?))
}

/// The `LangID` that a shape which shows `label` holds itself on the row of its words. Panics where no shape shows it.
fn language_of(s: &Session, label: &str) -> Option<String> {
    let doc = s.document().unwrap();
    let mut pending: Vec<&Shape> = doc.pages.iter().flat_map(|page| page.shapes.iter().map(|shape| &**shape)).collect();
    while let Some(shape) = pending.pop() {
        pending.extend(shape.children.iter().map(|child| &**child));
        let Some((words, row)) = shown(shape) else { continue };
        if words == label {
            return match shape.sheet.lookup(&CellAddr::in_row("Character", None, RowKey::Ix(row), "LangID")) {
                Lookup::Found(cell) => cell.value.as_ref().map(|value| value.text().to_owned()),
                _ => None,
            };
        }
    }
    panic!("no shape shows {label}");
}

/// The file `bytes` called `name`, opened.
fn opened(dir: &Dir, name: &str, bytes: &[u8]) -> (Session, String) {
    let path = dir.write(name, bytes);
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    (s, path)
}

/// Opens the file and finds each label with its language, then reads the file a second time and finds no difference.
fn labels_get_their_languages(name: &str, bytes: &[u8]) {
    let dir = Dir::new();
    let (mut s, path) = opened(&dir, name, bytes);
    for (label, wanted) in LABELS {
        assert_eq!(language_of(&s, label).as_deref(), wanted, "{name}: {label}");
    }
    let compared = run(&mut s, "drawing.compare", json!({ "other": path }));
    assert_eq!(compared["same"], json!(true), "{name}: {compared}");
}

#[test]
fn a_draw_io_file() {
    let cells: String = LABELS
        .iter()
        .zip(2..)
        .map(|((label, _), id)| {
            format!(
                "<mxCell id=\"{id}\" value=\"{label}\" style=\"rounded=0\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"{}\" y=\"40\" width=\"120\" height=\"60\" as=\"geometry\"/></mxCell>",
                id * 140
            )
        })
        .collect();
    labels_get_their_languages("words.drawio", mxfile(&[plain_page("Page-1", &cells)]).as_bytes());
}

#[test]
fn an_excalidraw_scene() {
    let elements: Vec<_> = LABELS
        .iter()
        .zip(0..)
        .map(|((label, _), at)| {
            let mut text = rect(label, f64::from(at) * 200.0, 0.0, 160.0, 30.0);
            text["type"] = json!("text");
            text["text"] = json!(label);
            text
        })
        .collect();
    labels_get_their_languages("words.excalidraw", &encoded(&elements));
}

#[test]
fn a_mermaid_flowchart() {
    labels_get_their_languages("words.mmd", "flowchart LR\n  a[检查阀门] --> b[水温を測る] --> c[Valve check]\n".as_bytes());
}

#[test]
fn a_mermaid_sequence_diagram() {
    let text = "sequenceDiagram\n  participant A as 检查阀门\n  participant B as 水温を測る\n  participant C as Valve check\n  A->>B: hello\n  B->>C: hello\n";
    labels_get_their_languages("words.mmd", text.as_bytes());
}

#[test]
fn a_mermaid_class_diagram() {
    let text = "classDiagram\n  class A[\"检查阀门\"]\n  class B[\"水温を測る\"]\n  class C[\"Valve check\"]\n  A --> B\n";
    labels_get_their_languages("words.mmd", text.as_bytes());
}

#[test]
fn a_dot_graph() {
    labels_get_their_languages(
        "words.gv",
        "digraph { a [label=\"检查阀门\"]; b [label=\"水温を測る\"]; c [label=\"Valve check\"]; a -> b -> c }".as_bytes(),
    );
}

#[test]
fn a_graphml_graph() {
    let nodes: String =
        LABELS.iter().zip(1..).map(|((label, _), id)| format!("<node id=\"n{id}\"><data key=\"label\">{label}</data></node>")).collect();
    let text = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><graphml xmlns=\"http://graphml.graphdrawing.org/xmlns\"><key id=\"label\" for=\"node\" attr.name=\"label\" attr.type=\"string\"/><graph edgedefault=\"directed\">{nodes}</graph></graphml>"
    );
    labels_get_their_languages("words.graphml", text.as_bytes());
}

#[test]
fn a_bpmn_model() {
    let tasks: String = LABELS.iter().zip(1..).map(|((label, _), id)| format!("<task id=\"t{id}\" name=\"{label}\"/>")).collect();
    let text = format!("<definitions xmlns=\"http://www.omg.org/spec/BPMN/20100524/MODEL\"><process id=\"p\">{tasks}</process></definitions>");
    labels_get_their_languages("words.bpmn", text.as_bytes());
}

#[test]
fn an_xpdl_package() {
    let activities: String = LABELS
        .iter()
        .zip(1..)
        .map(|((label, _), id)| format!("<Activity Id=\"a{id}\" Name=\"{label}\"><Implementation><Task/></Implementation></Activity>"))
        .collect();
    let text = format!(
        "<Package xmlns=\"http://www.wfmc.org/2009/XPDL2.2\" Id=\"k\" Name=\"K\"><PackageHeader><XPDLVersion>2.2</XPDLVersion></PackageHeader><WorkflowProcesses><WorkflowProcess Id=\"p\"><Activities>{activities}</Activities></WorkflowProcess></WorkflowProcesses></Package>"
    );
    labels_get_their_languages("words.xpdl", text.as_bytes());
}

#[test]
fn an_organisation_chart_from_a_list() {
    let rows: String = LABELS.iter().zip(1..).map(|((label, _), id)| format!("{id},{},{label}\n", if id == 1 { "" } else { "1" })).collect();
    let dir = Dir::new();
    let path = dir.write("people.csv", format!("ID,Manager,Name\n{rows}").as_bytes());
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    run(&mut s, "orgchart.import", json!({ "path": path, "mapping": { "identifier": 0, "reports_to": 1, "name": 2 } }));
    for (label, wanted) in LABELS {
        assert_eq!(language_of(&s, label).as_deref(), wanted, "{label}");
    }
}
