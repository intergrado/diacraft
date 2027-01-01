//! The drawing a Mermaid sequence diagram opens as: the test vectors that end in shapes, cells and glue. The reader's own tests (`crates/mermaid`) hold the syntax and the
//! limits, and the numbers of the plan have tests of their own.

use diacraft_doc::{CellAddr, Owner, Resolver, RowKey, SheetRef, alt_text};
use diacraft_engine::Session;
use diacraft_engine::external::Kind;
use serde_json::json;

use crate::io::formats::drawiofile::drawio_paste::{paste, shapes_of, words_of};
use crate::support::native_common::Dir;
use crate::support::opened::{Opened, assert_near, assert_white_space};
use crate::{blank_session, run};

const LIFELINE: &str = "uml-sequence.lifeline";
const ACTOR: &str = "uml-sequence.actor-lifeline";
const ACTIVATION: &str = "uml-sequence.activation";
const MESSAGE: &str = "uml-sequence.message";
const REPLY: &str = "uml-sequence.reply-message";
const ASYNC: &str = "uml-sequence.async-message";
const SELF_MESSAGE: &str = "uml-sequence.self-message";
const NOTE: &str = "uml-sequence.note";
const LOOP_FRAGMENT: &str = "uml-sequence.loop-fragment";
const OPTIONAL_FRAGMENT: &str = "uml-sequence.optional-fragment";
const ALTERNATIVE_FRAGMENT: &str = "uml-sequence.alternative-fragment";
const OTHER_FRAGMENT: &str = "uml-sequence.other-fragment";
const OPERAND: &str = "uml-sequence.interaction-operand";

/// Half a bar of the US size, 1/8 in (3 mm on a metric page), and the width of a self message's loop, in inches.
const HALF_BAR: f64 = 0.0625;
const LOOP: f64 = 5.0 / 25.4;
/// The tag of a fragment is 20 mm wide, a left edge stands this far and 0.05 left of the first lifeline at it or right of it, and the guard of a fragment with no parts is 21 mm right of the edge.
const TAG: f64 = 20.0 / 25.4;
const CLEAR: f64 = TAG + 0.05;
const BESIDE_TAG: f64 = 21.0 / 25.4;

const NESTED: &str = "sequenceDiagram\nloop o\nalt i\nA->>B: x\nelse j\nA->>B: y\nend\nend";

/// What is held of a shape: its places, its text and what its ends are glued to.
type Drawn = (Vec<f64>, String, Vec<(String, usize, u32)>);

fn open(text: &str) -> Opened {
    Opened::file("t.mmd", text.as_bytes())
}

/// The id of the master `id` of the catalogue that the shape `shape` is an instance of, `""` for a shape with none.
fn master(o: &Opened, shape: u32) -> &'static str {
    let name = o.shape(shape).master.and_then(|master| o.doc().master(master)).and_then(|master| master.name_u.clone());
    let all = [
        LIFELINE,
        ACTOR,
        ACTIVATION,
        MESSAGE,
        REPLY,
        ASYNC,
        SELF_MESSAGE,
        NOTE,
        LOOP_FRAGMENT,
        OPTIONAL_FRAGMENT,
        ALTERNATIVE_FRAGMENT,
        OTHER_FRAGMENT,
        OPERAND,
    ];
    all.into_iter().find(|id| name.as_deref() == Some(diacraft_engine::stencil::find_master(id).unwrap().name)).unwrap_or_default()
}

fn ids(o: &Opened) -> Vec<u32> {
    o.shapes().map(|shape| shape.id).collect()
}

fn of(o: &Opened, masters: &[&str]) -> Vec<u32> {
    ids(o).into_iter().filter(|id| masters.contains(&master(o, *id))).collect()
}

fn lifelines(o: &Opened) -> Vec<u32> {
    of(o, &[LIFELINE, ACTOR])
}

fn messages(o: &Opened) -> Vec<u32> {
    of(o, &[MESSAGE, REPLY, ASYNC, SELF_MESSAGE])
}

fn bars(o: &Opened) -> Vec<u32> {
    of(o, &[ACTIVATION])
}

fn text(o: &Opened, id: u32) -> String {
    o.paragraphs(id).into_iter().map(|paragraph| paragraph.1).collect::<Vec<_>>().join("\n")
}

fn texts(o: &Opened, ids: &[u32]) -> Vec<String> {
    ids.iter().map(|id| text(o, *id)).collect()
}

/// The lower edge of the first lifeline's head, which every depth is measured down from.
fn zero(o: &Opened) -> f64 {
    let first = lifelines(o)[0];
    o.num(first, "PinY") - o.num(first, "LocPinY")
}

fn depth(o: &Opened, y: f64) -> f64 {
    zero(o) - y
}

/// Where the lifeline of `id` stands, from the first one.
fn across(o: &Opened, x: f64) -> f64 {
    x - o.num(lifelines(o)[0], "PinX")
}

fn line_depths(o: &Opened) -> Vec<f64> {
    messages(o).into_iter().map(|m| depth(o, o.num(m, "BeginY"))).collect()
}

fn assert_depths(o: &Opened, want: &[f64]) {
    let got = line_depths(o);
    assert_eq!(got.len(), want.len(), "{got:?}");
    for (got, want) in got.iter().zip(want) {
        assert_near("a line", *got, *want);
    }
}

fn assert_level(o: &Opened, id: u32) {
    assert_near("a level line", o.num(id, "BeginY"), o.num(id, "EndY"));
}

