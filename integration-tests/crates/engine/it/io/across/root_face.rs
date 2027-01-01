//! A drawing saved as a VSDX file names, on its root style, the face and language cells the reference application needs, and the drawing this program reads from that file is
//! the drawing it had: the same faces on its shapes, the same faces missing, and a second save that changes nothing.
//!
//! A save into that file keeps what the file holds for these cells: the cells, and the row of the face they name in the font table.
//!
//! Every input is built here.

mod edited_root;
mod formatted_again;
mod row_faces;

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_doc::{CellAddr, Lookup, RowKey};
use diacraft_engine::{ClipboardOffer, Session, check};
use diacraft_fonts::FontDb;
use diacraft_render::{Renderer, SkipKind, View};
use diacraft_testkit::mxfile::{mxfile, plain_page};
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape};
use serde_json::json;

use crate::support::native_common::{Dir, pinned};
use crate::{check_session, run};

/// An edit of the drawing, and the font table the file lists after the save that follows it.
type Step = (fn(&mut Session), &'static [&'static str]);

/// Three boxes with words: one naming Helvetica alone, one naming no face, one naming Arial.
fn three_shapes() -> Vec<u8> {
    let cells: String = [("a", "fontFamily=Helvetica;", 40), ("b", "", 240), ("c", "fontFamily=Arial;", 440)]
        .iter()
        .map(|(id, style, x)| {
            format!(
                r#"<mxCell id="{id}" value="Words of {id}" style="{style}" vertex="1" parent="1"><mxGeometry x="{x}" y="100" width="160" height="60" as="geometry"/></mxCell>"#
            )
        })
        .collect();
    mxfile(&[plain_page("Page-1", &cells)]).into_bytes()
}

fn opened(dir: &Dir, name: &str) -> Session {
    let mut s = pinned();
    run(&mut s, "file.open", json!({ "path": dir.path(name) }));
    check_session(&s).unwrap_or_else(|e| panic!("{e}"));
    s
}

fn shape_ids(s: &Session) -> Vec<u32> {
    let page = s.document().and_then(|d| d.pages.get(0)).expect("a page");
    page.shapes.iter().map(|shape| shape.id).collect()
}

/// The face `shape.formatting` names for each shape, by its ID.
fn faces(s: &mut Session) -> BTreeMap<u32, String> {
    let ids = shape_ids(s);
    let said = run(s, "shape.formatting", json!({ "ids": ids }));
    said["shapes"]
        .as_array()
        .expect("the shapes")
        .iter()
        .map(|shape| (u32::try_from(shape["id"].as_u64().expect("an id")).expect("an id"), shape["font"].to_string()))
        .collect()
}

/// How many faces the first page's picture names as missing, drawn with the bundled faces (which hold no Calibri).
fn missing_faces(s: &Session) -> usize {
    let doc = s.document().expect("a drawing");
    let view = View::fit_page(doc, 1, 96.0).expect("a view");
    let drawn = Renderer::with_shared_fonts(Arc::new(FontDb::bundled())).render(doc, 1, &view);
    drawn.count(SkipKind::FaceStandIn)
}

/// The document part of the VSDX file at `path`.
fn document_part(path: &str) -> diacraft_opc::xml::El {
    let bytes = std::fs::read(path).unwrap();
    let package = diacraft_opc::Package::read(&bytes, &diacraft_opc::Limits::default()).unwrap();
    let name = package.parts().find(|name| name.ends_with("/document.xml")).expect("a document part").to_owned();
    diacraft_opc::xml::parse(package.part(&name).expect("listed")).unwrap()
}

/// The `NameU` of every face of the font table of the VSDX file at `path`.
fn font_table(path: &str) -> Vec<String> {
    let document = document_part(path);
    let table = document.child("FaceNames");
    table.map_or_else(Vec::new, |table| table.children_named("FaceName").filter_map(|face| face.attr("NameU").map(str::to_owned)).collect())
}

