//! The check after a save across an `.odg` and a `.vsdx` file: a run of one look that a `.vsdx` file states whole is no difference when an `.odg` says it by saying nothing.

use std::sync::Arc;

use diacraft_doc::Document;
use diacraft_engine::Session;
use diacraft_engine::check::{self, Class};
use serde_json::{Value, json};

use crate::io::check::save_check_misses::named;
use crate::run;
use crate::support::native_common::{Dir, opened, pinned};
use crate::support::odg_build::{Drawing, content_of, rect_on};

/// A box with no fill, whose letters stay black. (Those of the filled box `gr1` are drawn white, which a VSDX file has to say: DiaCraft's data then holds the rows of the text in the `.odg`.)
const OPEN_BOX: &str =
    r#"<style:style style:name="open" style:family="graphic"><style:graphic-properties draw:fill="none" draw:stroke="solid"/></style:style>"#;

/// A drawing made by commands: one rectangle with the words `plain marked end`, the middle word formatted by `marked`.
fn marked_drawing(marked: impl FnOnce(u32) -> Value) -> Session {
    let mut s = pinned();
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    let id = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": page, "x": 4.0, "y": 4.0 }))["id"].as_u64().unwrap();
    let id = u32::try_from(id).unwrap();
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "plain marked end" }));
    run(&mut s, "text.format", marked(id));
    s
}

/// The three legs of a visit: a new drawing saved as `a.odg`, that file opened and saved as `b.vsdx`, and that file opened and saved as `c.odg`. Each save names no class.
fn clean_trip(what: &str, marked: impl FnOnce(u32) -> Value) {
    let dir = Dir::new();
    let mut s = marked_drawing(marked);
    let first = run(&mut s, "file.save_as", json!({ "path": dir.path("a.odg") }));
    assert_eq!(first["checked"]["classes"], json!([]), "{what}, a.odg: {first}");
    let mut from_odg = opened(&dir.path("a.odg"));
    let second = run(&mut from_odg, "file.save_as", json!({ "path": dir.path("b.vsdx") }));
    assert_eq!(second["checked"]["classes"], json!([]), "{what}, b.vsdx: {second}");
    let mut from_vsdx = opened(&dir.path("b.vsdx"));
    let third = run(&mut from_vsdx, "file.save_as", json!({ "path": dir.path("c.odg") }));
    assert_eq!(third["checked"]["classes"], json!([]), "{what}, c.odg: {third}");
}

/// Takes the `FontScale` cell out of every `Character` row past the first of the shape of `doc`.
fn without_font_scale(doc: &mut Document) {
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    for at in 0..page.shapes.len() {
        if let Some(shape) = page.shapes.get_mut(at) {
            let shape = Arc::make_mut(shape);
            let sheet = Arc::make_mut(&mut shape.sheet);
            for section in sheet.sections.iter_mut().filter(|section| section.name.as_str() == "Character") {
                for row in Arc::make_mut(section).rows.iter_mut() {
                    let row = Arc::make_mut(row);
                    if row.ix.is_some_and(|ix| ix > 0) {
                        row.cells.remove("FontScale");
                    }
                }
            }
        }
    }
}

#[test]
pub(crate) fn a_bold_word_of_three_runs_comes_back_from_a_vsdx_file_to_an_odg_with_nothing_named() {
    clean_trip("a bold word", |id| json!({ "ids": [id], "start": 6, "end": 12, "bold": true }));
}

#[test]
pub(crate) fn a_red_word_of_three_runs_comes_back_from_a_vsdx_file_to_an_odg_with_nothing_named() {
    clean_trip("a red word", |id| json!({ "ids": [id], "start": 6, "end": 12, "color": "#FF0000" }));
}

#[test]
pub(crate) fn an_underlined_word_of_three_runs_comes_back_from_a_vsdx_file_to_an_odg_with_nothing_named() {
    clean_trip("an underlined word", |id| json!({ "ids": [id], "start": 6, "end": 12, "underline": true }));
}

#[test]
pub(crate) fn a_font_scale_of_eighty_percent_that_the_written_file_lacks_is_still_named() {
    let dir = Dir::new();
    let mut s = marked_drawing(|id| json!({ "ids": [id], "start": 6, "end": 12, "scale": 80 }));
    let saved = check::seams::with_tamper(without_font_scale, || run(&mut s, "file.save_as", json!({ "path": dir.path("a.odg") })));
    assert_eq!(named(&saved), vec![Class::TextFormatting.id().to_owned()], "{saved}");
}

