//! Letters of the automatic colour of an `.odg` in the editor: they follow the fill with no write to their cell, a colour that a person chooses ends the
//! automatic one, and what each file says of them when the drawing is saved in it. The drawing holds `Navy`, `#000080`, and `Cream`, `#ffffcc`, each with the word `Alpha` that names no colour.

use std::collections::BTreeSet;

use diacraft_container::zip::Archive;
use diacraft_container::{Limits, Work};
use diacraft_doc::{Cell, CellAddr, Document, Lookup, RowKey, Shape};
use diacraft_engine::{ClipboardOffer, Session};
use serde_json::{Value, json};

use crate::draw::copy::clip_picture::readback;
use crate::support::odg_build::{Dir, Drawing, content_of, id_of, open_bytes_in, open_drawing, part_of, rect_on};
use crate::{blank_session, run};

const WHITE: &str = "#ffffff";
const BLACK: &str = "#000000";

/// A graphic style with the solid fill `colour`.
fn filled(name: &str, colour: &str) -> String {
    format!(
        r#"<style:style style:name="{name}" style:family="graphic"><style:graphic-properties draw:fill="solid" draw:fill-color="{colour}" draw:stroke="none"/></style:style>"#
    )
}

fn drawing() -> Drawing {
    let mut drawing = Drawing::new();
    drawing.auto.push_str(&filled("navy", "#000080"));
    drawing.auto.push_str(&filled("cream", "#ffffcc"));
    drawing.page(&format!("{}{}", rect_on("navy", "Navy", (2.0, 2.0, 6.0, 3.0), "Alpha"), rect_on("cream", "Cream", (2.0, 8.0, 6.0, 3.0), "Alpha")))
}

fn shape<'d>(doc: &'d Document, name: &str) -> &'d Shape {
    let id = id_of(doc, 0, name);
    doc.pages.get(0).unwrap().shapes.iter().find(|shape| shape.id == id).unwrap()
}

/// The `Color` that the shape holds itself in its `Character` row `ix`.
fn own_colour<'d>(doc: &'d Document, name: &str, ix: u32) -> Option<&'d Cell> {
    match shape(doc, name).sheet.lookup(&CellAddr::in_row("Character", None, RowKey::Ix(ix), "Color")) {
        Lookup::Found(cell) => Some(cell),
        _ => None,
    }
}

/// What `shape.formatting` says of the shape, over a stretch of its letters when `over` names one.
fn formatting(s: &mut Session, name: &str, over: Option<(usize, usize)>) -> Value {
    let id = id_of(s.document().unwrap(), 0, name);
    let asked = over.map_or(json!({ "ids": [id] }), |(start, end)| json!({ "ids": [id], "start": start, "end": end }));
    run(s, "shape.formatting", asked)["shapes"][0].clone()
}

fn letters(s: &mut Session, name: &str) -> Value {
    formatting(s, name, None)["color"].clone()
}

fn fill(s: &mut Session, name: &str, colour: &str) {
    let id = id_of(s.document().unwrap(), 0, name);
    run(s, "shape.format", json!({ "ids": [id], "fill": colour }));
}

fn format_text(s: &mut Session, name: &str, mut asked: Value) {
    asked["ids"] = json!([id_of(s.document().unwrap(), 0, name)]);
    run(s, "text.format", asked);
}

fn undo_steps(s: &Session) -> usize {
    s.history().map_or(0, |history| history.undo_len())
}

