//! A page exported as a Mermaid flowchart, through the commands a person uses.

use diacraft_engine::Session;
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape as shape_xml};
use serde_json::{Value, json};

use crate::draw::shapes::edit::doc;
use crate::io::check::save_check_misses::png;
use crate::io::formats::drawiofile::drawio_paste::words_of;
use crate::support::native_common::Dir;
use crate::{blank_session, run};

/// And how DiaCraft writes it back.
const V1: &str = "flowchart LR\nA[Start] --> B{Is it?}\nB -->|Yes| C([End])";

/// Texts with marks that a flowchart cannot hold as they are, and how each stands in it.
const TEXTS: [(&str, &str); 11] = [
    ("He said \"no\"", "He said #34;no#34;"),
    ("a & b <c>", "a #38; b #60;c#62;"),
    ("C# and #5; x", "C# and #35;5; x"),
    ("C:\\new\nline 2", "C:#92;new<br>line 2"),
    ("50%% off", "50#37;% off"),
    ("`code`", "#96;code#96;"),
    ("Set direction TB here", "Set #100;irection TB here"),
    ("my style is:\"x\"", "my #115;tyle is:#34;x#34;"),
    ("Choose a style", "Choose a style"),
    ("classDef a: direction TB", "#99;lassDef a: #100;irection TB"),
    ("[x] {y} (z) |w| end", "[x] {y} (z) |w| end"),
];

/// The flowcharts.
const ROUND_TRIPS: [&str; 14] = [
    V1,
    "graph\nA-->B",
    "flowchart TD\na1(r)\na2([s])\na3[[p]]\na4[(d)]\na5((c))\na6>o]\na7{d}\na8{{h}}\na9[/l/]\na10[\\l\\]\na11[/t\\]\na12[\\t/]\na13(((dc)))",
    "flowchart LR\nA@{ shape: db, label: \"Orders\" }\nB@{ shape: card }\nC@{ shape: docs, label: 'Two\n   lines' }",
    "flowchart LR\nA[\"A double quote:#quot;\"] --> B[\"A dec char:#9829;\"]\nC[\"#copy; #check;\"]\nD[\"#nosuch;\"]",
    "flowchart LR\nA[one<br>two<BR/>three<br />four]\nB[<b>x</b>]",
    "flowchart LR\nm[\"`This **is** _Markdown_`\"]\nn[\"`Line1\nLine 2`\"]",
    "flowchart LR\nA --- B\nA ==> C\nA -.-> D\nA ~~~ E\nA --o F\nA --x G\nA <--> H\nA o--o I\nA x--x J",
    "flowchart LR\nA -- yes --> B\nA -->|no| C\nA == big ==> D\nA -. maybe .-> E\nA ---->|long| F",
    "flowchart TB\na --> b & c --> d",
    "flowchart TB\nA & B --> C & D",
    "flowchart LR\nA\nstyle A fill:#f9f,stroke:#333,stroke-width:4px",
    "flowchart LR\nclassDef default fill:#fff\nclassDef hot fill:#f00,color:#fff\nA:::hot --> B\nstyle A fill:#0f0",
    "flowchart LR\nsubgraph S\ndirection TB\nx --> y\nend",
];

const V1_WRITTEN: &str = "flowchart LR\n    A[\"Start\"]\n    B{\"Is it?\"}\n    C([\"End\"])\n    A --> B\n    B -->|\"Yes\"| C\n";

const EMPTY_PAGE: &str = "this page holds no shape that a flowchart can show";

const NOT_A_SAVE: &str = "a Mermaid text holds too little of a drawing to be its file: export it instead";

/// A drawing opened from the flowchart `source`.
fn opened(source: &str) -> Session {
    let dir = Dir::new();
    let path = dir.write("source.mmd", source.as_bytes());
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    s
}

/// Exports the drawing of `s` to `flow.mmd` in a folder of its own, with `params` beside the path: the text of the file and the answer.
fn export_with(s: &mut Session, mut params: Value) -> (String, Value) {
    let dir = Dir::new();
    params["path"] = json!(dir.path("flow.mmd"));
    let reply = run(s, "file.export", params);
    (String::from_utf8(dir.read("flow.mmd")).unwrap(), reply)
}