#[test]
fn a_red_word_in_a_font_of_its_own_comes_back_from_a_vsdx_file_to_an_odg_with_nothing_named() {
    for font in ["Carlito", "Calibri"] {
        clean_trip(&format!("a red word in {font}"), |id| json!({ "ids": [id], "start": 6, "end": 12, "color": "#FF0000", "font": font }));
    }
}

/// The file of another program with a box of the words `words`, which stand in one `text:p`, the box of the style `look`, and the automatic styles `styles`: opened, saved as `b.vsdx`, and that file opened.
/// The first save names no class.
fn from_a_vsdx(dir: &Dir, look: &str, styles: &str, words: &str) -> Session {
    let mut drawing = Drawing::new().page(&rect_on(look, "Box", (2.0, 2.0, 4.0, 2.0), words));
    drawing.auto.push_str(OPEN_BOX);
    drawing.auto.push_str(styles);
    let mut s = opened(&dir.write("a.fodg", &drawing.flat_bytes()));
    let said = run(&mut s, "file.save_as", json!({ "path": dir.path("b.vsdx") }));
    assert_eq!(said["checked"]["classes"], json!([]), "b.vsdx: {said}");
    opened(&dir.path("b.vsdx"))
}

/// A bold word of another program's file, whose style says no more than that, comes back by way of a `.vsdx` as that file has it. The `.vsdx` states the whole row of the word, and the drawing from it holds for
/// each cell that the row was given the record that the style said nothing of it. The last file has no such cell and no such record, and is asked for neither: the letters are drawn with what the cell said.
#[test]
fn a_bold_word_of_another_programs_file_comes_back_from_a_vsdx_file_with_nothing_named() {
    let weight = r#"fo:font-weight="bold" style:font-weight-asian="bold" style:font-weight-complex="bold""#;
    let style = |more: &str| format!(r#"<style:style style:name="T1" style:family="text"><style:text-properties {weight}{more}/></style:style>"#);
    for (look, given) in [("open", ""), ("gr1", r##" fo:color="#ffffff""##)] {
        let dir = Dir::new();
        let mut s = from_a_vsdx(&dir, look, &style(""), r#"plain <text:span text:style-name="T1">marked</text:span> end"#);
        let said = run(&mut s, "file.save_as", json!({ "path": dir.path("c.odg") }));
        assert_eq!(said["checked"]["classes"], json!([]), "{look}, c.odg: {said}");
        let content = content_of(&std::fs::read(dir.path("c.odg")).unwrap());
        assert!(content.contains(&style(given)), "{look}: the style of the word says what the file's says: {content}");
    }
}

/// The same for a paragraph past the first with a style of its own, whose row the `.vsdx` states whole as well.
#[test]
fn a_paragraph_style_of_another_programs_file_comes_back_from_a_vsdx_file_with_nothing_named() {
    for says in [r#"fo:text-align="center""#, r#"fo:margin-left="0.5cm""#, r#"fo:line-height="150%""#] {
        let style = format!(r#"<style:style style:name="P7" style:family="paragraph"><style:paragraph-properties {says}/></style:style>"#);
        for look in ["open", "gr1"] {
            let dir = Dir::new();
            let mut s = from_a_vsdx(&dir, look, &style, r#"first</text:p><text:p text:style-name="P7">second"#);
            let said = run(&mut s, "file.save_as", json!({ "path": dir.path("c.odg") }));
            assert_eq!(said["checked"]["classes"], json!([]), "{look}, {says}: {said}");
            let content = content_of(&std::fs::read(dir.path("c.odg")).unwrap());
            assert!(content.contains(&style), "{look}: the style of the paragraph is the file's: {content}");
        }
    }
}

/// A record that a style stated none of a group is asked for where the row of the file says something of the group: the line height that the reader gives a row past the first. A file that lost it is told of.
#[test]
fn a_record_beside_a_row_that_says_something_is_still_asked_for() {
    let style = r#"<style:style style:name="P7" style:family="paragraph"><style:paragraph-properties fo:text-align="center"/></style:style>"#;
    let without_records = |doc: &mut Document| {
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let shape = Arc::make_mut(page.shapes.get_mut(0).unwrap());
        for paragraph in &mut Arc::make_mut(shape.text.as_mut().unwrap()).ext.make_mut().odf.paragraphs {
            paragraph.style.held.retain(|value| !(value.attrs.is_empty() && value.kept.is_empty()));
        }
    };
    let dir = Dir::new();
    let mut s = from_a_vsdx(&dir, "gr1", style, r#"first</text:p><text:p text:style-name="P7">second"#);
    let said = check::seams::with_tamper(without_records, || run(&mut s, "file.save_as", json!({ "path": dir.path("c.odg") })));
    assert_eq!(named(&said), vec![Class::TextFormatting.id().to_owned()], "{said}");
}