/// The middle of the text block of a connector, on the page.
fn text_middle(o: &Opened, id: u32) -> (f64, f64) {
    let [pin_x, pin_y, loc_x, loc_y, angle] = ["PinX", "PinY", "LocPinX", "LocPinY", "Angle"].map(|cell| o.num(id, cell));
    let [at_x, at_y, inner_x, inner_y, width, height] =
        ["TxtPinX", "TxtPinY", "TxtLocPinX", "TxtLocPinY", "TxtWidth", "TxtHeight"].map(|cell| o.num(id, cell));
    let (dx, dy) = (at_x - inner_x + width / 2.0 - loc_x, at_y - inner_y + height / 2.0 - loc_y);
    let (sin, cos) = angle.sin_cos();
    (pin_x + dx * cos - dy * sin, pin_y + dx * sin + dy * cos)
}

/// The text of the connector `id` stands level above the middle of its line, its block 0.04 over it.
fn assert_text_above(o: &Opened, id: u32) {
    let (x, y) = text_middle(o, id);
    assert_near("middle of the text", x, (o.num(id, "BeginX") + o.num(id, "EndX")) / 2.0);
    let line = o.num(id, "BeginY");
    assert_near("lower edge of the block", y - o.num(id, "TxtHeight") / 2.0, line + 0.04);
}

/// Whether the connector's end `cell` is glued to point `point` (counted from 0) of `shape`.
fn glued(o: &Opened, connector: u32, cell: &str, shape: u32, point: u32) -> bool {
    o.glue().contains(&(connector, cell.to_owned(), shape, 100 + point))
}

fn connection_points(o: &Opened, shape: u32) -> usize {
    let at = o.doc().find_shape(Owner::Page(1), shape).unwrap();
    let res = Resolver::new(o.doc());
    let sheet = SheetRef::Shape(at);
    res.effective_sections(&sheet, "Connection")
        .unwrap_or_default()
        .iter()
        .map(|key| res.effective_rows(&sheet, key).map_or(0, |rows| rows.len()))
        .sum()
}

#[test]
fn v1_participants_are_lifelines_and_messages_their_masters() {
    let o = open("sequenceDiagram\nA->>B: Hi\nB-->>A: Yes\nA-)B: Bye");
    assert_eq!(o.result["file"]["variant"], "mermaid");
    assert_eq!(o.result["file"]["diagram"], "sequence");
    assert_eq!(o.result["file"]["pages"], 1);
    let shapes = ids(&o);
    let masters: Vec<&str> = shapes.iter().map(|id| master(&o, *id)).collect();
    assert_eq!(masters, [LIFELINE, LIFELINE, MESSAGE, REPLY, ASYNC]);
    assert_eq!(texts(&o, &shapes), ["A", "B", "Hi", "Yes", "Bye"]);
    assert_eq!(o.shape(shapes[0]).name.as_deref(), Some("A"));
    assert_near("B stands right of A", o.num(shapes[1], "PinX") - o.num(shapes[0], "PinX"), 1.5);
    assert_eq!(o.result["imported"]["notes"], json!([]));
    assert_depths(&o, &[0.5, 1.0, 1.5]);
    for message in messages(&o) {
        assert_level(&o, message);
        assert_text_above(&o, message);
    }
}

/// A lifeline takes its messages with it and their text stays above them.
#[test]
fn v3_moving_a_lifeline_takes_the_messages_and_their_text_along() {
    let mut o = open("sequenceDiagram\nA->>B: Hi\nB-->>A: Yes\nA-)B: Bye");
    let [a, b] = lifelines(&o)[..] else { panic!("two lifelines") };
    let first = messages(&o)[0];
    assert!(glued(&o, first, "BeginX", a, 1), "{:?}", o.glue());
    assert!(glued(&o, first, "EndX", b, 1), "{:?}", o.glue());
    let by = json!({"ids": [b], "dx": 1.0, "dy": 0.0});
    run(&mut o.s, "shape.move", by.clone());
    run(&mut o.s, "edit.undo", json!({}));
    run(&mut o.s, "shape.move", by);
    for message in messages(&o) {
        assert_level(&o, message);
    }
    assert_near("ends at B", o.num(first, "EndX"), o.num(b, "PinX"));
    assert_text_above(&o, first);
    let reply = messages(&o)[1];
    assert_near("starts at B", o.num(reply, "BeginX"), o.num(b, "PinX"));
    assert_text_above(&o, reply);
}

#[test]
fn v4_columns_stand_in_the_order_participants_are_first_named() {
    let o = open("sequenceDiagram\nparticipant Bob\nactor A as Alice<br>Smith\nBob->>A: Hi\nA->>Alice Jones: Hi");
    let columns = lifelines(&o);
    let names: Vec<&str> = columns.iter().map(|id| o.shape(*id).name.as_deref().unwrap_or_default()).collect();
    assert_eq!(names, ["Bob", "A", "Alice Jones"]);
    assert_eq!(columns.iter().map(|id| master(&o, *id)).collect::<Vec<_>>(), [LIFELINE, ACTOR, LIFELINE]);
    assert_eq!(text(&o, columns[1]), "Alice\nSmith");
    assert!(o.num(columns[0], "PinX") < o.num(columns[1], "PinX") && o.num(columns[1], "PinX") < o.num(columns[2], "PinX"));
}

