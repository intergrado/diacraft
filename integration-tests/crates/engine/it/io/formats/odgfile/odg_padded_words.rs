//! **The words of a connector of another program that blank space pads get no white ground** (`docs/commands/connectors.md`): a line that begins or ends with a tab or four
//! blanks or more, or an empty first or last line, is how a person pushed the words aside, and a ground would cover what stands behind the blanks.
//!
//! Every drawing is composed for the test.

use diacraft_engine::Session;
use serde_json::json;

use crate::draw::pictures::bmp_alpha::exported_pixel;
use crate::io::formats::odgfile::odg_file::{save_loose, shift};
use crate::run;
use crate::support::odg_build::{Dir, Drawing, open_bytes_in, rect, rect_on};

/// The ground DiaCraft gives the words of a connector.
const WHITE: &str = "#FFFFFF";

/// The glue from the right side of A to the left side of B.
const GLUED: &str = "draw:start-shape=\"a\" draw:start-glue-point=\"1\" draw:end-shape=\"b\" draw:end-glue-point=\"3\"";

const PADDED: &str = "<text:tab/><text:s text:c=\"20\"/>Yes";

/// The words, and whether they are given the ground when the connector is routed.
const WORDS: [(&str, &[&str], bool); 17] = [
    ("one word", &["Yes"], true),
    ("three blanks before", &["<text:s text:c=\"3\"/>Yes"], true),
    ("four blanks before", &["<text:s text:c=\"4\"/>Yes"], false),
    ("four blanks after", &["Yes<text:s text:c=\"4\"/>"], false),
    ("a tab after", &["Yes<text:tab/>"], false),
    ("a tab and twenty blanks", &[PADDED], false),
    ("no-break spaces", &["\u{a0}\u{a0}\u{a0}\u{a0}Yes"], false),
    ("no-break spaces and spaces", &["\u{a0}\u{a0}<text:s text:c=\"2\"/>Yes"], false),
    ("blanks between words", &["Yes<text:s text:c=\"8\"/>No"], true),
    ("the second line padded at its end", &["Yes", "No<text:s text:c=\"4\"/>"], false),
    ("a padded line after a line break", &["Yes<text:line-break/><text:s text:c=\"4\"/>No"], false),
    ("two empty lines before", &["", "", "Areas"], false),
    ("an empty line after", &["Areas", ""], false),
    ("a line of blanks before", &["<text:s text:c=\"2\"/>", "Areas"], false),
    ("an empty line in the middle", &["One", "", "Two"], true),
    ("a line of blanks in the middle", &["One", "<text:s text:c=\"6\"/>", "Two"], true),
    ("an empty line before by a line break", &["<text:line-break/>Areas"], false),
];

/// The words of a connector, one string for each paragraph, in the XML of a file.
struct Words<'a>(&'a [&'a str]);

impl Words<'_> {
    fn xml(&self) -> String {
        self.0.iter().map(|line| format!("<text:p>{line}</text:p>")).collect()
    }
}

/// A connector of another program called `name`, from `from` to `to` in centimetres from the top left of the page, with `more` attributes.
fn connector(name: &str, (x1, y1): (f64, f64), (x2, y2): (f64, f64), more: &str, words: &Words<'_>) -> String {
    format!(
        "<draw:connector draw:style-name=\"gr1\" draw:text-style-name=\"P1\" draw:layer=\"layout\" draw:name=\"{name}\" svg:x1=\"{x1}cm\" svg:y1=\"{y1}cm\" svg:x2=\"{x2}cm\" svg:y2=\"{y2}cm\" {more}>{}</draw:connector>",
        words.xml()
    )
}

/// The shape `shape` with the id `id`.
fn with_id(shape: &str, id: &str) -> String {
    shape.replacen("<draw:custom-shape ", &format!("<draw:custom-shape draw:id=\"{id}\" xml:id=\"{id}\" "), 1)
}

/// A red box lying where the blanks before the words of `K` come to stand, then A, B and C, and `K` from A to B with `words` over the box.
fn one_connector(words: &Words<'_>) -> Drawing {
    let shapes = [
        rect_on("gr2", "R", (8.0, 9.4, 1.2, 1.2), ""),
        with_id(&rect("A", (1.0, 9.5, 1.0, 1.0), ""), "a"),
        with_id(&rect("B", (18.0, 9.5, 1.0, 1.0), ""), "b"),
        with_id(&rect("C", (18.0, 14.0, 1.0, 1.0), ""), "c"),
    ]
    .concat();
    Drawing::new().page(&[shapes, connector("K", (2.0, 10.0), (18.0, 10.0), GLUED, words)].concat())
}

fn open(dir: &Dir, drawing: &Drawing) -> Session {
    open_bytes_in(dir, "a.odg", &drawing.bytes())
}

