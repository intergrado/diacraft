//! **What a VSDX file records of a span is not told as lost where the row says it.** DiaCraft's data in such a file holds, for a `text:span`, what the span's style stated beside what the cells of
//! the row say. Two records have no counterpart in the `.odg` saved from that file, though nothing is lost: the colour that the letters of the automatic colour were given (a VSDX file has no
//! automatic colour, `docs/commands/file.md`), which the span's style then states as the row does; and a record that says the span's style stated nothing of a group, for a span that would say
//! nothing and is not written. The rows are compared letter by letter.

use std::sync::Arc;

use diacraft_doc::{Cell, Document, RawAttrs, Value};
use diacraft_engine::Session;
use serde_json::json;

use super::odg_from_vsdx::Trip;
use crate::run;
use crate::support::odg_build::{Dir, Drawing, open_bytes_in, rect_on};

const DARK: &str = "#ff420e";
const LIGHT: &str = "#eeeeee";

/// A shape of the fill `fill` whose own text properties are `shape`, with one word in a span whose style states `span`.
fn word(fill: &str, shape: &str, span: &str) -> Vec<u8> {
    let word = rect_on("filled", "A", (2.0, 2.0, 4.0, 2.0), r#"<text:span text:style-name="T">word</text:span>"#);
    let face = r#"<style:font-face style:name="Arial" svg:font-family="Arial"/>"#;
    let mut drawing = Drawing::new().faces(face).page(&word.replace(r#" draw:text-style-name="P1""#, ""));
    drawing.auto.push_str(&format!(
        r#"<style:style style:name="filled" style:family="graphic"><style:graphic-properties draw:fill="solid" draw:fill-color="{fill}"/><style:text-properties {shape}/></style:style><style:style style:name="T" style:family="text"><style:text-properties {span}/></style:style>"#
    ));
    drawing.bytes()
}

/// The drawing saved as a VSDX file, which is what a person does who saves it as one and opens that.
fn as_vsdx(odg: &[u8]) -> Vec<u8> {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", odg);
    run(&mut s, "file.save_as", json!({ "path": dir.path("a.vsdx") }));
    dir.read("a.vsdx")
}

/// The word has the automatic colour, which is white on the dark fill.
#[test]
fn the_colour_given_to_a_word_of_a_span_is_not_told_as_lost() {
    Trip::of(&as_vsdx(&word(DARK, "", r#"fo:font-size="14pt""#))).same();
}

/// The shape's style says the size, the scale, the colour or the font, and the span's style says nothing of it.
#[test]
fn a_record_that_the_span_states_nothing_is_not_told_as_lost() {
    for shape in [r#"fo:font-size="14pt""#, r#"style:text-scale="80%""#, r##"fo:color="#ff0000""##, r#"style:font-name="Arial""#] {
        Trip::of(&as_vsdx(&word(LIGHT, shape, ""))).same();
    }
}

/// Puts `value` in the cell `name` of every `Character` row of the first shape.
fn put_in_the_rows(doc: &mut Document, name: &str, value: &str) {
    let shape = Arc::make_mut(doc.pages.get_mut(0).and_then(|page| Arc::make_mut(page).shapes.get_mut(0)).unwrap());
    for section in Arc::make_mut(&mut shape.sheet).sections.iter_mut().filter(|section| section.name.as_str() == "Character") {
        for row in Arc::make_mut(section).rows.iter_mut() {
            Arc::make_mut(row).cells.put(name, Cell::constant(Value::from_text(value)));
        }
    }
}

/// The dark word, opened from its VSDX file.
fn opened(dir: &Dir) -> Session {
    open_bytes_in(dir, "a.vsdx", &as_vsdx(&word(DARK, "", r#"fo:font-size="14pt""#)))
}

/// Saves the drawing as an `.odg` with `plant` changing the file that is read back: the classes that the check found.
fn classes_told(dir: &Dir, s: &mut Session, plant: impl FnMut(&mut Document) + 'static) -> Vec<String> {
    let said = diacraft_engine::check::seams::with_tamper(plant, || run(s, "file.save_as", json!({ "path": dir.path("b.odg") })));
    said["checked"]["classes"].as_array().unwrap().iter().map(|class| class["class"].as_str().unwrap().to_owned()).collect()
}

/// A file read back whose letters are of another colour than the drawing's is told.
#[test]
fn another_colour_in_the_file_read_back_is_still_told() {
    let dir = Dir::new();
    let mut s = opened(&dir);
    assert_eq!(classes_told(&dir, &mut s, |file| put_in_the_rows(file, "Color", "#00ff00")), ["text-formatting"]);
}

/// A drawing whose record says another colour than its row is still refused, and nothing is written.
#[test]
fn a_recorded_colour_that_the_row_does_not_say_is_still_refused() {
    let dir = Dir::new();
    let mut s = opened(&dir);
    s.edit("Test edit", |doc| {
        let shape = Arc::make_mut(doc.pages.get_mut(0).and_then(|page| Arc::make_mut(page).shapes.get_mut(0)).unwrap());
        for paragraph in &mut Arc::make_mut(shape.text.as_mut().unwrap()).ext.make_mut().odf.paragraphs {
            for value in paragraph.runs.iter_mut().flat_map(|run| run.style.held.iter_mut()) {
                value.attrs = RawAttrs::from_pairs([("fo:color", "#00ff00")]);
            }
        }
        Ok(())
    })
    .unwrap();
    let refused = s.execute("file.save_as", &json!({ "path": dir.path("b.odg") })).unwrap_err().to_string();
    assert!(refused.contains("could not match the drawing with its file"), "{refused}");
    assert!(!dir.files().iter().any(|name| name == "b.odg"));
}

/// The rows are compared for such a span all the same: a file read back whose letters are of another size is told.
#[test]
fn another_size_under_a_span_that_states_nothing_is_still_told() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.vsdx", &as_vsdx(&word(LIGHT, r#"fo:font-size="14pt""#, "")));
    assert_eq!(classes_told(&dir, &mut s, |file| put_in_the_rows(file, "Size", "0.5")), ["text-formatting"]);
}