#[test]
fn v6_each_arrow_is_its_master_and_its_line_ends() {
    let arrows = ["->>", "-->>", "->", "-->", "-)", "--)", "-x", "--x", "<<->>", "<<-->>"];
    let statements: String = arrows.iter().map(|arrow| format!("A{arrow}B:x\n")).collect();
    let o = open(&format!("sequenceDiagram\n{statements}"));
    let got: Vec<(f64, f64, f64)> =
        messages(&o).into_iter().map(|m| (o.num(m, "BeginArrow"), o.num(m, "EndArrow"), o.num(m, "LinePattern"))).collect();
    let ends = [(0.0, 4.0), (0.0, 3.0), (0.0, 0.0), (0.0, 0.0), (0.0, 3.0), (0.0, 3.0), (0.0, 23.0), (0.0, 23.0), (4.0, 4.0), (3.0, 3.0)];
    let want: Vec<(f64, f64, f64)> =
        ends.iter().enumerate().map(|(place, (begin, end))| (*begin, *end, if place % 2 == 0 { 1.0 } else { 2.0 })).collect();
    assert_eq!(got, want);
    assert_eq!(o.count("mermaid_arrow_approximated"), 2);
    assert_eq!(o.cases("mermaid_arrow_approximated"), ["-x", "--x"]);
}

#[test]
fn v9_a_second_bar_stands_on_the_first_and_the_messages_on_its_left_edge() {
    let o = open("sequenceDiagram\nA->>+J: 1\nA->>+J: 2\nJ-->>-A: 3\nJ-->>-A: 4");
    let j = lifelines(&o)[1];
    let [one, two] = bars(&o)[..] else { panic!("{:?}", bars(&o)) };
    assert_depths(&o, &[0.5, 1.0, 1.5, 2.0]);
    let j_x = o.num(j, "PinX");
    for (bar, start, end, middle) in [(one, 0.5, 2.0, 0.0), (two, 1.0, 1.5, HALF_BAR)] {
        assert_near("start", depth(&o, o.num(bar, "EndY")), start);
        assert_near("end", depth(&o, o.num(bar, "BeginY")), end);
        assert_near("middle", o.num(bar, "BeginX"), j_x + middle);
        assert_near("middle at the top", o.num(bar, "EndX"), j_x + middle);
        assert_near("an eighth of an inch wide", o.num(bar, "Height"), 2.0 * HALF_BAR);
    }
    assert!(glued(&o, one, "EndX", j, 1), "the bar's top at depth 0.5: {:?}", o.glue());
    assert!(glued(&o, one, "BeginX", j, 7), "its lower end at depth 2: {:?}", o.glue());
    // Pairs of the first bar, the right side even: the pair of depth 0.25·j below its top is at index 2·j.
    assert!(glued(&o, two, "EndX", one, 4), "{:?}", o.glue());
    assert!(glued(&o, two, "BeginX", one, 8), "{:?}", o.glue());
    let [first, second, third, fourth] = messages(&o)[..] else { panic!("four messages") };
    for (message, cell, pair) in [(first, "EndX", 1), (second, "EndX", 5), (third, "BeginX", 9), (fourth, "BeginX", 13)] {
        assert!(glued(&o, message, cell, one, pair), "{message} {cell}: {:?}", o.glue());
        assert_near("the left edge", o.num(message, cell), j_x - HALF_BAR);
    }
    assert_near("on the right of J's bar", across(&o, j_x), 1.5);
}

/// A bar by its own statements.
#[test]
fn v10_activate_and_deactivate_give_a_bar_and_a_stray_activation_is_counted() {
    let o = open("sequenceDiagram\nA->>B: 1\nactivate B\ndeactivate B\nB->>A: 2");
    let [bar] = bars(&o)[..] else { panic!("one bar") };
    assert_near("start", depth(&o, o.num(bar, "EndY")), 0.5);
    assert_near("end", depth(&o, o.num(bar, "BeginY")), 0.75);
    assert_depths(&o, &[0.5, 1.25]);

    let stray = open("sequenceDiagram\nA->>B: 1\nactivate Z");
    assert_eq!(lifelines(&stray).len(), 2);
    assert_eq!(stray.count("mermaid_activation_ignored"), 1);
    assert_eq!(stray.cases("mermaid_activation_ignored"), ["Z"]);
}

/// The messages meet the bar at its left edge, which a `+` opens.
#[test]
fn v8_a_bar_is_in_the_middle_of_its_lifeline_and_messages_meet_its_edge() {
    let o = open("sequenceDiagram\nA->>+J: Hello\nJ-->>-A: Great");
    let [bar] = bars(&o)[..] else { panic!("one bar") };
    let j = lifelines(&o)[1];
    assert_near("in the middle of J", o.num(bar, "BeginX"), o.num(j, "PinX"));
    let [hello, great] = messages(&o)[..] else { panic!("two messages") };
    assert_near("meets the left edge", across(&o, o.num(hello, "EndX")), 1.5 - HALF_BAR);
    assert_near("leaves the left edge", across(&o, o.num(great, "BeginX")), 1.5 - HALF_BAR);
    assert_eq!(master(&o, great), REPLY);
    assert_text_above(&o, great);
}

#[test]
fn v11_a_message_to_its_own_sender_is_a_self_message_with_its_text_beside_the_loop() {
    let o = open("sequenceDiagram\nA->>B: 1\nB->>B: think\nB->>A: 2");
    let b = lifelines(&o)[1];
    let [first, own, last] = messages(&o)[..] else { panic!("three messages") };
    assert_eq!(master(&o, own), SELF_MESSAGE);
    assert_near("starts", depth(&o, o.num(own, "BeginY")), 0.75);
    assert_near("ends", depth(&o, o.num(own, "EndY")), 1.0);
    assert_near("on B", o.num(own, "BeginX"), o.num(b, "PinX"));
    assert_near("on B", o.num(own, "EndX"), o.num(b, "PinX"));
    assert!(glued(&o, own, "BeginX", b, 2), "{:?}", o.glue());
    assert!(glued(&o, own, "EndX", b, 3), "{:?}", o.glue());
    let (x, y) = text_middle(&o, own);
    assert_near("text starts right of the loop", x - o.num(own, "TxtWidth") / 2.0, o.num(b, "PinX") + LOOP + 0.05);
    assert_near("at the middle of the loop", y, (o.num(own, "BeginY") + o.num(own, "EndY")) / 2.0);
    assert_depths(&o, &[0.5, 0.75, 1.5]);
    assert_level(&o, first);
    assert_level(&o, last);
}