fn export(s: &mut Session) -> (String, Value) {
    export_with(s, json!({}))
}

/// The words the export of `s` is refused in. No file is written.
fn refused(s: &mut Session, mut params: Value) -> String {
    let dir = Dir::new();
    params["path"] = json!(dir.path("flow.mmd"));
    let error = s.execute("file.export", &params).unwrap_err().to_string();
    assert!(dir.files().is_empty(), "{error}");
    error
}

/// The notes of an answer, as (class, count).
fn notes(reply: &Value) -> Vec<(String, u64)> {
    let listed = reply["written"]["notes"].as_array().unwrap();
    listed.iter().map(|n| (n["class"].as_str().unwrap().to_owned(), n["count"].as_u64().unwrap())).collect()
}

fn count(reply: &Value, class: &str) -> u64 {
    notes(reply).iter().find(|(name, _)| name == class).map_or(0, |(_, n)| *n)
}

/// A shape of `master` at (`x`, `y`) on page 1 that says `text`: its id.
fn shape(s: &mut Session, master: &str, x: f64, y: f64, text: &str) -> u64 {
    let id = run(s, "shape.drop", json!({"master": master, "page": 1, "x": x, "y": y}))["id"].as_u64().unwrap();
    if !text.is_empty() {
        run(s, "shape.set_text", json!({"id": id, "text": text}));
    }
    id
}

/// A connector from shape `from` to shape `to`: its id.
fn join(s: &mut Session, from: u64, to: u64) -> u64 {
    run(s, "connector.add", json!({"from": {"id": from}, "to": {"id": to}}))["id"].as_u64().unwrap()
}

/// The texts of the shapes of page 1, in drawing order.
fn words(s: &Session) -> Vec<String> {
    let d = doc(s);
    d.page(1).unwrap().shapes.iter().map(|shape| words_of(d, 1, shape.id)).collect()
}

/// The id of the shape of page 1 that says `text`.
fn id_of(s: &Session, text: &str) -> u64 {
    let d = doc(s);
    u64::from(d.page(1).unwrap().shapes.iter().find(|shape| words_of(d, 1, shape.id) == text).unwrap().id)
}

/// The lines after the header, without their indent.
fn statements(text: &str) -> Vec<&str> {
    text.lines().skip(1).map(str::trim_start).collect()
}

/// What an export must leave as it was: the document, its history, its revision, its file and whether it is unsaved.
fn untouched(s: &Session) -> (Option<diacraft_doc::Document>, usize, usize, u64, bool, Option<std::path::PathBuf>) {
    let history = s.history();
    (
        s.document().cloned(),
        history.map_or(0, |h| h.undo_len()),
        history.map_or(0, |h| h.redo_len()),
        s.revision(),
        s.is_dirty(),
        s.path().map(std::path::PathBuf::from),
    )
}

/// An opened flowchart is written back, and the export is no step of the drawing.
#[test]
fn an_opened_flowchart_is_written_back_and_the_drawing_is_left_as_it_was() {
    let mut s = opened(V1);
    let before = untouched(&s);
    let (text, reply) = export(&mut s);
    assert_eq!(text, V1_WRITTEN);
    assert_eq!((&reply["format"], &reply["variant"]), (&json!("mermaid"), &json!("mermaid")));
    assert_eq!((&reply["nodes"], &reply["links"], &reply["subgraphs"]), (&json!(3), &json!(2), &json!(0)));
    assert_eq!((&reply["bytes"], &reply["skipped"]), (&json!(V1_WRITTEN.len()), &json!([])));
    assert_eq!((&reply["page"]["id"], &reply["written"]["mermaid"]), (&json!(1), &json!(true)));
    assert_eq!(notes(&reply), []);
    assert_eq!(untouched(&s), before);
}

/// A link, Shape Data and a comment are not in a flowchart and are not counted.
#[test]
fn what_a_flowchart_has_no_place_for_without_being_seen_is_not_counted() {
    let mut s = opened(V1);
    let a = id_of(&s, "Start");
    run(&mut s, "hyperlink.add", json!({"ids": [a], "links": [{"address": "https://example.com/"}]}));
    run(&mut s, "shapedata.define", json!({"id": a, "fields": [{"label": "Cost", "value": "5"}]}));
    run(&mut s, "comment.add", json!({"id": a, "text": "note"}));
    let (text, reply) = export(&mut s);
    assert_eq!(text, V1_WRITTEN);
    assert_eq!(notes(&reply), []);
}