/// The `N` and `V` of the cells of row 0 of the `Character` section of style 0 of the VSDX file at `path`.
fn root_row(path: &str) -> BTreeMap<String, String> {
    let document = document_part(path);
    let styles = document.child("StyleSheets").expect("style sheets");
    let root = styles.children_named("StyleSheet").find(|s| s.attr("ID") == Some("0")).expect("style 0");
    let section = root.children_named("Section").find(|s| s.attr("N") == Some("Character")).expect("a Character section");
    let row = section.children_named("Row").find(|r| r.attr("IX") == Some("0")).expect("row 0");
    row.children_named("Cell").map(|c| (c.attr("N").unwrap_or("").to_owned(), c.attr("V").unwrap_or("").to_owned())).collect()
}

fn the_four_cells(path: &str, language: &str) {
    let row = root_row(path);
    for (name, value) in [("Font", "Calibri"), ("AsianFont", "0"), ("ComplexScriptFont", "0"), ("LangID", language)] {
        assert_eq!(row.get(name).map(String::as_str), Some(value), "{name}");
    }
}

/// The faces the three face cells of the root style name, as this program reads them: 0 and empty name none.
fn root_faces(s: &Session) -> Vec<Option<String>> {
    let style = s.document().and_then(|d| d.style(0)).expect("a root");
    ["Font", "AsianFont", "ComplexScriptFont"]
        .iter()
        .map(|name| {
            let addr = CellAddr::in_row("Character", None, RowKey::Ix(0), name);
            match style.sheet.lookup(&addr) {
                Lookup::Found(cell) => cell.value.as_ref().map(|value| value.text().to_owned()).filter(|face| face != "0" && !face.is_empty()),
                _ => None,
            }
        })
        .collect()
}

/// Saves `s` as `name`, then holds the drawing read from it up against what `s` reads: the faces and the missing faces, the root's faces, and a second save that writes the same bytes.
fn saved_and_opened_again(s: &mut Session, dir: &Dir, name: &str, language: &str) -> Session {
    let (shown, missing, root) = (faces(s), missing_faces(s), root_faces(s));
    run(s, "file.save_as", json!({ "path": dir.path(name) }));
    check_session(s).unwrap_or_else(|e| panic!("{e}"));
    the_four_cells(&dir.path(name), language);
    let mut again = opened(dir, name);
    assert_eq!(faces(&mut again), shown, "{name}: the faces the shapes are shown in");
    assert_eq!(missing_faces(&again), missing, "{name}: the faces the picture misses");
    assert_eq!(root_faces(&again), root, "{name}: the faces of the root");
    let bytes = std::fs::read(dir.path(name)).unwrap();
    let said = run(&mut again, "file.save", json!({}));
    assert_eq!(std::fs::read(dir.path(name)).unwrap(), bytes, "{name}: a second save is no edit ({said})");
    again
}

#[test]
fn a_drawio_drawing_saved_as_vsdx_names_the_four_cells_and_reads_as_it_did() {
    let dir = Dir::new();
    let mut s = pinned();
    run(&mut s, "file.open", json!({ "path": dir.write("three.drawio", &three_shapes()) }));
    saved_and_opened_again(&mut s, &dir, "three.vsdx", "en-US");
}

#[test]
fn a_new_drawing_saved_as_vsdx_names_the_four_cells_and_reads_as_it_did() {
    let dir = Dir::new();
    let mut s = pinned();
    run(&mut s, "file.new", json!({}));
    let id = crate::draw::shapes::edit::drop_shape(&mut s, "rectangle", 3.0, 4.0);
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "Words" }));
    saved_and_opened_again(&mut s, &dir, "new.vsdx", "en-US");
}

#[test]
fn a_new_drawing_in_the_language_a_person_edits_in_names_it_on_its_root() {
    let dir = Dir::new();
    let mut s = pinned();
    s.set_editing_languages(&["de-DE".to_owned()]);
    run(&mut s, "file.new", json!({}));
    crate::draw::shapes::edit::drop_shape(&mut s, "rectangle", 3.0, 4.0);
    run(&mut s, "file.save_as", json!({ "path": dir.path("german.vsdx") }));
    the_four_cells(&dir.path("german.vsdx"), "de-DE");
}