#[test]
fn v12_notes_stand_in_their_rows_beside_and_over_the_lifelines() {
    let o = open("sequenceDiagram\nA->>J: 1\nNote right of J: Text\nJ->>A: 2\nNote over A,J: Both");
    let j = lifelines(&o)[1];
    let [beside, over] = of(&o, &[NOTE])[..] else { panic!("two notes") };
    assert_eq!((text(&o, beside).as_str(), text(&o, over).as_str()), ("Text", "Both"));
    let [left, bottom, _, top] = o.bounds(beside);
    assert_near("top", depth(&o, top), 0.6);
    assert_near("lower edge", depth(&o, bottom), 0.95);
    assert_near("left edge", left, o.num(j, "PinX") + 0.2);
    assert_near("width", o.num(over, "Width"), 2.0);
    assert_near("middle", across(&o, o.num(over, "PinX")), 0.75);
    assert_near("8 points", o.letter(beside, "Size").parse().unwrap(), 8.0 / 72.0);
    assert_depths(&o, &[0.5, 1.25]);
}

#[test]
fn v13_numbers_stand_before_the_texts() {
    let o = open("sequenceDiagram\nautonumber\nA->>B: x\nautonumber 10 5\nA->>B:\nautonumber off\nA->>B: y\nautonumber\nA->>B: z");
    assert_eq!(texts(&o, &messages(&o)), ["1. x", "10.", "y", "20. z"]);
    let fine = open("sequenceDiagram\nautonumber 1 .1\nA->>B:\nA->>B:");
    assert_eq!(texts(&fine, &messages(&fine)), ["1.", "1.1."]);
}

#[test]
fn v21_a_pasted_diagram_is_one_undo_step_and_prose_stays_text() {
    let content = shapes_of(Kind::Text, b"sequenceDiagram\nA->>B: Hi\nB-->>A: Yes\nA-)B: Bye");
    let mut s = blank_session();
    let ids = paste(&mut s, &content, json!({"page": 1}));
    assert_eq!(ids.len(), 5);
    assert_eq!(s.history().unwrap().undo_len(), 1);
    let doc = s.document().unwrap();
    assert!(ids.iter().any(|&id| words_of(doc, 1, id) == "Yes"));
    assert!(!doc.page(1).unwrap().connects.is_empty());
}

#[test]
fn v22_a_type_and_a_link_are_counted_and_no_address_is_kept() {
    let o = open("sequenceDiagram\nparticipant D@{ \"type\": \"database\", \"alias\": \"Store\" }\nlink D: Docs @ https://example.com\nD->>D: x");
    let [store] = lifelines(&o)[..] else { panic!("one lifeline") };
    assert_eq!(text(&o, store), "Store");
    assert_eq!(o.cases("mermaid_participant_type_ignored"), ["database"]);
    assert_eq!(o.cases("mermaid_click_ignored"), ["D"]);
    assert!(!format!("{:?}", o.doc().pages.get(0).unwrap()).contains("example.com"));
}

#[test]
fn v25_long_lifelines_take_the_points_they_need() {
    let o = open(&format!("sequenceDiagram\n{}", "A->>B:\n".repeat(200)));
    let [a, b] = lifelines(&o)[..] else { panic!("two lifelines") };
    assert_eq!(o.glue().len(), 400);
    assert_eq!((connection_points(&o, a), connection_points(&o, b)), (200, 200));
    assert_near("the last line", *line_depths(&o).last().unwrap(), 50.0);

    let long = open(&format!("sequenceDiagram\n{}", "A->>B:\n".repeat(400)));
    assert_eq!(long.count("mermaid_end_not_glued"), 288);
    assert_eq!(long.glue().len(), 512);
    for message in messages(&long) {
        assert_level(&long, message);
    }
}

/// The places, texts and glue of a drawing, as a saved and reopened copy of it has to have them.
fn drawn(o: &Opened) -> Vec<Drawn> {
    let order = ids(o);
    order
        .iter()
        .map(|&id| {
            let cells =
                if o.shape(id).sheet.cell("BeginX").is_some() { ["BeginX", "BeginY", "EndX", "EndY"] } else { ["PinX", "PinY", "Width", "Height"] };
            let places = cells.map(|cell| (o.num(id, cell) * 1000.0).round() / 1000.0).to_vec();
            let mut glue: Vec<(String, usize, u32)> = o
                .glue()
                .into_iter()
                .filter(|(connector, ..)| *connector == id)
                .map(|(_, cell, shape, part)| (cell, order.iter().position(|other| *other == shape).unwrap(), part))
                .collect();
            glue.sort();
            (places, text(o, id), glue)
        })
        .collect()
}

#[test]
fn v26_a_saved_drawing_opens_with_the_same_places_texts_and_glue() {
    for source in [
        "sequenceDiagram\nA->>+J: 1\nA->>+J: 2\nJ-->>-A: 3\nJ-->>-A: 4",
        "sequenceDiagram\nalt is sick\nB->>A: no\nelse is well\nB->>A: yes\nend",
        NESTED,
    ] {
        let mut o = open(source);
        let before = drawn(&o);
        for extension in ["vsdx", "odg", "diacraft"] {
            let dir = Dir::new();
            let path = dir.path(&format!("copy.{extension}"));
            run(&mut o.s, "file.save_as", json!({"path": path}));
            let reopened = Opened::file(&format!("copy.{extension}"), &std::fs::read(&path).unwrap());
            assert_eq!(drawn(&reopened), before, "{extension}");
        }
    }
}