/// A shape is written with the form of its master, and its id is `n` and its number.
#[test]
fn the_shapes_of_a_drawing_are_written_with_the_forms_of_their_masters() {
    let mut s = blank_session();
    let pay = shape(&mut s, "process", 4.0, 7.0, "Pay");
    let ok = shape(&mut s, "decision", 4.0, 5.0, "OK?");
    let paper = shape(&mut s, "document", 4.0, 3.0, "");
    join(&mut s, pay, ok);
    join(&mut s, ok, paper);
    let (text, reply) = export(&mut s);
    let expected = format!(
        "flowchart TB\n    n{pay}[\"Pay\"]\n    n{ok}{{\"OK?\"}}\n    n{paper}@{{ shape: doc, label: \" \" }}\n    n{pay} --> n{ok}\n    n{ok} --> n{paper}\n"
    );
    assert_eq!(text, expected);
    assert_eq!(notes(&reply), []);
}

/// The thirteen bracket forms come back, and the drawing opened from them gives the same text.
#[test]
fn the_bracket_forms_come_back() {
    let source =
        "flowchart TD\na1(r)\na2([s])\na3[[p]]\na4[(d)]\na5((c))\na6>o]\na7{d}\na8{{h}}\na9[/l/]\na10[\\l\\]\na11[/t\\]\na12[\\t/]\na13(((dc)))";
    let mut s = opened(source);
    let (text, reply) = export(&mut s);
    let expected = [
        "a1(\"r\")",
        "a2([\"s\"])",
        "a3[[\"p\"]]",
        "a4[(\"d\")]",
        "a5((\"c\"))",
        "a6>\"o\"]",
        "a7{\"d\"}",
        "a8{{\"h\"}}",
        "a9[/\"l\"/]",
        "a10[\\\"l\"\\]",
        "a11[/\"t\"\\]",
        "a12[\\\"t\"/]",
        "a13(((\"dc\")))",
    ];
    assert_eq!(statements(&text), expected);
    assert_eq!(reply["nodes"], 13);
    let (again, _) = export(&mut opened(&text));
    assert_eq!(again, text);
}

/// The name of a form that the reader has no master for is written back, until the shape is changed to another.
#[test]
fn the_kept_name_of_a_form_is_written_while_the_shape_keeps_its_master() {
    let mut s = opened("flowchart LR\nA@{ shape: bolt, label: \"x\" } --> B@{ shape: text, label: \"y\" }");
    let (text, _) = export(&mut s);
    assert_eq!(statements(&text), ["A@{ shape: bolt, label: \"x\" }", "B@{ shape: text, label: \"y\" }", "A --> B"]);
    let a = id_of(&s, "x");
    run(&mut s, "shape.change", json!({"ids": [a], "master": "decision"}));
    let (text, _) = export(&mut s);
    assert!(statements(&text).contains(&"A{\"x\"}"), "{text}");
}

/// What would be read as part of the syntax is written as a number, and the text opens as it was.
#[test]
fn a_text_is_escaped_and_comes_back_as_it_was() {
    let mut s = blank_session();
    let ids: Vec<u64> = (0u32..)
        .zip(TEXTS)
        .map(|(i, (text, _))| shape(&mut s, "process", 1.0 + f64::from(i % 4) * 2.4, 7.0 - f64::from(i / 4) * 2.0, text))
        .collect();
    let (text, _) = export(&mut s);
    for (id, (_, written)) in ids.iter().zip(TEXTS) {
        assert!(text.contains(&format!("    n{id}[\"{written}\"]\n")), "{written} in {text}");
    }
    let expected: Vec<String> = TEXTS.iter().map(|(text, _)| (*text).to_owned()).collect();
    assert_eq!(words(&opened(&text)), expected);
}

/// The next number of a fixed sequence, so that the random texts are the same in each run.
fn next(state: &mut u64) -> usize {
    *state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
    usize::try_from(*state >> 40).unwrap_or(0)
}