/// The attributes of the text properties of the style that `element`, the start tag of a shape or a span, names, empty for a style with none.
fn text_properties(content: &str, element: &str) -> String {
    let named = |name: &str| element.split(&format!("{name}=\"")).nth(1).and_then(|rest| rest.split('"').next());
    let style = named("draw:style-name").or_else(|| named("text:style-name")).expect("the name of its style");
    let at = content.find(&format!(r#"style:name="{style}""#)).unwrap_or_else(|| panic!("no style {style}: {content}"));
    let style = content[at..].split("</style:style>").next().unwrap_or_default();
    style.split("<style:text-properties").nth(1).and_then(|rest| rest.split('>').next()).unwrap_or_default().to_owned()
}

/// Every attribute of text that the file says for the shape: its style's, and those of the spans in it.
fn said_of(content: &str, name: &str) -> String {
    let at = content.find(&format!(r#"draw:name="{name}""#)).expect("the shape");
    let from = content[..at].rfind('<').unwrap_or(0);
    let element = content[from..].split("</draw:custom-shape>").next().unwrap_or_default();
    let mut said = text_properties(content, element.split('>').next().unwrap_or_default());
    for span in element.split("<text:span ").skip(1) {
        said.push_str(&text_properties(content, span.split('>').next().unwrap_or_default()));
    }
    said
}

#[test]
fn the_letters_of_a_file_that_gives_no_colour_are_shown_as_they_are_drawn_and_nothing_is_edited() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing());
    assert_eq!((letters(&mut s, "Navy"), letters(&mut s, "Cream")), (json!(WHITE), json!(BLACK)));
    assert_eq!(undo_steps(&s), 0);
    let before = dir.read("a.odg");
    let saved = run(&mut s, "file.save", json!({}));
    assert_eq!(saved["edited"], json!(false), "{saved}");
    assert!(dir.read("a.odg") == before, "a save with no edit keeps the bytes");
}

#[test]
fn letters_follow_a_fill_that_is_changed_and_its_undo_with_no_write_of_their_own() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing());
    let was = shape(s.document().unwrap(), "Cream").sheet.sections.clone();
    let steps = undo_steps(&s);
    fill(&mut s, "Cream", "#000080");
    assert_eq!((letters(&mut s, "Cream"), undo_steps(&s)), (json!(WHITE), steps + 1));
    assert_eq!(shape(s.document().unwrap(), "Cream").sheet.sections, was, "no cell of the letters");
    let saved = run(&mut s, "file.save", json!({}));
    assert_eq!(saved["edited"], json!(true), "{saved}");
    let said = said_of(&content_of(&dir.read("a.odg")), "Cream");
    assert!(!said.contains("color"), "the colour worked out is not written: {said}");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(letters(&mut s, "Cream"), json!(BLACK));
}

#[test]
fn a_colour_that_a_person_gives_the_letters_stays_when_the_fill_changes_and_undo_makes_them_automatic_again() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing());
    format_text(&mut s, "Cream", json!({ "color": "#000000" }));
    fill(&mut s, "Cream", "#000080");
    assert_eq!(letters(&mut s, "Cream"), json!(BLACK));
    assert!(own_colour(s.document().unwrap(), "Cream", 0).is_some_and(|cell| !cell.is_automatic_colour()));
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    fill(&mut s, "Cream", "#000080");
    assert_eq!(letters(&mut s, "Cream"), json!(WHITE));
}

#[test]
fn part_of_the_letters_made_bold_leaves_every_one_of_them_automatic() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing());
    format_text(&mut s, "Cream", json!({ "bold": true, "start": 1, "end": 3 }));
    fill(&mut s, "Cream", "#000080");
    for (start, end) in [(0, 1), (1, 3), (3, 5)] {
        assert_eq!(formatting(&mut s, "Cream", Some((start, end)))["color"], json!(WHITE), "{start}..{end}");
    }
    run(&mut s, "file.save", json!({}));
    let content = content_of(&dir.read("a.odg"));
    let said = said_of(&content, "Cream");
    assert!(said.contains("fo:font-weight") && !said.contains("color"), "{said}");
    let mut again = open_bytes_in(&Dir::new(), "b.odg", &dir.read("a.odg"));
    for (start, end) in [(0, 1), (1, 3), (3, 5)] {
        assert_eq!(formatting(&mut again, "Cream", Some((start, end)))["color"], json!(WHITE), "{start}..{end} read again");
    }
}