#[test]
fn v27_texts_are_two_lines_in_eight_points_where_the_source_breaks_them() {
    let o = open("sequenceDiagram\nA->>B:wrap: one<br>two");
    let [message] = messages(&o)[..] else { panic!("one message") };
    assert_eq!(text(&o, message), "one\ntwo");
    assert_near("8 points", o.letter(message, "Size").parse().unwrap(), 8.0 / 72.0);
    assert_eq!(o.count("mermaid_wrap_ignored"), 1);
    // Each of the two prefixes is taken off and counted.
    let both = open("sequenceDiagram\nA->>B:wrap: one<br>two\nNote over A:nowrap: n");
    assert_eq!(text(&both, of(&both, &[NOTE])[0]), "n");
    assert_eq!(both.count("mermaid_wrap_ignored"), 2);
}

/// A mistake is refused with its line and the drawing that was open stays.
#[test]
fn v28_a_mistake_is_refused_by_its_line() {
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    let before = s.document().unwrap().clone();
    let path = dir.write("t.mmd", b"sequenceDiagram\nA->>B: x\nstateX");
    let error = s.execute("file.open", &json!({"path": path})).unwrap_err().to_string();
    assert!(error.contains("t.mmd is a Mermaid sequence diagram DiaCraft cannot read: line 3:"), "{error}");
    assert_eq!(s.document(), Some(&before));
    let path = dir.write("case.mmd", b"sequencediagram\nA->>B: x");
    let error = s.execute("file.open", &json!({"path": path})).unwrap_err().to_string();
    assert!(error.contains("case.mmd is a Mermaid sequence diagram DiaCraft cannot read: line 1:"), "{error}");
}

/// A header alone is the drawing a person starts with.
#[test]
fn a_header_alone_opens_an_empty_drawing() {
    let o = open("sequenceDiagram");
    assert_eq!((o.doc().pages.len(), o.shapes().count()), (1, 0));
    assert_eq!(o.result["file"]["diagram"], "sequence");
}

#[test]
fn v30_the_title_for_a_reader_is_the_alt_text_and_configuration_is_counted() {
    let o = open("---\nconfig:\n  mirrorActors: false\n---\nsequenceDiagram\naccTitle: T\nA->>B: x");
    let resolver = Resolver::new(o.doc());
    assert_eq!(alt_text::read(&resolver, &SheetRef::Page(1)).title.text, "T");
    assert_eq!(lifelines(&o).len(), 2);
    assert_eq!(o.cases("mermaid_config_ignored"), ["config"]);
    assert_eq!(o.count("mermaid_config_ignored"), 1);
}

#[test]
fn v32_heads_are_as_tall_as_the_tallest_and_a_long_text_widens_the_gap() {
    let o = open("sequenceDiagram\nparticipant A as One<br>Two<br>Three\nparticipant B\nA->>B: a message of some thirty characters or so");
    let [a, b] = lifelines(&o)[..] else { panic!("two lifelines") };
    assert_near("one height", o.num(a, "Height"), o.num(b, "Height"));
    assert_near("lower edges level", o.num(a, "PinY") - o.num(a, "LocPinY"), o.num(b, "PinY") - o.num(b, "LocPinY"));
    assert!(o.num(a, "Height") > 0.5, "{}", o.num(a, "Height"));
    let message = messages(&o)[0];
    let width = o.num(b, "PinX") - o.num(a, "PinX") - 0.5;
    assert!(width > 1.0, "{width}");
    assert!(o.num(message, "TxtWidth") + 1.0e-6 >= width, "the line is at least as wide as the text");
}

#[test]
fn v33_the_page_is_half_an_inch_round_the_drawing() {
    let o = open("sequenceDiagram\nA->>B: Hi\nB-->>A: Yes\nA-)B: Bye");
    let [a, b] = lifelines(&o)[..] else { panic!("two lifelines") };
    let [left, low, _, top] = o.bounds(a);
    let [_, _, right, _] = o.bounds(b);
    // The stem goes 1.75 under the head.
    assert_white_space("V33", &[[left, low - 1.75, right, top]], [o.page("PageWidth"), o.page("PageHeight")]);
}

/// The stem of each lifeline ends at the foot of the diagram.
#[test]
fn a_lifelines_stem_ends_at_the_foot() {
    let o = open("sequenceDiagram\nA->>B: Hi\nB-->>A: Yes\nA-)B: Bye");
    for lifeline in lifelines(&o) {
        let at = CellAddr::in_row("Control", None, RowKey::name("Row_1"), "Y");
        assert_near("stem", o.cell(lifeline, &at).parse().unwrap(), -1.75);
    }
}

fn frames(o: &Opened) -> Vec<u32> {
    of(o, &[LOOP_FRAGMENT, OPTIONAL_FRAGMENT, ALTERNATIVE_FRAGMENT, OTHER_FRAGMENT])
}

/// Each frame's box as depths and distances across: left, top, right, lower edge.
fn frame_box(o: &Opened, id: u32) -> [f64; 4] {
    let [left, low, right, top] = o.bounds(id);
    [across(o, left), depth(o, top), across(o, right), depth(o, low)]
}

