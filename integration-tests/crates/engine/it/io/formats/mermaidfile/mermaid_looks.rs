//! What a Mermaid flowchart looks like as a drawing and what DiaCraft writes of one back: the upright cylinder.

use diacraft_engine::Session;
use serde_json::json;

use crate::support::native_common::Dir;
use crate::support::opened::{Opened, assert_near};
use crate::{blank_session, run};

fn open(text: &str) -> Opened {
    Opened::file("t.mmd", text.as_bytes())
}

/// The name of the master of the shape `id`, empty for a shape with none.
fn master_of(o: &Opened, id: u32) -> String {
    let master = o.shape(id).master.and_then(|master| o.doc().master(master));
    master.and_then(|master| master.name_u.as_deref()).unwrap_or_default().to_owned()
}

/// The name of the master of the shape called `name`.
fn master(o: &Opened, name: &str) -> String {
    master_of(o, o.node(name))
}

/// The name the master `id` of the catalogue goes by.
fn called(id: &str) -> &'static str {
    diacraft_engine::stencil::find_master(id).unwrap().name
}

fn text(o: &Opened, name: &str) -> String {
    let lines: Vec<String> = o.paragraphs(o.node(name)).into_iter().map(|paragraph| paragraph.1).collect();
    lines.join("\n")
}

/// The page of `s` exported as a flowchart.
fn exported(s: &mut Session) -> String {
    let dir = Dir::new();
    run(s, "file.export", json!({"path": dir.path("flow.mmd")}));
    String::from_utf8(dir.read("flow.mmd")).unwrap()
}

/// Every name a cylinder is asked for by that stands upright, and every one for a cylinder that lies on its side.
#[test]
fn an_upright_cylinder_is_a_can_and_a_lying_one_a_database() {
    let o = open(
        "flowchart TD\nA[(Orders)]\nB@{ shape: cyl }\nC@{ shape: db }\nD@{ shape: h-cyl }\nE@{ shape: das }\nF@{ shape: lin-cyl }\nG@{ shape: disk }\nH@{ shape: horizontal-cylinder }",
    );
    for (name, id) in [("A", "can"), ("B", "can"), ("C", "can"), ("D", "database"), ("E", "database"), ("F", "can"), ("G", "can"), ("H", "database")]
    {
        assert_eq!(master(&o, name), called(id), "{name}");
    }
    assert_eq!(text(&o, "A"), "Orders");
    assert_eq!(o.cases("mermaid_shape_approximated"), ["h-cyl", "das", "lin-cyl", "disk", "horizontal-cylinder"]);
}

/// The top face of a cylinder stands over the upper part of its box, so a tall label asks for a taller cylinder than a box of the same words.
#[test]
fn the_label_of_an_upright_cylinder_stands_under_its_face() {
    let words = "one<br>two<br>three<br>four<br>five<br>six<br>seven<br>eight";
    let o = open(&format!("flowchart LR\nA[({words})]\nB[{words}]"));
    assert_eq!(master(&o, "A"), called("can"));
    assert_near("height", o.num(o.node("A"), "Height"), o.num(o.node("B"), "Height") / 0.6);
    let short = open("flowchart LR\nA[(x)]");
    assert_eq!((short.num(short.node("A"), "Width"), short.num(short.node("A"), "Height")), (1.0, 0.75));
}

/// The top face is a member of the group, and a style of the node reaches it as it reaches the body.
#[test]
fn a_style_of_an_upright_cylinder_reaches_its_face() {
    let o = open("flowchart LR\nA[(x)]\nstyle A fill:#ff0000,stroke:#0000ff,stroke-width:4px,stroke-dasharray:5");
    let body = o.node("A");
    let face = o.shape(body).children.get(0).unwrap().id;
    for cell in ["LineColor", "LineWeight", "LinePattern"] {
        assert_eq!(o.text_cell(face, cell), o.text_cell(body, cell), "{cell}");
    }
    let none = open("flowchart LR\nA[(x)]\nstyle A fill:none");
    let body = none.node("A");
    let face = none.shape(body).children.get(0).unwrap().id;
    assert_eq!(none.num(face, "FillPattern"), 0.0);
}

/// A fill that is half clear gives the top face of a cylinder the transparency of its body.
#[test]
fn a_half_clear_fill_of_a_cylinder_reaches_its_face() {
    let o = open("flowchart LR\nA[(x)]\nstyle A fill:#ff000080");
    let body = o.node("A");
    let face = o.shape(body).children.get(0).unwrap().id;
    assert_eq!(o.num(face, "FillForegndTrans"), o.num(body, "FillForegndTrans"));
}