#[test]
fn see_through_automatic_letters_are_written_with_the_colour_that_is_drawn() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing());
    format_text(&mut s, "Navy", json!({ "transparency": 25 }));
    let saved = run(&mut s, "file.save", json!({}));
    assert_eq!(saved["checked"]["classes"], json!([]), "{saved}");
    let said = said_of(&content_of(&dir.read("a.odg")), "Navy");
    assert!(said.contains(r##"fo:color="#ffffff""##) && said.contains(r#"loext:opacity="75%""#), "{said}");
    // The drawing keeps them automatic, and a second save with no edit is none.
    assert!(own_colour(s.document().unwrap(), "Navy", 0).is_none_or(Cell::is_automatic_colour));
    let bytes = dir.read("a.odg");
    let second = run(&mut s, "file.save", json!({}));
    assert!(second["edited"] == json!(false) && dir.read("a.odg") == bytes, "{second}");
    fill(&mut s, "Navy", "#ffffcc");
    run(&mut s, "file.save", json!({}));
    let said = said_of(&content_of(&dir.read("a.odg")), "Navy");
    assert!(said.contains(r##"fo:color="#000000""##), "{said}");
}

#[test]
fn a_new_drawing_says_the_colour_of_its_letters_and_reads_with_the_same_one() {
    let dir = Dir::new();
    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": 4.0, "y": 2.0 }));
    let shown = |s: &mut Session| {
        let id = s.document().unwrap().pages.get(0).unwrap().shapes.iter().next().unwrap().id;
        (id, run(s, "shape.formatting", json!({ "ids": [id] }))["shapes"][0]["color"].clone())
    };
    let (id, _) = shown(&mut s);
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "Alpha" }));
    run(&mut s, "shape.format", json!({ "ids": [id], "fill": "#000080" }));
    let (_, before) = shown(&mut s);
    run(&mut s, "file.save_as", json!({ "path": dir.path("new.odg") }));
    let styles = part_of(&dir.read("new.odg"), "styles.xml");
    let default = styles.split(r#"<style:default-style style:family="graphic">"#).nth(1).and_then(|rest| rest.split("</style:default-style>").next());
    assert!(default.is_some_and(|said| said.contains(r##"fo:color="#000000""##)), "{styles}");
    let mut again = open_bytes_in(&Dir::new(), "b.odg", &dir.read("new.odg"));
    assert_eq!(shown(&mut again).1, before);
}

#[test]
fn a_vsdx_file_holds_white_for_the_letters_drawn_white_and_nothing_for_the_others() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing());
    let saved = run(&mut s, "file.save_as", json!({ "path": dir.path("a.vsdx") }));
    assert_eq!(saved["checked"]["classes"], json!([]), "{saved}");
    let bytes = dir.read("a.vsdx");
    let says = |mark: &str| bytes_hold(&bytes, mark);
    assert!(!says("DiaCraftAutomaticColor"), "the mark is DiaCraft's own and no attribute of the format");
    let mut again = open_bytes_in(&Dir::new(), "b.vsdx", &bytes);
    let doc = again.document().unwrap();
    let held = |name: &str| own_colour(doc, name, 0).and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_owned());
    assert_eq!((held("Navy").as_deref(), held("Cream")), (Some("#FFFFFF"), None));
    // There the letters do not follow the fill.
    fill(&mut again, "Cream", "#000080");
    assert_eq!((letters(&mut again, "Navy"), letters(&mut again, "Cream")), (json!(WHITE), json!(BLACK)));
}

/// The styles of the words stay those of the file: what a VSDX file gives the letters is the one thing added.
#[test]
fn letters_that_were_in_a_vsdx_file_say_the_colour_they_had_there_and_nothing_else_that_is_new() {
    let mut drawing = Drawing::new();
    for (name, colour) in [("navy", "#000080"), ("cream", "#ffffcc")] {
        drawing.auto.push_str(&filled(name, colour));
    }
    for (name, said) in [("T1", ""), ("T2", r#" style:use-window-font-color="true""#)] {
        drawing.auto.push_str(&format!(
            r#"<style:style style:name="{name}" style:family="text"><style:text-properties fo:font-size="14pt"{said}/></style:style>"#
        ));
    }
    let words = r#"One <text:span text:style-name="T1">two</text:span> <text:span text:style-name="T2">three</text:span>"#;
    let shapes = format!("{}{}", rect_on("navy", "Navy", (2.0, 2.0, 6.0, 3.0), words), rect_on("cream", "Cream", (2.0, 8.0, 6.0, 3.0), words));
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing.page(&shapes));
    run(&mut s, "file.save_as", json!({ "path": dir.path("a.vsdx") }));
    let mut across = open_bytes_in(&Dir::new(), "b.vsdx", &dir.read("a.vsdx"));
    run(&mut across, "file.save_as", json!({ "path": dir.path("back.odg") }));
    let content = content_of(&dir.read("back.odg"));
    let (navy, cream) = (said_of(&content, "Navy"), said_of(&content, "Cream"));
    assert!(navy.contains(r##"fo:color="#ffffff""##) && !navy.contains("#000000"), "{navy}");
    assert!(!cream.contains("#ffffff"), "{cream}");
    for said in [&navy, &cream] {
        assert!(said.contains(r#"fo:font-size="14pt""#) && !said.contains("use-window-font-color") && !said.contains("text-scale"), "{said}");
    }
    let mut back = open_bytes_in(&Dir::new(), "c.odg", &dir.read("back.odg"));
    for (start, end) in [(0, 4), (4, 7), (8, 13)] {
        assert_eq!(formatting(&mut back, "Navy", Some((start, end)))["color"], json!(WHITE), "{start}..{end}");
        assert_eq!(formatting(&mut back, "Cream", Some((start, end)))["color"], json!(BLACK), "{start}..{end}");
    }
}

#[test]
fn automatic_letters_pasted_into_a_vsdx_drawing_are_saved_there_with_the_colour_that_is_drawn() {
    let dir = Dir::new();
    let mut from = open_drawing(&dir, &drawing());
    format_text(&mut from, "Navy", json!({ "bold": true, "start": 1, "end": 3 }));
    let id = id_of(from.document().unwrap(), 0, "Navy");
    run(&mut from, "edit.copy", json!({ "ids": [id] }));
    let copied = from.clipboard_fragment().unwrap().unwrap().fragment;
    let mut s = blank_session();
    run(&mut s, "file.save_as", json!({ "path": dir.path("into.vsdx") }));
    s.receive_clipboard(ClipboardOffer::Shapes(&copied)).unwrap();
    let pasted = run(&mut s, "edit.paste", json!({}));
    let id = pasted["ids"][0].clone();
    let shown = |s: &mut Session| run(s, "shape.formatting", json!({ "ids": [id], "start": 1, "end": 3 }))["shapes"][0]["color"].clone();
    assert_eq!(shown(&mut s), json!(WHITE), "{pasted}");
    run(&mut s, "file.save", json!({}));
    assert!(!bytes_hold(&dir.read("into.vsdx"), "DiaCraftAutomaticColor"));
    let mut again = open_bytes_in(&Dir::new(), "b.vsdx", &dir.read("into.vsdx"));
    assert_eq!(shown(&mut again), json!(WHITE), "as the file says it");
}

/// Whether a part of the package `bytes` holds `mark`.
fn bytes_hold(bytes: &[u8], mark: &str) -> bool {
    let mut archive = Archive::read(bytes, &Limits::default()).unwrap();
    let holds = |part: Vec<u8>| part.windows(mark.len()).any(|at| at == mark.as_bytes());
    (0..archive.entries().len()).any(|at| holds(archive.inflate(at, &mut Work::default()).unwrap()))
}

#[test]
fn a_diacraft_file_keeps_the_letters_automatic() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing());
    format_text(&mut s, "Cream", json!({ "bold": true, "start": 1, "end": 3 }));
    run(&mut s, "file.save_as", json!({ "path": dir.path("a.diacraft") }));
    let mut again = open_bytes_in(&Dir::new(), "b.diacraft", &dir.read("a.diacraft"));
    assert_eq!((letters(&mut again, "Navy"), letters(&mut again, "Cream")), (json!(WHITE), json!(BLACK)));
    fill(&mut again, "Cream", "#000080");
    for (start, end) in [(0, 1), (1, 3), (3, 5)] {
        assert_eq!(formatting(&mut again, "Cream", Some((start, end)))["color"], json!(WHITE), "{start}..{end}");
    }
}

#[test]
fn a_draw_io_file_an_svg_and_a_pdf_hold_the_colour_that_is_drawn() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing());
    run(&mut s, "file.export", json!({ "path": dir.path("a.drawio") }));
    let drawio = String::from_utf8(dir.read("a.drawio")).unwrap().to_ascii_lowercase();
    assert!(drawio.contains("fontcolor=#ffffff"), "{drawio}");
    run(&mut s, "file.export", json!({ "path": dir.path("a.pdf") }));
    let glyphs = readback::read(&dir.read("a.pdf")).glyphs;
    let said: BTreeSet<(String, [u8; 4])> = glyphs.into_iter().map(|glyph| (glyph.text, glyph.rgba)).filter(|(text, _)| text == "A").collect();
    assert_eq!(said, BTreeSet::from([("A".to_owned(), [0, 0, 0, 255]), ("A".to_owned(), [255; 4])]));
    // The page is white too, so the white words are what goes when their shape gets a light fill.
    let mut whites = |name: &str| {
        run(&mut s, "file.export", json!({ "path": dir.path(name) }));
        let svg = String::from_utf8(dir.read(name)).unwrap().to_ascii_lowercase();
        let count = svg.matches("#ffffff").count() + svg.matches("#fff\"").count();
        fill(&mut s, "Navy", "#ffffcc");
        count
    };
    let (dark, light) = (whites("dark.svg"), whites("light.svg"));
    assert!(dark > light, "{dark} and {light}");
}

#[test]
fn unstated_diacraft_letters_stay_black_across_drawing_formats() {
    let dir = Dir::new();
    let mut made = drawing();
    made.generator = "DiaCraft/0.3.0".to_owned();
    let mut opened = open_drawing(&dir, &made);
    let colour_at_open = letters(&mut opened, "Navy");
    fill(&mut opened, "Navy", "#202040");
    run(&mut opened, "file.save", json!({}));
    let mut odg = open_bytes_in(&dir, "edited.odg", &dir.read("a.odg"));
    let colour_in_odg = letters(&mut odg, "Navy");

    run(&mut opened, "file.save_as", json!({ "path": dir.path("letters.diacraft") }));
    let mut native = open_bytes_in(&dir, "native.diacraft", &dir.read("letters.diacraft"));
    let colour_in_native = letters(&mut native, "Navy");
    run(&mut native, "file.save_as", json!({ "path": dir.path("from-native.odg") }));
    let mut from_native = open_bytes_in(&dir, "back.odg", &dir.read("from-native.odg"));
    let colour_after_native = letters(&mut from_native, "Navy");

    run(&mut opened, "file.save_as", json!({ "path": dir.path("letters.vsdx") }));
    let vsdx_bytes = dir.read("letters.vsdx");
    let mut vsdx = open_bytes_in(&dir, "back.vsdx", &vsdx_bytes);
    let colour_in_vsdx = letters(&mut vsdx, "Navy");

    for (stage, colour) in [
        ("open", colour_at_open),
        ("edited ODG", colour_in_odg),
        ("native", colour_in_native),
        ("ODG through native", colour_after_native),
        ("VSDX", colour_in_vsdx),
    ] {
        assert_eq!(colour, json!(BLACK), "{stage}");
    }
    assert!(!bytes_hold(&vsdx_bytes, "#FFFFFF"));
}