fn assert_box(o: &Opened, id: u32, want: [f64; 4]) {
    let got = frame_box(o, id);
    for ((got, want), side) in got.iter().zip(want).zip(["left", "top", "right", "lower edge"]) {
        assert!((got - want).abs() < 1.0e-5, "{side} of {id}: {got}, not {want}");
    }
}

/// The text of the member `Tag` of a fragment that is a group.
fn tag(o: &Opened, id: u32) -> String {
    let words = o.shape(id).children.iter().filter_map(|member| member.text.as_ref());
    words
        .flat_map(|text| text.parts.iter())
        .filter_map(|part| if let diacraft_doc::TextPart::Chars(chars) = part { Some(chars.as_ref()) } else { None })
        .collect()
}

/// The height of the foot of each lifeline's stem, as its handle holds it.
fn foot(o: &Opened) -> f64 {
    let at = CellAddr::in_row("Control", None, RowKey::name("Row_1"), "Y");
    -o.cell(lifelines(o)[0], &at).parse::<f64>().unwrap()
}

fn list_info(o: &mut Opened, id: u32) -> serde_json::Value {
    run(&mut o.s, "list.info", json!({"id": id, "page": 1}))
}

fn items(info: &serde_json::Value) -> Vec<u32> {
    info["items"].as_array().unwrap().iter().map(|item| u32::try_from(item.as_u64().unwrap()).unwrap()).collect()
}

#[test]
fn v14_a_loop_is_a_loop_fragment_round_its_messages() {
    let o = open("sequenceDiagram\nloop Every minute\nA->>B: x\nend");
    let [frame] = frames(&o)[..] else { panic!("{:?}", frames(&o)) };
    assert_eq!(master(&o, frame), LOOP_FRAGMENT);
    assert_eq!(text(&o, frame), "[Every minute]");
    assert_near("8 points", o.letter(frame, "Size").parse().unwrap(), 8.0 / 72.0);
    assert_box(&o, frame, [-CLEAR, 0.1, 1.85, 0.85]);
    assert_depths(&o, &[0.75]);
    assert_near("foot", foot(&o), 1.25);
    assert_eq!(o.count("mermaid_block_undrawn"), 0);
    assert_eq!(o.shapes().next().map(|shape| shape.id), Some(frame), "the frame is behind everything");
}

#[test]
fn v15_an_alternative_is_a_list_of_operands_that_an_edit_leaves_where_they_stand() {
    let mut o = open("sequenceDiagram\nalt is sick\nB->>A: no\nelse is well\nB->>A: yes\nend");
    let [frame] = frames(&o)[..] else { panic!("{:?}", frames(&o)) };
    assert_eq!(master(&o, frame), ALTERNATIVE_FRAGMENT);
    assert_eq!(text(&o, frame), "alt");
    assert_box(&o, frame, [-CLEAR, 0.1, 1.85, 1.85]);
    let operands = of(&o, &[OPERAND]);
    assert_eq!(texts(&o, &operands), ["[is sick]", "[is well]"]);
    assert_box(&o, operands[0], [-CLEAR, 0.344_488, 1.85, 1.1]);
    assert_box(&o, operands[1], [-CLEAR, 1.1, 1.85, 1.85]);
    assert_depths(&o, &[1.0, 1.75]);

    let info = list_info(&mut o, frame);
    assert_eq!(info["laid"], json!(true), "{info}");
    assert_eq!(items(&info), operands, "{info}");

    // The guards stand inside their operands and are not cut.
    for operand in &operands {
        let (width, height) = (o.num(*operand, "TxtWidth"), o.num(*operand, "TxtHeight"));
        assert!(width >= 0.4 && height >= 8.0 / 72.0 + 8.0 / 72.0 - 1.0e-6, "the guard of {operand} has {width} by {height}");
    }

    // A drag of the top edge is given back, and the list is laid out: nothing moves.
    let before = drawn(&o);
    let [left, low, right, top] = o.bounds(frame);
    run(&mut o.s, "shape.resize", json!({"id": frame, "page": 1, "x": left, "y": low, "width": right - left, "height": top - low + 0.5}));
    assert_eq!(drawn(&o), before);
}

#[test]
fn v16_each_block_is_its_fragment_and_a_divided_one_is_a_list() {
    let par = open("sequenceDiagram\npar [one]\nA->>B: x\nand [two]\nA->>B: y\nend");
    let [list] = frames(&par)[..] else { panic!("{:?}", frames(&par)) };
    assert_eq!(master(&par, list), ALTERNATIVE_FRAGMENT);
    assert_eq!(text(&par, list), "par");
    assert_eq!(texts(&par, &of(&par, &[OPERAND])), ["[one]", "[two]"]);

    let critical = open("sequenceDiagram\ncritical c\nA->>B: x\nend");
    let [frame] = frames(&critical)[..] else { panic!("{:?}", frames(&critical)) };
    assert_eq!(master(&critical, frame), OTHER_FRAGMENT);
    assert_eq!(text(&critical, frame), "[c]");
    assert_eq!(tag(&critical, frame), "critical");

    let rest = open("sequenceDiagram\nopt a\nA->>B: x\nend\nbreak b\nA->>B: y\nend\npar p\nA->>B: z\nend\nalt\nA->>B: w\nend");
    let found: Vec<&str> = frames(&rest).iter().map(|id| master(&rest, *id)).collect();
    assert_eq!(found, [OPTIONAL_FRAGMENT, OTHER_FRAGMENT, OTHER_FRAGMENT, ALTERNATIVE_FRAGMENT]);
    let ids = frames(&rest);
    assert_eq!((tag(&rest, ids[1]).as_str(), tag(&rest, ids[2]).as_str()), ("break", "par"));
    assert_eq!(texts(&rest, &ids), ["[a]", "[b]", "[p]", "alt"]);
    let [operand] = of(&rest, &[OPERAND])[..] else { panic!("one operand for an alt with no else") };
    assert_eq!(text(&rest, operand), "");
    assert!(rest.shape(operand).text.is_some(), "the master's placeholder is not shown");

    let dir = Dir::new();
    let mut s = Session::isolated();
    let path = dir.write("t.mmd", b"sequenceDiagram\nloop a\nelse b\nend");
    let error = s.execute("file.open", &json!({"path": path})).unwrap_err().to_string();
    assert!(error.contains("line 3:"), "{error}");
}