/// What keeps of a text: the blanks at the ends of its lines go, and the empty lines at its two ends.
fn kept(text: &str) -> String {
    let lines: Vec<&str> = text.split('\n').map(str::trim).collect();
    let first = lines.iter().position(|line| !line.is_empty()).unwrap_or(lines.len());
    let after = lines.iter().rposition(|line| !line.is_empty()).map_or(first, |last| last + 1);
    lines[first..after].join("\n")
}

/// A text cannot write a statement or a directive of its own.
#[test]
fn a_text_cannot_write_a_statement_of_its_own() {
    let hostile = "\"]\nclick n1 call x()\n%%{init: {}}%%";
    let mut s = blank_session();
    let a = shape(&mut s, "process", 4.0, 4.0, hostile);
    let (text, _) = export(&mut s);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 2, "{text}");
    assert!(lines[1].starts_with(&format!("    n{a}[\"")) && lines[1].ends_with("\"]"), "{text}");
    assert_eq!(words(&opened(&text)), [hostile]);
}

/// Random texts of the characters that matter come back, but for the blanks. The writer's own tests read 20,000.
#[test]
fn random_texts_come_back() {
    const PIECES: [&str; 18] = ["\"", "#", "&", ";", "%", "$", "<", ">", "\\", "`", "\n", "style", "classDef", "direction TB", "a", "b", "7", " "];
    let mut state = 61;
    let texts: Vec<String> = (0..60)
        .map(|_| {
            let mut text = "x".to_owned();
            (0..next(&mut state) % 20).for_each(|_| text.push_str(PIECES[next(&mut state) % PIECES.len()]));
            text
        })
        .collect();
    let mut s = blank_session();
    for (i, text) in (0u32..).zip(&texts) {
        shape(&mut s, "process", 1.0 + f64::from(i % 8), 8.0 - f64::from(i / 8), text);
    }
    let (written, _) = export(&mut s);
    let expected: Vec<String> = texts.iter().map(|text| kept(text)).collect();
    assert_eq!(words(&opened(&written)), expected);
}

/// Each of the nine kinds of link comes back.
#[test]
fn the_nine_kinds_of_link_come_back() {
    let source = "flowchart LR\nA --- B\nA ==> C\nA -.-> D\nA ~~~ E\nA --o F\nA --x G\nA <--> H\nA o--o I\nA x--x J";
    let (text, reply) = export(&mut opened(source));
    let lines = statements(&text);
    let links = ["A --- B", "A ==> C", "A -.-> D", "A ~~~ E", "A --o F", "A --x G", "A <--> H", "A o--o I", "A x--x J"];
    assert_eq!(lines[lines.len() - 9..], links, "{text}");
    assert_eq!(reply["links"], 9);
}

/// A mark at the start alone turns the link, and two different marks leave the end's.
#[test]
fn a_link_takes_the_marks_of_its_ends() {
    let mut s = blank_session();
    let a = shape(&mut s, "process", 2.0, 4.0, "");
    let b = shape(&mut s, "process", 6.0, 4.0, "");
    let wire = join(&mut s, a, b);
    for (begin, end, line, dropped) in [("4", "0", format!("n{b} --> n{a}"), 0), ("10", "4", format!("n{a} --> n{b}"), 1)] {
        run(&mut s, "sheet.set_cell", json!({"id": wire, "cell": "BeginArrow", "formula": begin}));
        run(&mut s, "sheet.set_cell", json!({"id": wire, "cell": "EndArrow", "formula": end}));
        let (text, reply) = export(&mut s);
        assert!(statements(&text).contains(&line.as_str()), "{text}");
        assert_eq!(count(&reply, "mermaid_write_line_end_dropped"), dropped, "{text}");
    }
}