#[test]
fn a_drawio_drawing_of_a_person_who_edits_in_german_names_german_and_reads_back_without_a_language() {
    let dir = Dir::new();
    let mut s = pinned();
    s.set_editing_languages(&["de-DE".to_owned()]);
    run(&mut s, "file.open", json!({ "path": dir.write("three.drawio", &three_shapes()) }));
    run(&mut s, "file.save_as", json!({ "path": dir.path("german.vsdx") }));
    the_four_cells(&dir.path("german.vsdx"), "de-DE");
    let again = opened(&dir, "german.vsdx");
    let doc = again.document().expect("a drawing");
    assert_eq!(diacraft_doc::lang::stated_language(doc), None, "the drawing states no language of its own");
}

#[test]
fn a_drawing_of_a_built_in_template_saved_as_vsdx_names_the_four_cells_and_reads_as_it_did() {
    let dir = Dir::new();
    let mut s = pinned();
    run(&mut s, "file.new", json!({ "template": "basic_flowchart" }));
    let id = crate::draw::shapes::edit::drop_shape(&mut s, "rectangle", 3.0, 4.0);
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "Words" }));
    saved_and_opened_again(&mut s, &dir, "flow.vsdx", "en-US");
}

#[test]
fn an_opendocument_drawing_saved_across_as_vsdx_names_the_four_cells_and_reads_as_it_did() {
    let dir = Dir::new();
    let mut made = pinned();
    run(&mut made, "file.new", json!({}));
    let id = crate::draw::shapes::edit::drop_shape(&mut made, "rectangle", 3.0, 4.0);
    run(&mut made, "shape.set_text", json!({ "id": id, "text": "Words" }));
    run(&mut made, "file.save_as", json!({ "path": dir.path("source.odg") }));
    let mut s = opened(&dir, "source.odg");
    saved_and_opened_again(&mut s, &dir, "across.vsdx", "en-US");
}

