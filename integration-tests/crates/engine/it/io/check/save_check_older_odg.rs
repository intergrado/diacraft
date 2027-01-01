//! **An edited save of an `.odg` of an older program says that nothing differs**, though it states in the default graphic style what the older generator said before: black letters for
//! a file of DiaCraft 0.3.0 or older, words on one line for one of a still older program. Everything else that changes in that style is told.
//!
//! The files are made here: a drawing of this release put back to the markup that 0.3.0 wrote, which named no colour of letters, and drawings written by hand.

use std::rc::Rc;
use std::sync::Arc;

use diacraft_container::zip::{ArchiveWriter, Method};
use diacraft_doc::{Document, RawAttrs, RawElement, RawNode, Shape, TextPart};
use diacraft_engine::Session;
use diacraft_engine::check::{self, Class};
use diacraft_odg::{Limits, Package};
use serde_json::{Value as Json, json};

use super::save_check::named;
use crate::run;
use crate::support::native_common::{opened, pinned};
use crate::support::odg_build::{BLACK_LETTERS, Dir, Drawing, part_of, rect};

const BLACK: &str = r##"fo:color="#000000""##;
const NO_WRAP: &str = r#"fo:wrap-option="no-wrap""#;

/// The generator of a program whose files keep words on one line where no style says whether they break.
const MUCH_OLDER: &str = "OpenOffice.org/3.2$Linux OpenOffice.org_project/320m12$Build-9483";

/// A default graphic style that says neither.
const SAYS_NEITHER: &str = r#"<style:default-style style:family="graphic"><style:graphic-properties fo:clip="auto"/><style:text-properties fo:language="en" fo:country="US"/></style:default-style>"#;

/// The drawings that 0.3.0 saved: a rectangle, one with words, and two with a connector between them.
const DRAWINGS: [(&str, Draw); 3] = [
    ("a rectangle", |s| drop(box_at(s, 2.0))),
    ("words", |s| {
        let id = box_at(s, 2.0);
        run(s, "shape.set_text", json!({ "id": id, "page": 1, "text": "Hello" }));
    }),
    ("a connector", |s| {
        let (from, to) = (box_at(s, 1.0), box_at(s, 5.0));
        run(s, "connector.add", json!({ "page": 1, "from": { "id": from }, "to": { "id": to } }));
    }),
];

/// What is drawn in a drawing, on its first page.
type Draw = fn(&mut Session);