/// The direction is read from where the linked shapes stand, and from their spread when nothing is linked.
#[test]
fn the_direction_is_read_from_where_the_shapes_stand() {
    let header = |places: [(f64, f64); 3], joins: &[(usize, usize)]| {
        let mut s = blank_session();
        let ids: Vec<u64> = places.iter().zip(["process", "decision", "document"]).map(|(&(x, y), m)| shape(&mut s, m, x, y, "")).collect();
        for &(from, to) in joins {
            join(&mut s, ids[from], ids[to]);
        }
        export(&mut s).0.lines().next().unwrap().to_owned()
    };
    let row = [(2.0, 4.0), (5.0, 4.0), (8.0, 4.0)];
    let column = [(5.0, 7.0), (5.0, 4.5), (5.0, 2.0)];
    assert_eq!(header(row, &[(0, 1), (1, 2)]), "flowchart LR");
    assert_eq!(header(row, &[(1, 0), (2, 1)]), "flowchart RL");
    assert_eq!(header(column, &[(2, 1), (1, 0)]), "flowchart BT");
    assert_eq!(header(column, &[(0, 1), (1, 2)]), "flowchart TB");
    assert_eq!(header(row, &[]), "flowchart TB");
    assert_eq!(header(column, &[]), "flowchart LR");
}

/// A container is a subgraph with its heading, and a link may end at it.
#[test]
fn a_container_is_a_subgraph_of_what_it_holds() {
    let mut s = blank_session();
    let a = shape(&mut s, "process", 3.0, 6.0, "a");
    let b = shape(&mut s, "process", 3.0, 4.0, "b");
    let around = run(&mut s, "container.add", json!({"ids": [a, b], "heading": "Team \"A\""}))["id"].as_u64().unwrap();
    let c = shape(&mut s, "process", 8.0, 5.0, "c");
    join(&mut s, a, b);
    run(&mut s, "connector.add", json!({"from": {"id": c}, "to": {"id": around, "point": 0}}));
    let (text, reply) = export(&mut s);
    let expected = format!(
        "flowchart TB\n    subgraph n{around} [\"Team #34;A#34;\"]\n        n{a}[\"a\"]\n        n{b}[\"b\"]\n    end\n    n{c}[\"c\"]\n    n{a} --> n{b}\n    n{c} --> n{around}\n"
    );
    assert_eq!(text, expected);
    assert_eq!((&reply["nodes"], &reply["links"], &reply["subgraphs"]), (&json!(3), &json!(2), &json!(1)));
    assert_eq!(notes(&reply), []);
    let again = opened(&text);
    assert_eq!(doc(&again).page(1).unwrap().shapes.len(), 4);
}

/// A cross-functional flowchart is a subgraph of one subgraph for each lane, and its phase is left out.
#[test]
fn a_cross_functional_flowchart_is_a_subgraph_of_its_lanes() {
    let mut s = blank_session();
    let made = run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 8.0, "lanes": 2, "phases": 1, "labels": ["Buyer", "Store"]}));
    let (frame, lanes) = (made["frame"].as_u64().unwrap(), made["lanes"].as_array().unwrap().clone());
    let (buyer, store) = (lanes[0].as_u64().unwrap(), lanes[1].as_u64().unwrap());
    run(&mut s, "shape.set_text", json!({"id": frame, "text": "Order"}));
    let a = shape(&mut s, "process", 2.0, 7.0, "a");
    let b = shape(&mut s, "process", 6.0, 6.0, "b");
    run(&mut s, "container.add_member", json!({"ids": [a], "container": buyer}));
    run(&mut s, "container.add_member", json!({"ids": [b], "container": store}));
    join(&mut s, a, b);
    let (text, reply) = export(&mut s);
    let expected = format!(
        "flowchart LR\n    subgraph n{frame} [\"Order\"]\n        subgraph n{buyer} [\"Buyer\"]\n            n{a}[\"a\"]\n        end\n        subgraph n{store} [\"Store\"]\n            n{b}[\"b\"]\n        end\n    end\n    n{a} --> n{b}\n"
    );
    assert_eq!(text, expected);
    assert_eq!(notes(&reply), [("mermaid_write_phase_left_out".to_owned(), 1)]);
    assert_eq!((&reply["subgraphs"], &reply["nodes"]), (&json!(3), &json!(2)));
}

