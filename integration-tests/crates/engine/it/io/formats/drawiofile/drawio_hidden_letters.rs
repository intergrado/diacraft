//! Letters of size 0 or in a clear colour in a draw.io label, as a page pasted with its markup holds them: not drawn, taking no room, not found,
//! written back as they stood, and kept by a save in every type. Every file here is made in code.

use diacraft_doc::{Owner, TextPart};
use diacraft_engine::Session;
use diacraft_testkit::mxfile::{mxfile, plain_page};
use serde_json::{Value, json};

use crate::io::formats::drawiofile::drawio_paste::words_of;
use crate::run;
use crate::support::native_common::{Dir, opened};

/// The words of [`CODE`].
const CODE_WORDS: &str = "function hidden() { return 1; }";

/// What a paste of a page of code leaves in a label: the words of the code, of no size and clear.
const CODE: &str = "<span style=\"font-size: 0px; color: rgba(0, 0, 0, 0)\">function hidden() { return 1; }</span>";

/// The same with its own size, so that only the colour hides it.
const CLEAR: &str = "<span style=\"color: transparent\">clear words</span>";

/// The code as a block of its own.
const CODE_LINE: &str = "<div style=\"font-size: 0px\">function hidden() {}</div>";

fn escaped(html: &str) -> String {
    html.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// A page of one box for each of `labels`, side by side.
fn file(labels: &[&str]) -> Vec<u8> {
    let cells: String = labels
        .iter()
        .enumerate()
        .map(|(n, label)| {
            format!(
                "<mxCell id=\"{id}\" value=\"{}\" style=\"rounded=0;whiteSpace=wrap;html=1;fontSize=12;\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"{}\" y=\"40\" width=\"200\" height=\"80\" as=\"geometry\"/></mxCell>",
                escaped(label),
                40 + 240 * n,
                id = n + 2
            )
        })
        .collect();
    mxfile(&[plain_page("P", &cells)]).into_bytes()
}

/// `labels`, each with a comment in its markup: such a label is never kept, so a save writes it anew.
fn never_kept(labels: &[&str]) -> Vec<String> {
    labels.iter().map(|label| format!("{label}<!---->")).collect()
}

fn open(dir: &Dir, name: &str, labels: &[&str]) -> Session {
    opened(&dir.write(name, &file(labels)))
}

/// The SVG export of a drawing of `labels`, each time of a file of the same name: two drawings that draw the same are two equal files.
fn picture(labels: &[&str]) -> String {
    let dir = Dir::new();
    let mut s = open(&dir, "page.drawio", labels);
    let path = dir.path("page.svg");
    run(&mut s, "file.export", json!({ "path": path }));
    std::fs::read_to_string(path).unwrap()
}

fn saved(dir: &Dir, s: &mut Session, name: &str) -> (String, Value) {
    let path = dir.path(name);
    let result = run(s, "file.save_as", json!({ "path": path }));
    (path, result)
}

/// The hidden words of the first shape of the drawing, end to end.
fn hidden(s: &Session) -> String {
    let (page, id) = first(s);
    let doc = s.document().unwrap();
    let shape = doc.shape(&doc.find_shape(Owner::Page(page), id).unwrap()).unwrap();
    let parts = shape.text.as_ref().map(|text| text.parts.as_slice()).unwrap_or_default();
    parts.iter().filter_map(|part| if let TextPart::Hidden(words) = part { Some(words.to_string()) } else { None }).collect()
}

/// The first shape of the drawing.
fn first(s: &Session) -> (u32, u32) {
    let page = s.document().unwrap().first_foreground_page().unwrap();
    (page.id, page.shapes.iter().next().unwrap().id)
}

fn words(s: &Session) -> String {
    let (page, id) = first(s);
    words_of(s.document().unwrap(), page, id)
}

fn matches(s: &mut Session, what: &str) -> Vec<(u64, u64)> {
    let found = run(s, "edit.find", json!({ "what": what }));
    found["matches"].as_array().unwrap().iter().map(|m| (m["start"].as_u64().unwrap(), m["end"].as_u64().unwrap())).collect()
}

#[test]
fn hidden_letters_are_not_drawn_and_take_no_room_and_no_line() {
    let plain = picture(&["Start here"]);
    assert_eq!(picture(&[&format!("{CODE}Start here")]), plain, "letters of no size take no width");
    assert_eq!(picture(&[&format!("Start here{CODE}")]), plain);
    assert_eq!(picture(&[&format!("{CLEAR}Start here")]), plain, "a clear colour takes no width either");
    assert_eq!(picture(&[&format!("{CODE_LINE}<div>Start here</div>")]), picture(&["<div>Start here</div>"]), "no line of its own");
}

#[test]
fn a_label_that_holds_nothing_but_hidden_letters_counts_as_empty() {
    let dir = Dir::new();
    assert_eq!(picture(&[CODE]), picture(&[""]));
    let mut s = open(&dir, "find.drawio", &[CODE]);
    assert_eq!(matches(&mut s, "function"), []);
}

#[test]
fn find_looks_in_the_letters_that_show_and_no_others() {
    let dir = Dir::new();
    let mut s = open(&dir, "f.drawio", &[&format!("{CODE}Start {CLEAR}here")]);
    assert_eq!(matches(&mut s, "function"), []);
    assert_eq!(matches(&mut s, "clear"), []);
    // A place counts the letters that show, and words that show as one are found as one.
    assert_eq!(matches(&mut s, "Start"), [(0, 5)]);
    assert_eq!(matches(&mut s, "Start here"), [(0, 10)]);
}

#[test]
fn a_replacement_of_shown_words_leaves_the_hidden_letters_around_them() {
    let dir = Dir::new();
    let mut s = open(&dir, "r.drawio", &[&format!("{CODE}Start here")]);
    run(&mut s, "edit.replace", json!({ "what": "Start", "with": "Stop" }));
    assert_eq!(words(&s), "Stop here");
    assert_eq!(hidden(&s), CODE_WORDS);
}

#[test]
fn a_save_writes_the_hidden_letters_back_and_a_second_save_is_the_same_bytes() {
    let dir = Dir::new();
    let half = "<span style=\"color: rgba(255, 0, 0, 0.5)\">half</span>";
    let labels = never_kept(&[&format!("{CODE}Start {CLEAR}here"), &format!("{half} and whole"), CODE]);
    let mut s = open(&dir, "a.drawio", &labels.iter().map(String::as_str).collect::<Vec<_>>());
    let (one, _) = saved(&dir, &mut s, "one.drawio");
    let written = std::fs::read_to_string(&one).unwrap();
    for wanted in ["font-size:0px", "color:rgba(0,0,0,0)", "function hidden() { return 1; }", "clear words", "color:rgba(255,0,0,0.502)"] {
        assert!(written.contains(wanted) || written.contains(&escaped(wanted)), "{wanted} in {written}");
    }
    let clear = written.find("clear words").unwrap();
    let span = &written[written[..clear].rfind("&lt;span").unwrap()..clear];
    assert!(!span.contains("font-size:0px"), "a clear run keeps the size it stood at: {span}");
    let mut again = opened(&one);
    let (two, _) = saved(&dir, &mut again, "two.drawio");
    assert_eq!(std::fs::read(two).unwrap(), std::fs::read(&one).unwrap(), "the bytes stay");
    assert_eq!(picture(&[&format!("{CODE}Start {CLEAR}here")]), picture(&["Start here"]));
}

#[test]
fn hidden_letters_that_nobody_changed_are_saved_as_the_file_has_them() {
    let dir = Dir::new();
    let labels =
        [format!("{CODE}Start {CLEAR}here"), "<span style=\"color: rgba(255, 0, 0, 0.5)\">half</span> and whole".to_owned(), CODE.to_owned()];
    let mut s = open(&dir, "a.drawio", &labels.iter().map(String::as_str).collect::<Vec<_>>());
    let (one, _) = saved(&dir, &mut s, "one.drawio");
    let written = std::fs::read_to_string(&one).unwrap();
    for label in &labels {
        assert!(written.contains(&format!("value=\"{}\"", escaped(label))), "{label} in {written}");
    }
    let mut again = opened(&one);
    let (two, _) = saved(&dir, &mut again, "two.drawio");
    assert_eq!(std::fs::read(two).unwrap(), std::fs::read(&one).unwrap(), "the bytes stay");
}

#[test]
fn a_label_of_three_transparencies_one_hidden_saves_the_same_bytes_twice_in_a_row() {
    let dir = Dir::new();
    let label = "<span style=\"color: rgba(255, 0, 0, 0.5)\">half</span> <span style=\"color: rgba(0, 0, 255, 0.25)\">quarter</span> <span style=\"color: rgba(0, 0, 0, 0)\">gone</span> solid";
    let mut s = open(&dir, "a.drawio", &[&never_kept(&[label])[0]]);
    let (one, _) = saved(&dir, &mut s, "one.drawio");
    let written = std::fs::read_to_string(&one).unwrap();
    for wanted in ["color:rgba(255,0,0,0.502)", "color:rgba(0,0,255,0.251)", "color:rgba(0,0,0,0)", "gone", "solid"] {
        assert!(written.contains(wanted) || written.contains(&escaped(wanted)), "{wanted} in {written}");
    }
    assert!(!written.contains("textOpacity"), "the cell takes the opacity of its most opaque letters: {written}");
    // Again from the same drawing, then from the file it wrote.
    let (again, _) = saved(&dir, &mut s, "again.drawio");
    assert_eq!(std::fs::read(&again).unwrap(), std::fs::read(&one).unwrap(), "two saves in a row");
    let mut reopened = opened(&one);
    let (two, _) = saved(&dir, &mut reopened, "two.drawio");
    assert_eq!(std::fs::read(two).unwrap(), std::fs::read(&one).unwrap(), "and a save of what was written");
}

#[test]
fn letters_typed_beside_hidden_ones_are_seen() {
    let dir = Dir::new();
    let mut s = open(&dir, "t.drawio", &[&format!("{CODE}Start")]);
    let (page, id) = first(&s);
    run(&mut s, "shape.set_text", json!({ "id": id, "page": page, "start": 0, "end": 0, "text": "Hi " }));
    assert_eq!(matches(&mut s, "Hi Start").len(), 1, "what is typed shows: {:?}", words(&s));
    // A label of hidden letters alone shows nothing, so it is typed into as an empty one.
    let mut over = open(&dir, "o.drawio", &[CODE]);
    let drawn = |over: &mut Session, name: &str| {
        let path = dir.path(name);
        run(over, "file.export", json!({ "path": path }));
        std::fs::read_to_string(path).unwrap()
    };
    let before = drawn(&mut over, "before.svg");
    run(&mut over, "shape.set_text", json!({ "id": id, "page": page, "start": 0, "end": 0, "text": "New" }));
    assert_eq!(matches(&mut over, "New").len(), 1);
    assert_ne!(drawn(&mut over, "after.svg"), before, "what is typed beside hidden letters alone is drawn");
    assert_eq!(hidden(&over), CODE_WORDS, "and they stay");
}

#[test]
fn a_save_in_every_other_type_keeps_the_hidden_letters_and_a_vsdx_save_says_so() {
    let dir = Dir::new();
    for (name, says) in [("out.vsdx", true), ("out.odg", false), ("out.diacraft", false)] {
        let mut s = open(&dir, "a.drawio", &[&format!("{CODE}Start")]);
        let (path, result) = saved(&dir, &mut s, name);
        let said: Vec<&str> = result["warnings"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
        assert_eq!(said.iter().any(|w| w.contains("that another program hid")), says, "{name}: {said:?}");
        let mut reopened = opened(&path);
        assert_eq!(words(&reopened), "Start", "{name}");
        assert_eq!(hidden(&reopened), CODE_WORDS, "{name} keeps them");
        assert_eq!(matches(&mut reopened, "function"), [], "{name} keeps them hidden");
    }
}