/// A drawing from a VSDX file of DiaCraft's is saved as an `.odg`, and that as a VSDX file again: the root of the last file names the faces, as the first's did, whatever the look of a word is. The words of the `.odg`
/// name the default face only by chance, so its data has to say that the face is DiaCraft's to state.
#[test]
fn a_vsdx_drawing_saved_by_way_of_an_odg_names_the_faces_on_its_root_again() {
    let looks = [
        json!({}),
        json!({ "bold": true }),
        json!({ "color": "#FF0000" }),
        json!({ "color": "theme:accent2" }),
        json!({ "color": "#FF0000", "font": "Carlito" }),
    ];
    for look in looks {
        let dir = Dir::new();
        let mut s = pinned();
        run(&mut s, "file.new", json!({}));
        let id = crate::draw::shapes::edit::drop_shape(&mut s, "rectangle", 3.0, 4.0);
        run(&mut s, "shape.set_text", json!({ "id": id, "text": "plain marked end" }));
        if look != json!({}) {
            let mut call = look.clone();
            (call["ids"], call["start"], call["end"]) = (json!([id]), json!(6), json!(12));
            run(&mut s, "text.format", call);
        }
        for name in ["first.vsdx", "between.odg", "last.vsdx"] {
            saved_with_no_loss(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
            s = opened(&dir, name);
        }
        assert_eq!(root_faces(&s), [None, None, None], "{look}: the faces are the file's and not the drawing's");
        the_root_states_the_faces(&dir.path("last.vsdx"));
        let table = font_table(&dir.path("last.vsdx"));
        assert_eq!(table.iter().filter(|name| *name == "Calibri").count(), 1, "{look}: {table:?}");
    }
}

// ----------------------------------------------------------------------------------------------------------------------- saves into the file

/// The root style of the file at `path` states the three face cells.
fn the_root_states_the_faces(path: &str) {
    let row = root_row(path);
    for (cell, value) in [("Font", "Calibri"), ("AsianFont", "0"), ("ComplexScriptFont", "0")] {
        assert_eq!(row.get(cell).map(String::as_str), Some(value), "{path}: {cell}");
    }
}

/// The file `name` states the three face cells on its root, lists `table` as its faces, and reads back as the drawing `s` holds.
fn the_file_keeps_the_faces(s: &Session, dir: &Dir, name: &str, table: &[&str]) {
    let path = dir.path(name);
    the_root_states_the_faces(&path);
    assert_eq!(font_table(&path), table, "{name}: the font table");
    let again = opened(dir, name);
    assert_eq!(root_faces(&again), root_faces(s), "{name}: the faces of the root");
    let read = again.document().expect("a drawing");
    match check::compare(s.document().expect("a drawing"), read, false) {
        check::Outcome::Checked(found) => assert!(found.classes.is_empty(), "{name}: {:?}", found.classes),
        other => panic!("{name}: {other:?}"),
    }
}

/// Saves `s` by `command`: the check after the save names no loss.
fn saved_with_no_loss(s: &mut Session, command: &str, params: serde_json::Value) {
    let said = run(s, command, params);
    check_session(s).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(said["checked"]["classes"], json!([]), "{said}");
}

fn save(s: &mut Session) {
    saved_with_no_loss(s, "file.save", json!({}));
}

fn face_of_the_first_shape(s: &mut Session, font: &str) {
    let id = shape_ids(s)[0];
    run(s, "text.format", json!({ "ids": [id], "font": font }));
}

/// A new drawing with one box, saved as `new.vsdx`, with words in the box when `words` is set.
fn a_new_drawing_saved(dir: &Dir, words: bool) -> Session {
    let mut s = pinned();
    run(&mut s, "file.new", json!({}));
    let id = crate::draw::shapes::edit::drop_shape(&mut s, "rectangle", 3.0, 4.0);
    if words {
        run(&mut s, "shape.set_text", json!({ "id": id, "text": "Word" }));
    }
    saved_with_no_loss(&mut s, "file.save_as", json!({ "path": dir.path("new.vsdx") }));
    the_file_keeps_the_faces(&s, dir, "new.vsdx", &["Calibri"]);
    s
}

/// A face set on the box, a save, `edit`, and a third save: the file holds the faces after each save.
fn a_face_then_an_edit(words: bool, edit: impl FnOnce(&mut Session)) {
    let dir = Dir::new();
    let mut s = a_new_drawing_saved(&dir, words);
    face_of_the_first_shape(&mut s, "Carlito");
    save(&mut s);
    the_file_keeps_the_faces(&s, &dir, "new.vsdx", &["Calibri", "Carlito"]);
    edit(&mut s);
    save(&mut s);
    the_file_keeps_the_faces(&s, &dir, "new.vsdx", &["Calibri", "Carlito"]);
}

fn add_a_page(s: &mut Session) {
    run(s, "page.add", json!({}));
}

fn move_the_box(s: &mut Session) {
    let id = shape_ids(s)[0];
    run(s, "shape.move", json!({ "ids": [id], "dx": 1.0, "dy": 0.0 }));
}

#[test]
fn a_third_save_after_a_face_and_a_page_keeps_the_face_of_the_base_style() {
    a_face_then_an_edit(false, add_a_page);
}

#[test]
fn a_third_save_of_a_box_with_words_keeps_the_face_of_the_base_style() {
    a_face_then_an_edit(true, add_a_page);
}

#[test]
fn a_third_save_after_a_face_and_a_move_keeps_the_face_of_the_base_style() {
    a_face_then_an_edit(true, move_the_box);
}

/// Four saves into the file, with a face, a page, a move and a second face between them. With `reopen`, the drawing is closed and opened again after each save.
fn four_saves(reopen: bool) {
    let dir = Dir::new();
    let mut s = a_new_drawing_saved(&dir, true);
    let edits: [Step; 4] = [
        (|s| face_of_the_first_shape(s, "Carlito"), &["Calibri", "Carlito"]),
        (add_a_page, &["Calibri", "Carlito"]),
        (move_the_box, &["Calibri", "Carlito"]),
        (|s| face_of_the_first_shape(s, "Arimo"), &["Calibri", "Carlito", "Arimo"]),
    ];
    for (edit, table) in edits {
        if reopen {
            s = opened(&dir, "new.vsdx");
        }
        edit(&mut s);
        save(&mut s);
        the_file_keeps_the_faces(&s, &dir, "new.vsdx", table);
    }
}

#[test]
fn four_saves_with_a_face_a_page_and_a_move_between_them_keep_the_faces_of_the_file() {
    four_saves(false);
}

#[test]
fn four_saves_of_a_drawing_opened_again_between_them_keep_the_faces_of_the_file() {
    four_saves(true);
}

#[test]
fn a_save_as_over_the_same_file_keeps_the_face_of_the_base_style() {
    let dir = Dir::new();
    let mut s = a_new_drawing_saved(&dir, true);
    face_of_the_first_shape(&mut s, "Carlito");
    for _ in 0..2 {
        saved_with_no_loss(&mut s, "file.save_as", json!({ "path": dir.path("new.vsdx") }));
        the_file_keeps_the_faces(&s, &dir, "new.vsdx", &["Calibri", "Carlito"]);
        add_a_page(&mut s);
    }
    save(&mut s);
    the_file_keeps_the_faces(&s, &dir, "new.vsdx", &["Calibri", "Carlito"]);
}

/// A drawing of the format `source`, saved across as `across.vsdx` from the model alone, then saved into that file twice, with a face set before the first.
fn a_drawing_saved_across_then_into_the_file(source: &str) {
    let dir = Dir::new();
    let mut made = pinned();
    run(&mut made, "file.new", json!({}));
    let id = crate::draw::shapes::edit::drop_shape(&mut made, "rectangle", 3.0, 4.0);
    run(&mut made, "shape.set_text", json!({ "id": id, "text": "Words" }));
    run(&mut made, "file.save_as", json!({ "path": dir.path(source) }));
    let mut s = opened(&dir, source);
    run(&mut s, "file.save_as", json!({ "path": dir.path("across.vsdx") }));
    face_of_the_first_shape(&mut s, "Carlito");
    save(&mut s);
    add_a_page(&mut s);
    save(&mut s);
    the_root_states_the_faces(&dir.path("across.vsdx"));
    let table = font_table(&dir.path("across.vsdx"));
    assert_eq!(table.iter().filter(|name| *name == "Calibri").count(), 1, "{source}: {table:?}");
}

#[test]
fn an_opendocument_drawing_saved_across_keeps_the_face_of_the_base_style_at_later_saves() {
    a_drawing_saved_across_then_into_the_file("source.odg");
}

#[test]
fn a_diacraft_drawing_saved_across_keeps_the_face_of_the_base_style_at_later_saves() {
    a_drawing_saved_across_then_into_the_file("source.diacraft");
}

/// A shape of another program's drawing, whose face tells more than its name, pasted into a new drawing: the drawing's own row stands for the default face, once, and the root keeps its cells at every
/// save. (A file opened anew then holds them as its own, as that of a table that tells more of the face does.)
#[test]
fn a_pasted_shape_that_brings_its_own_face_keeps_the_face_of_the_base_style() {
    let dir = Dir::new();
    let cells = r#"<Cell N="PinX" V="2"/><Cell N="PinY" V="2"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/><Section N="Character"><Row IX="0"><Cell N="Font" V="Calibri"/></Row></Section><Text>Word</Text>"#;
    let foreign = VsdxBuilder::new()
        .face_names(r#"<FaceName NameU="Calibri" UnicodeRanges="-536859905 -1073711013 9 0"/>"#)
        .page(PageSpec::new(1, "Page-1").shapes(&shape(1, cells)))
        .build();
    let mut other = pinned();
    run(&mut other, "file.open", json!({ "path": dir.write("other.vsdx", &foreign) }));
    run(&mut other, "edit.copy", json!({ "ids": [1], "page": 1 }));
    let copied = crate::draw::copy::clip_shapes::fragment_of(&other);
    let mut s = pinned();
    run(&mut s, "file.new", json!({}));
    let path = dir.path("new.vsdx");
    saved_with_no_loss(&mut s, "file.save_as", json!({ "path": path }));
    s.receive_clipboard(ClipboardOffer::Shapes(&copied)).expect("the shape is read");
    run(&mut s, "edit.paste", json!({ "page": 1 }));
    for edit in [None, Some(add_a_page as fn(&mut Session))] {
        if let Some(edit) = edit {
            edit(&mut s);
        }
        save(&mut s);
        the_root_states_the_faces(&path);
        assert_eq!(font_table(&path), ["Calibri"]);
    }
}