/// A shape that a flowchart has no form for is a box, and what joins nothing is left out and counted.
#[test]
fn what_a_flowchart_cannot_show_is_left_out_and_counted() {
    let mut s = blank_session();
    let actor = shape(&mut s, "uml-usecase.actor", 2.0, 4.0, "User");
    let process = shape(&mut s, "process", 6.0, 4.0, "Pay");
    join(&mut s, actor, process);
    let (text, reply) = export(&mut s);
    assert_eq!(statements(&text), [format!("n{actor}[\"User\"]"), format!("n{process}[\"Pay\"]"), format!("n{actor} --> n{process}")]);
    assert_eq!(notes(&reply), [("mermaid_write_shape_as_box".to_owned(), 1)]);

    let picture = Dir::new();
    let file = picture.write("p.png", &png());
    run(&mut s, "insert.picture", json!({"path": file}));
    run(&mut s, "text.box", json!({"page": 1, "x": 2.0, "y": 1.0, "text": "note"}));
    shape(&mut s, "star_7", 8.0, 2.0, "");
    run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1.0, 7.0], [3.0, 7.0]]}));
    let hidden = shape(&mut s, "process", 4.0, 7.0, "secret");
    run(&mut s, "layer.add", json!({"page": 1, "name": "Hidden", "visible": false}));
    run(&mut s, "layer.assign", json!({"page": 1, "ids": [hidden], "layers": ["Hidden"]}));
    let (after, reply) = export(&mut s);
    assert_eq!(after, text);
    for class in ["shape_as_box", "picture_left_out", "text_left_out", "shape_left_out", "connector_left_out", "hidden_left_out"] {
        assert_eq!(count(&reply, &format!("mermaid_write_{class}")), 1, "{class}: {reply}");
    }
    assert_eq!(notes(&reply).len(), 6, "{reply}");
}

/// A page with nothing to show is refused and a file of that name stays.
#[test]
fn an_empty_page_is_refused_and_the_file_stays() {
    let dir = Dir::new();
    let path = dir.write("x.mmd", b"keep me");
    let mut s = blank_session();
    let error = s.execute("file.export", &json!({"path": path})).unwrap_err().to_string();
    assert!(error.contains(EMPTY_PAGE), "{error}");
    assert_eq!(dir.read("x.mmd"), b"keep me");
}

/// A flowchart is no file of a drawing.
#[test]
fn save_as_a_flowchart_is_refused_and_writes_nothing() {
    let dir = Dir::new();
    let mut s = blank_session();
    shape(&mut s, "process", 4.0, 4.0, "a");
    for name in ["x.mmd", "y.MERMAID"] {
        let error = s.execute("file.save_as", &json!({"path": dir.path(name)})).unwrap_err().to_string();
        assert!(error.contains(NOT_A_SAVE), "{error}");
    }
    assert!(dir.files().is_empty());
    assert!(s.path().is_none());
}

/// What a picture or a package takes is refused in words.
#[test]
fn the_options_of_a_picture_or_a_package_are_refused() {
    let mut s = blank_session();
    shape(&mut s, "process", 4.0, 4.0, "a");
    for params in [json!({"dpi": 300}), json!({"text": "outlines"}), json!({"transparent": true}), json!({"compressed": true})] {
        let error = refused(&mut s, params.clone());
        assert!(error.contains("Mermaid"), "{params}: {error}");
    }
}

#[cfg(unix)]
#[test]
fn a_link_that_leads_elsewhere_is_refused() {
    let dir = Dir::new();
    let other = dir.write("other.txt", b"another file");
    std::os::unix::fs::symlink(&other, dir.path("flow.mmd")).unwrap();
    let mut s = opened(V1);
    let error = s.execute("file.export", &json!({"path": dir.path("flow.mmd")})).unwrap_err().to_string();
    assert!(error.contains("link"), "{error}");
    assert_eq!(dir.read("other.txt"), b"another file");
}

/// 501 links are written, and it is told that many pages that show Mermaid do not take them.
#[test]
fn a_flowchart_past_the_usual_limits_is_written_and_told() {
    let source = format!("flowchart LR\n{}", "A --> B\n".repeat(501));
    let (text, reply) = export(&mut opened(&source));
    assert_eq!(reply["links"], 501);
    assert_eq!(notes(&reply), [("mermaid_write_past_usual_limits".to_owned(), 1)]);
    assert_eq!(text.lines().filter(|line| *line == "    A --> B").count(), 501);
}