/// The `TextBkgnd` that the connector `name` holds itself, if it holds one.
fn ground(s: &Session, name: &str) -> Option<String> {
    let page = s.document().unwrap().pages.get(0).unwrap();
    let shape = page.shapes.iter().find(|shape| shape.name_u.as_deref() == Some(name)).unwrap_or_else(|| panic!("no shape {name}"));
    shape.sheet.cell("TextBkgnd").and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_owned())
}

fn id(s: &Session, name: &str) -> u32 {
    crate::support::odg_build::id_of(s.document().unwrap(), 0, name)
}

/// The colour of the picture of page 1 at a place in centimetres from its top left.
fn colour_at(s: &mut Session, dir: &Dir, (x, y): (f64, f64)) -> [u8; 4] {
    let path = dir.path("a.png");
    run(s, "file.export", json!({ "path": path, "dpi": 96 }));
    exported_pixel(&std::fs::read(path).unwrap(), x / 2.54, (29.7 - y) / 2.54)
}

#[test]
fn words_padded_by_a_tab_and_blanks_get_no_ground_when_the_file_is_opened() {
    let dir = Dir::new();
    let mut s = open(&dir, &one_connector(&Words(&[PADDED])));
    assert_eq!(ground(&s, "K"), None);
    let red = colour_at(&mut s, &dir, (8.6, 9.85));
    assert!(red[0] > 150 && red[1] < 80 && red[2] < 80, "the box shows where the blanks lie: {red:?}");
}

#[test]
fn a_connector_that_is_moved_gets_the_ground_only_where_its_words_are_not_padded() {
    for (what, words, with_ground) in WORDS {
        let dir = Dir::new();
        let mut s = open(&dir, &one_connector(&Words(words)));
        assert_eq!(ground(&s, "K"), None, "{what}: at the opening");
        shift(&mut s, "B", 0.0, -1.0);
        assert_eq!(ground(&s, "K").as_deref(), with_ground.then_some(WHITE), "{what}: after a move");
    }
}

#[test]
fn a_connector_glued_to_another_shape_still_gets_no_ground_and_new_words_get_it() {
    let dir = Dir::new();
    let mut s = open(&dir, &one_connector(&Words(&[PADDED])));
    let (line, c) = (id(&s, "K"), id(&s, "C"));
    run(&mut s, "connector.reconnect", json!({ "id": line, "end": "end", "target": { "id": c } }));
    assert_eq!(ground(&s, "K"), None, "glued to C");
    shift(&mut s, "C", -1.0, 0.0);
    assert_eq!(ground(&s, "K"), None, "and moved");
    run(&mut s, "shape.set_text", json!({ "id": line, "text": "No" }));
    shift(&mut s, "C", 1.0, 0.0);
    assert_eq!(ground(&s, "K").as_deref(), Some(WHITE), "words typed anew: the usual rule holds at the next route");
}

#[test]
fn a_save_without_an_edit_writes_the_file_s_bytes_and_each_form_opens_the_same() {
    let drawing = one_connector(&Words(&[PADDED]));
    let dir = Dir::new();
    let mut s = open(&dir, &drawing);
    let saved = save_loose(&mut s);
    assert_eq!(saved["edited"], false, "{saved}");
    assert_eq!(dir.read("a.odg"), drawing.bytes());
    for name in ["b.odg", "b.vsdx", "b.diacraft"] {
        let dir = Dir::new();
        let mut s = open(&dir, &drawing);
        run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({ "path": dir.path(name) }));
        assert_eq!(ground(&back, "K"), None, "{name}: opened again");
        shift(&mut back, "B", 0.0, -1.0);
        assert_eq!(ground(&back, "K"), None, "{name}: and moved");
        // Words with no padding gain no empty line on the way, so they still get the ground.
        let dir = Dir::new();
        let mut s = open(&dir, &one_connector(&Words(&["Yes"])));
        run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({ "path": dir.path(name) }));
        shift(&mut back, "B", 0.0, -1.0);
        assert_eq!(ground(&back, "K").as_deref(), Some(WHITE), "{name}: words with no padding");
    }
}

#[test]
fn a_highlight_that_the_file_gives_the_words_is_kept() {
    let yellow = r##"<style:style style:name="T9" style:family="text"><style:text-properties fo:background-color="#ffff00"/></style:style>"##;
    let words = format!("<text:span text:style-name=\"T9\">{PADDED}</text:span>");
    let dir = Dir::new();
    let drawing = one_connector(&Words(&[&words]));
    let mut s = open(&dir, &Drawing { auto: format!("{}{yellow}", drawing.auto), ..drawing });
    assert_eq!(ground(&s, "K").as_deref(), Some("#FFFF00"));
    shift(&mut s, "B", 0.0, -1.0);
    assert_eq!(ground(&s, "K").as_deref(), Some("#FFFF00"));
}