/// An upright cylinder is written in brackets, a lying one with the name that opens as a lying one.
#[test]
fn each_cylinder_master_is_written_so_that_it_opens_as_the_same() {
    let mut s = blank_session();
    for (place, (name, words)) in [("can", "up"), ("database", "flat"), ("flowchart-misc.database", "misc")].into_iter().enumerate() {
        let at = 2.0 + 2.0 * place as f64;
        let id = run(&mut s, "shape.drop", json!({"master": name, "page": 1, "x": at, "y": 5.0}))["id"].clone();
        run(&mut s, "shape.set_text", json!({"id": id, "text": words}));
    }
    let written = exported(&mut s);
    assert!(written.contains("[(\"up\")]"), "{written}");
    assert!(written.contains("@{ shape: h-cyl, label: \"flat\" }"), "{written}");
    assert!(written.contains("@{ shape: h-cyl, label: \"misc\" }"), "{written}");
    let o = open(&written);
    let masters: Vec<String> = o.nodes().into_iter().map(|id| master_of(&o, id)).collect();
    assert_eq!(masters, [called("can"), called("database"), called("database")]);
}

/// The words of the only connector of `o`.
fn link_text(o: &Opened) -> String {
    let lines: Vec<String> = o.paragraphs(o.connectors()[0]).into_iter().map(|paragraph| paragraph.1).collect();
    lines.join("\n")
}

/// A label is shown as HTML, so a character reference in it is the character it names: the named ones, and the numbers.
#[test]
fn a_label_reads_html_character_references() {
    let o = open(
        "flowchart LR\nA[\"a &lt; b &gt; c &amp; d &quot;e&quot; f&nbsp;g &#39;h&#39; &#x41; &#65; &copy;\"]\nB[\"a & b; c &nope; d &amp e\"]\nC[x] -->|\"y &lt; z\"| D[\"&#x110000;&#0;.\"]",
    );
    assert_eq!(text(&o, "A"), "a < b > c & d \"e\" f\u{a0}g 'h' A A \u{a9}");
    assert_eq!(text(&o, "B"), "a & b; c &nope; d &amp e");
    assert_eq!(link_text(&o), "y < z");
    assert_eq!(text(&o, "D"), "\u{fffd}.");
    assert_eq!(o.count("mermaid_entity_unknown"), 0);
}

/// The HTML tags that mark words are left out and their text stays, `<p>` begins a line, and the look that is lost is counted once for each label.
#[test]
fn a_label_leaves_out_simple_html_tags() {
    let o = open(
        "flowchart LR\nA[\"<b>b</b> <i>i</i> <strong>s</strong> <em>e</em> <code>c</code> <small>m</small> <span style='color:red' title='a>b'>p</span> <font color='#f00'>f</font>\"]\nB[\"<p>one</p><p>two</p>\"]\nC[\"x<img src=y>\"]\nD[\"&lt;b&gt;z\"]\nE[\"<B>u</B >\"]",
    );
    assert_eq!(text(&o, "A"), "b i s e c m p f");
    assert_eq!(text(&o, "B"), "one\ntwo");
    assert_eq!(text(&o, "C"), "x<img src=y>");
    assert_eq!(text(&o, "D"), "<b>z");
    assert_eq!(text(&o, "E"), "u");
    assert_eq!(o.cases("mermaid_label_format_dropped"), ["A", "E"]);
    assert_eq!(o.count("mermaid_label_format_dropped"), 2);
    assert_eq!(o.cases("mermaid_label_markup_as_text"), ["C"]);
}

/// Words that look like a reference or a tag stay those words through a save and an open, as a flowchart and as a drawing.
#[test]
fn a_label_that_looks_like_markup_opens_as_it_was_written() {
    let words = ["&lt;", "<b>", "&#39;", "a<br>b", "<p>x</p>", "&amp;amp;", "#39;", "&#x41;", "</i>", "a & b;"];
    let mut s = blank_session();
    for (place, words) in words.iter().enumerate() {
        let at = 1.0 + 0.7 * place as f64;
        let id = run(&mut s, "shape.drop", json!({"master": "process", "page": 1, "x": at, "y": 5.0}))["id"].clone();
        run(&mut s, "shape.set_text", json!({"id": id, "text": words}));
    }
    let flowchart = open(&exported(&mut s));
    let dir = Dir::new();
    run(&mut s, "file.save_as", json!({"path": dir.path("words.vsdx")}));
    let drawing = Opened::file("words.vsdx", &dir.read("words.vsdx"));
    for (opened, way) in [(&flowchart, "flowchart"), (&drawing, "drawing")] {
        let found: Vec<String> = opened
            .nodes()
            .into_iter()
            .map(|id| opened.paragraphs(id).into_iter().map(|paragraph| paragraph.1).collect::<Vec<_>>().join("\n"))
            .collect();
        assert_eq!(found, words, "{way}");
    }
}