/// A block with nothing in it is a frame with its tag, and a block with no text has an empty guard.
#[test]
fn an_empty_block_is_a_frame_with_an_empty_guard() {
    let o = open("sequenceDiagram\nparticipant A\nloop\nend");
    let [frame] = frames(&o)[..] else { panic!("{:?}", frames(&o)) };
    assert_eq!(text(&o, frame), "");
    assert!(o.shape(frame).text.is_some(), "the master's placeholder is not shown");
}

#[test]
fn v17_nested_frames_stand_behind_one_another_and_hold_no_message() {
    let mut o = open(NESTED);
    let [outer, inner] = frames(&o)[..] else { panic!("{:?}", frames(&o)) };
    assert_box(&o, outer, [-CLEAR - 0.15, 0.1, 2.0, frame_box(&o, outer)[3]]);
    let [left, top, right, low] = frame_box(&o, inner);
    assert_near("inside on the left", left, -CLEAR);
    assert_near("inside on the right", right, 1.85);
    assert!(top > 0.1 && low < frame_box(&o, outer)[3], "inside from top to foot");

    let operands = of(&o, &[OPERAND]);
    let mut order = vec![outer, inner];
    order.extend(&operands);
    order.extend(lifelines(&o));
    order.extend(messages(&o));
    assert_eq!(ids(&o), order);
    for id in lifelines(&o).into_iter().chain(messages(&o)) {
        assert!(o.shape(id).sheet.cell("Relationships").is_none(), "{id} is in no frame");
    }

    let before: Vec<(f64, f64)> = messages(&o).iter().map(|id| (o.num(*id, "BeginX"), o.num(*id, "BeginY"))).collect();
    run(&mut o.s, "shape.move", json!({"ids": [outer], "dx": 1.0, "dy": 0.0}));
    let after: Vec<(f64, f64)> = messages(&o).iter().map(|id| (o.num(*id, "BeginX"), o.num(*id, "BeginY"))).collect();
    assert_eq!(after, before);
}

#[test]
fn v29_a_title_stands_over_the_drawing_in_bold_letters() {
    for source in ["sequenceDiagram\ntitle Login\nA->>B: x", "---\ntitle: Login\n---\nsequenceDiagram\nA->>B: x"] {
        let o = open(source);
        let title = *ids(&o).last().unwrap();
        assert_eq!(text(&o, title), "Login", "{source}");
        assert_near("12 points", o.letter(title, "Size").parse().unwrap(), 12.0 / 72.0);
        assert_eq!(o.letter(title, "Style"), "1", "bold");
        assert_near("no line", o.num(title, "LinePattern"), 0.0);
        assert_near("no fill", o.num(title, "FillPattern"), 0.0);
        let [a, b] = lifelines(&o)[..] else { panic!("two lifelines") };
        let [_, low, _, _] = o.bounds(title);
        let [_, _, _, head_top] = o.bounds(a);
        assert_near("0.15 over the heads", low, head_top + 0.15);
        assert_near("in the middle", o.num(title, "PinX"), (o.num(a, "PinX") + o.num(b, "PinX")) / 2.0);
        assert_eq!(o.count("mermaid_title_ignored"), 0);
    }
    let actor = open("sequenceDiagram\nactor A\ntitle T\nA->>B: x");
    let title = *ids(&actor).last().unwrap();
    let [_, _, _, head_top] = actor.bounds(lifelines(&actor)[0]);
    assert_near("0.15 over the figure", actor.bounds(title)[1], head_top + 14.0 / 25.4 + 0.15);
}

/// A title in single or double quotes keeps its apostrophe and its escaped quotes.
#[test]
fn a_quoted_title_keeps_its_apostrophe_and_its_escaped_quotes() {
    for (title, whole) in [("'Owner''s view'", "Owner's view"), ("\"Say \\\"hi\\\"\"", "Say \"hi\"")] {
        let source = format!("---\ntitle: {title}\n---\nsequenceDiagram\nA->>B: x");
        let o = open(&source);
        let shown = *ids(&o).last().unwrap();
        assert_eq!(text(&o, shown), whole, "{source}");
    }
}

/// Blocks nest to 32 levels and no further.
#[test]
fn v24_blocks_nest_to_thirty_two_levels() {
    let nested = |levels: usize| format!("sequenceDiagram\n{}A->>B: x\n{}", "loop\n".repeat(levels), "end\n".repeat(levels));
    let o = open(&nested(32));
    assert_eq!(frames(&o).len(), 32);
    let dir = Dir::new();
    let mut s = Session::isolated();
    let path = dir.write("t.mmd", nested(33).as_bytes());
    let error = s.execute("file.open", &json!({"path": path})).unwrap_err().to_string();
    assert!(error.contains("levels"), "{error}");
}