/// A page past the most a flowchart holds is refused, and the words name the limit.
#[test]
fn a_page_with_more_nodes_than_a_flowchart_holds_is_refused() {
    let cells = r#"<Cell N="LinePattern" V="1"/><Cell N="FillPattern" V="1"/><Text>x</Text>"#;
    let shapes: String = (1..=10_001).map(|id| shape_xml(id, cells)).collect();
    let dir = Dir::new();
    let path = dir.write("many.vsdx", &VsdxBuilder::new().page(PageSpec::new(0, "Page-1").shapes(&shapes)).build());
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    let error = refused(&mut s, json!({}));
    assert!(error.contains("10000 nodes"), "{error}");
}

/// A page of 33 containers in each other is refused.
#[test]
fn containers_nested_deeper_than_a_flowchart_holds_are_refused() {
    let mut s = blank_session();
    let mut inner = shape(&mut s, "process", 5.0, 4.0, "a");
    for _ in 0..33 {
        inner = run(&mut s, "container.add", json!({"ids": [inner]}))["id"].as_u64().unwrap();
    }
    let error = refused(&mut s, json!({}));
    assert!(error.contains("32 levels"), "{error}");
}

/// An opened flowchart, written and opened again, is written the same.
#[test]
fn a_written_flowchart_opens_and_is_written_the_same() {
    for source in ROUND_TRIPS {
        let (first, _) = export(&mut opened(source));
        let (second, _) = export(&mut opened(&first));
        assert_eq!(second, first, "{source}");
    }
}

/// The alt text of the page is the title and the description of the flowchart.
#[test]
fn the_alt_text_of_a_page_is_written_after_the_header() {
    let mut s = blank_session();
    let a = shape(&mut s, "process", 4.0, 4.0, "x");
    run(&mut s, "page.alt_text", json!({"page": 1, "title": "T", "description": "a}\nb"}));
    let (text, _) = export(&mut s);
    assert_eq!(text, format!("flowchart TB\n    accTitle: T\n    accDescr {{\n        a#125;\n        b\n    }}\n    n{a}[\"x\"]\n"));
}

/// The format of single words is not written, and a text past 8,192 characters is cut. Each is counted.
#[test]
fn the_format_of_words_and_a_long_text_are_counted() {
    let mut s = blank_session();
    let a = shape(&mut s, "process", 4.0, 4.0, "");
    run(&mut s, "shape.set_text", json!({"id": a, "text": " a \n b", "formats": [{"start": 5, "end": 6, "bold": true}]}));
    let (text, reply) = export(&mut s);
    assert_eq!(statements(&text), [format!("n{a}[\"a<br>b\"]")]);
    assert_eq!(notes(&reply), [("mermaid_write_text_format_dropped".to_owned(), 1)]);
    run(&mut s, "shape.set_text", json!({"id": a, "text": "x".repeat(9_000)}));
    let (text, reply) = export(&mut s);
    assert_eq!(statements(&text), [format!("n{a}[\"{}\"]", "x".repeat(8_192))]);
    assert_eq!(count(&reply, "mermaid_write_label_cut"), 1);
}

/// `page` names the page, and the first page that is not a background is written when it is not given.
#[test]
fn a_named_page_is_written() {
    let mut s = blank_session();
    let first = shape(&mut s, "process", 4.0, 4.0, "one");
    let second = run(&mut s, "page.add", json!({"name": "Second"}))["id"].as_u64().unwrap();
    let id = run(&mut s, "shape.drop", json!({"master": "process", "page": second, "x": 4.0, "y": 4.0}))["id"].as_u64().unwrap();
    run(&mut s, "shape.set_text", json!({"id": id, "page": second, "text": "two"}));
    let (text, reply) = export_with(&mut s, json!({"page": second}));
    assert_eq!(statements(&text), [format!("n{id}[\"two\"]")]);
    assert_eq!(reply["page"], json!({"id": second, "name": "Second"}));
    let (text, _) = export(&mut s);
    assert_eq!(statements(&text), [format!("n{first}[\"one\"]")]);
    let error = refused(&mut s, json!({"page": 99}));
    assert!(error.contains("no page has id 99"), "{error}");
}