fn box_at(s: &mut Session, x: f64) -> Json {
    run(s, "shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[x, 2.0], [x + 2.0, 3.0]] }))["id"].clone()
}

/// The markup of the default graphic style in the text of a styles part or of a flat file.
fn default_style(text: &str) -> &str {
    let from = text.find(r#"<style:default-style style:family="graphic""#).expect("a default graphic style");
    let close = "</style:default-style>";
    let to = from + text[from..].find(close).expect("its end") + close.len();
    &text[from..to]
}

/// `text` as 0.3.0 wrote it: its generator, and no colour in the default graphic style.
fn as_0_3_0(text: &str) -> String {
    let ours = format!("<meta:generator>DiaCraft/{}</meta:generator>", env!("CARGO_PKG_VERSION"));
    let mut text = text.replace(&ours, "<meta:generator>DiaCraft/0.3.0</meta:generator>");
    if text.contains("<style:default-style") {
        let style = default_style(&text);
        assert_eq!(style.matches(BLACK).count(), 1, "{style}");
        let older = style.replace(&format!(" {BLACK}"), "");
        text = text.replace(style, &older);
    }
    text
}

/// The bytes of a package as 0.3.0 wrote it.
fn file_as_0_3_0(bytes: &[u8]) -> Vec<u8> {
    let package = Package::read(bytes, &Limits::default()).unwrap();
    let mut out = ArchiveWriter::new();
    for name in package.parts() {
        let data = package.part(name).unwrap();
        let (how, data) = match name {
            "mimetype" => (Method::Stored, data.to_vec()),
            "styles.xml" | "meta.xml" => (Method::Deflated, as_0_3_0(std::str::from_utf8(data).unwrap()).into_bytes()),
            _ => (Method::Deflated, data.to_vec()),
        };
        out.add(name, &data, how).unwrap();
    }
    out.finish().unwrap()
}

/// The default graphic style of the file and its generator.
fn style_and_generator(bytes: &[u8]) -> (String, String) {
    let flat = bytes.starts_with(b"<?xml");
    let part = |name: &str| if flat { String::from_utf8(bytes.to_vec()).unwrap() } else { part_of(bytes, name) };
    let meta = part("meta.xml");
    let (_, generator) = meta.split_once("<meta:generator>").unwrap();
    (default_style(&part("styles.xml")).to_owned(), generator.split_once('<').unwrap().0.to_owned())
}

fn move_the_first(s: &mut Session) {
    let page = s.document().unwrap().pages.get(0).unwrap();
    let (page, id) = (page.id, page.shapes.iter().next().unwrap().id);
    run(s, "shape.move", json!({ "page": page, "ids": [id], "dx": 0.5, "dy": 0.25 }));
}

/// Moves a shape of the open drawing and saves it, and answers what the check counts.
fn saved_again(s: &mut Session) -> Vec<(Class, u64)> {
    move_the_first(s);
    named(&run(s, "file.save", json!({}))).0
}

/// Where each shape of the first page stands, and its words.
fn shapes(s: &Session) -> Vec<(Option<f64>, Option<f64>, String)> {
    let page = s.document().unwrap().pages.get(0).unwrap();
    let chars = |part: &TextPart| if let TextPart::Chars(chars) = part { chars.to_string() } else { String::new() };
    let words = |shape: &Shape| shape.text.iter().flat_map(|text| &text.parts).map(chars).collect::<String>();
    let cell =
        |shape: &diacraft_doc::Shape, name: &str| shape.sheet.cells.get(name).and_then(|cell| Some((cell.value.as_ref()?.number()? * 1e6).round()));
    page.shapes.iter().map(|shape| (cell(shape, "PinX"), cell(shape, "PinY"), words(shape))).collect()
}

#[test]
fn a_file_of_0_3_0_is_saved_twice_and_nothing_differs() {
    for (what, draw) in DRAWINGS {
        let dir = Dir::new();
        let mut s = pinned();
        draw(&mut s);
        run(&mut s, "file.save_as", json!({ "path": dir.path("a.odg") }));
        let older = file_as_0_3_0(&dir.read("a.odg"));
        let (style, generator) = style_and_generator(&older);
        assert!(!style.contains("fo:color") && generator == "DiaCraft/0.3.0", "{what}: {generator} {style}");
        let mut s = opened(&dir.write("a.odg", &older));
        for turn in ["the first save", "the second save"] {
            assert_eq!(saved_again(&mut s), [], "{what}: {turn}");
            let (style, generator) = style_and_generator(&dir.read("a.odg"));
            assert_eq!(style.matches(BLACK).count(), 1, "{what}, {turn}: {style}");
            assert_ne!(generator, "DiaCraft/0.3.0", "{what}, {turn}");
        }
        let mut again = opened(&dir.path("a.odg"));
        assert_eq!(shapes(&again), shapes(&s), "{what}: the file is the drawing saved");
        assert_eq!(saved_again(&mut again), [], "{what}: a save after another opening");
    }
}

/// A file of a program that kept words on one line, one of 0.3.0, and one whose generator says both.
#[test]
fn each_statement_and_both_together_are_no_difference() {
    let both = format!("DiaCraft/0.3.0 {MUCH_OLDER}");
    for (generator, stated) in [(MUCH_OLDER, &[NO_WRAP][..]), ("DiaCraft/0.3.0", &[BLACK]), (&both, &[NO_WRAP, BLACK])] {
        for common in
            [SAYS_NEITHER, r#"<style:default-style style:family="graphic"><style:paragraph-properties fo:text-align="start"/></style:default-style>"#]
        {
            for name in ["a.odg", "a.fodg"] {
                let dir = Dir::new();
                let mut drawing = Drawing::new().common(common).page(&rect("A", (2.0, 3.0, 4.0, 2.0), "hello"));
                drawing.generator = generator.to_owned();
                let mut s = opened(&dir.write(name, &if name == "a.odg" { drawing.bytes() } else { drawing.flat_bytes() }));
                for turn in ["the first save", "the second save"] {
                    assert_eq!(saved_again(&mut s), [], "{name} of {generator}, {turn}");
                    let (style, _) = style_and_generator(&dir.read(name));
                    for statement in [NO_WRAP, BLACK] {
                        assert_eq!(style.contains(statement), stated.contains(&statement), "{name} of {generator}, {turn}: {style}");
                    }
                }
            }
        }
    }
}

/// A file of this release and one of another program are given nothing, and nothing differs.
#[test]
fn a_file_of_this_release_or_of_another_program_says_nothing() {
    for generator in ["DiaCraft/0.3.1", "TestWriter/1"] {
        for common in [SAYS_NEITHER, BLACK_LETTERS] {
            let dir = Dir::new();
            let mut drawing = Drawing::new().common(common).page(&rect("A", (2.0, 3.0, 4.0, 2.0), "hello"));
            drawing.generator = generator.to_owned();
            let mut s = opened(&dir.write("a.odg", &drawing.bytes()));
            for turn in ["the first save", "the second save"] {
                assert_eq!(saved_again(&mut s), [], "{generator}, {turn}");
                assert_eq!(style_and_generator(&dir.read("a.odg")).0, common, "{generator}, {turn}");
            }
        }
    }
}

/// Changes the default graphic style of the file that is read back.
fn in_the_default_style(doc: &mut Document, change: impl Fn(&mut RawElement)) {
    let style = doc
        .ext
        .make_mut()
        .odf
        .styles
        .iter_mut()
        .find(|style| &*style.family == "common:graphic" && style.name.is_empty())
        .expect("the default style");
    change(Arc::make_mut(&mut style.element));
}

/// Changes the letters' properties of the default graphic style of the file that is read back.
fn in_its_letters(doc: &mut Document, change: impl Fn(&mut RawElement)) {
    in_the_default_style(doc, |style| {
        for node in &mut style.children {
            if let RawNode::Element(el) = node
                && &*el.name == "style:text-properties"
            {
                change(el);
            }
        }
    });
}

/// What changed in the default style beside what the save states is told, in a file of 0.3.0 as in any other: the loss is planted in the file read back.
#[test]
fn a_default_style_that_really_changed_is_told() {
    let with = |el: &RawElement, name: &str, value: Option<&str>| {
        let others = el.attrs.iter().filter(|(said, _)| *said != name).map(|(name, value)| (name.to_owned(), value.to_owned()));
        RawAttrs::from_pairs(others.chain(value.map(|value| (name.to_owned(), value.to_owned()))))
    };
    type Plant = Box<dyn Fn(&mut Document)>;
    let plants: [(&str, Plant); 5] = [
        ("another colour", Box::new(move |doc| in_its_letters(doc, |el| el.attrs = with(el, "fo:color", Some("#FF0000"))))),
        ("a missing attribute", Box::new(move |doc| in_its_letters(doc, |el| el.attrs = with(el, "fo:country", None)))),
        ("one more attribute", Box::new(move |doc| in_its_letters(doc, |el| el.attrs.push("fo:hyphenate", "true")))),
        ("a missing child", Box::new(|doc| in_the_default_style(doc, |style| drop(style.children.remove(0))))),
        ("no child", Box::new(|doc| in_the_default_style(doc, |style| style.children.clear()))),
    ];
    for (what, plant) in plants {
        let plant = Rc::new(plant);
        for generator in ["DiaCraft/0.3.0", "TestWriter/1"] {
            let dir = Dir::new();
            let mut drawing = Drawing::new().common(SAYS_NEITHER).page(&rect("A", (2.0, 3.0, 4.0, 2.0), "hello"));
            drawing.generator = generator.to_owned();
            let mut s = opened(&dir.write("a.odg", &drawing.bytes()));
            let plant = Rc::clone(&plant);
            let told = check::seams::with_tamper(move |doc| (*plant)(doc), || saved_again(&mut s));
            assert_eq!(told, [(Class::StyleContent, 1)], "{what}, {generator}");
        }
    }
}