/// Hostile: 32 levels of `alt`, each with ten `else`.
#[test]
fn thirty_two_levels_of_alternatives_with_ten_parts_each_are_lists() {
    let level = format!("alt g\n{}", "A->>B: m\nelse e\n".repeat(10));
    let source = format!("sequenceDiagram\n{}A->>B: z\n{}", level.repeat(32), "end\n".repeat(32));
    let mut o = open(&source);
    let found = frames(&o);
    assert_eq!(found.len(), 32);
    assert_eq!(of(&o, &[OPERAND]).len(), 32 * 11);
    let outer = found[0];
    let inner = found[31];
    for frame in [outer, inner] {
        let info = list_info(&mut o, frame);
        assert_eq!(info["laid"], json!(true), "{info}");
        assert_eq!(items(&info).len(), 11);
    }
    let width = |o: &Opened, id| o.num(id, "Width");
    assert_near("each holds the next with room", width(&o, outer) - width(&o, inner), 31.0 * 0.3);
}

/// Hostile: the blocks are tied and worked out in one pass, however many they are.
#[test]
fn two_thousand_empty_blocks_cost_no_commit_each() {
    let commits = |blocks: usize| {
        diacraft_calc::work::reset();
        let o = open(&format!("sequenceDiagram\nparticipant A\n{}", "loop\nend\n".repeat(blocks)));
        assert_eq!(frames(&o).len(), blocks);
        diacraft_calc::work::commits()
    };
    let one = commits(1);
    let many = commits(2000);
    assert!(many <= one + 2, "{many} commits for 2,000 blocks, {one} for one");
}

/// The left edge of the block of the guard of `id`, across.
fn guard_at(o: &Opened, id: u32) -> f64 {
    across(o, o.bounds(id)[0] + o.num(id, "TxtPinX") - o.num(id, "TxtLocPinX"))
}

/// The horizontal alignment of the text of `id`: `0` is left.
fn alignment(o: &Opened, id: u32) -> String {
    o.cell(id, &CellAddr::in_row("Paragraph", None, RowKey::Ix(0), "HorzAlign"))
}

/// A guard stands aligned left beside the tag, 0.1 right of a lifeline that comes near where the next one leaves it room, and each part of a list for itself.
#[test]
fn v36_a_guard_stands_clear_of_the_lifelines_where_it_fits() {
    crate::share_the_bundled_faces();
    let short = open("sequenceDiagram\nloop Every minute\nA->>B: x\nend");
    let [frame] = frames(&short)[..] else { panic!("{:?}", frames(&short)) };
    assert_near("0.1 right of A", guard_at(&short, frame), 0.1);
    assert_eq!(alignment(&short, frame), "0");

    let long = open(&format!("sequenceDiagram\nloop {}\nA->>B:\nend", "x".repeat(40)));
    let [frame] = frames(&long)[..] else { panic!("{:?}", frames(&long)) };
    assert_near("beside the tag, where it does not fit", guard_at(&long, frame), frame_box(&long, frame)[0] + BESIDE_TAG);
    assert_eq!(alignment(&long, frame), "0");

    let [five, fifteen, forty] = [5, 15, 40].map(|letters| "x".repeat(letters));
    let list = open(&format!("sequenceDiagram\nalt {five}\nA->>B:\nelse {fifteen}\nA->>B:\nelse {forty}\nA->>B:\nend"));
    let operands = of(&list, &[OPERAND]);
    assert_eq!(operands.len(), 3);
    for (operand, want) in operands.iter().zip([-CLEAR, 0.1, -CLEAR]) {
        assert_near("the guard of a part", guard_at(&list, *operand), want);
        assert_eq!(alignment(&list, *operand), "0");
    }
}

/// No lifeline runs through the box of a tag, in any frame of the diagrams of these tests.
#[test]
fn no_lifeline_crosses_the_tag_of_a_frame() {
    let order_status = "sequenceDiagram\nparticipant Shop as Web shop\nparticipant Gate as API gateway\nparticipant Store as Order service\nShop->>Gate: Place the order\nloop Every minute\nShop->>Gate: Ask for the status\nGate->>Store: Read the status\nStore-->>Gate: Status\nGate-->>Shop: Status\nend\nNote over Gate,Store: The status is kept for one day";
    let sources = [
        NESTED.to_owned(),
        order_status.to_owned(),
        "sequenceDiagram\nloop Every minute\nA->>B: x\nend".to_owned(),
        "sequenceDiagram\nalt is sick\nB->>A: no\nelse is well\nB->>A: yes\nend".to_owned(),
        "sequenceDiagram\npar [one]\nA->>B: x\nand [two]\nA->>B: y\nend".to_owned(),
        "sequenceDiagram\ncritical c\nA->>B: x\nend".to_owned(),
        "sequenceDiagram\nopt a\nA->>B: x\nend\nbreak b\nA->>B: y\nend\npar p\nA->>B: z\nend\nalt\nA->>B: w\nend".to_owned(),
        "sequenceDiagram\nparticipant A\nloop\nend".to_owned(),
        "sequenceDiagram\nparticipant A\nparticipant B\nloop\nloop\nNote left of B: t\nend\nend".to_owned(),
        format!("sequenceDiagram\n{}A->>B: x\n{}", "loop\n".repeat(32), "end\n".repeat(32)),
    ];
    for source in &sources {
        let o = open(source);
        let lines: Vec<f64> = lifelines(&o).iter().map(|id| o.num(*id, "PinX")).collect();
        let found = frames(&o);
        assert!(!found.is_empty(), "{source}");
        for frame in found {
            let left = o.bounds(frame)[0];
            for x in &lines {
                assert!(*x < left - 1.0e-6 || *x > left + TAG, "{source}: a lifeline at {x} crosses the tag that begins at {left}");
            }
        }
    }
}
