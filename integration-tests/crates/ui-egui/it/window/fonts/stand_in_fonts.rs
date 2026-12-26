//! The findings mark says which font is missing and what the text is drawn in. A drawing made by DiaCraft names Liberation Sans for its text (its
//! built-in themes do), which a Linux desktop usually has and the browser's bundled faces do not: the mark is right there (the text is drawn in
//! another face where the file's is not installed, on a Mac or a Windows machine as well), and its words name the font and the face that drew it. The
//! window of these tests draws with the bundled faces only, as the browser does.
//!
//! The one row the VSDX writer puts in the font table of a drawing whose table is empty (Arial: MS-VSDX asks for a row, and no cell names it), which
//! every built-in template holds, is an unused declared face: no text is set in it, so a window whose faces lack Arial draws nothing in a stand-in
//! for it. The check after a save looks for such a face only where a cell names it (the engine's `save_check_faces.rs`). On faces without Arial, a
//! new drawing made, saved, reopened and saved again in each format shows no font in its findings and no missing font in its save card, and a drawing
//! whose text is set in Arial still says so, before and after a save.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

use diacraft_container::zip::Archive;
use diacraft_fonts::FontDb;
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape};
use diacraft_ui_egui::{ControlRequest, SavePicker};
use egui::Key;
use serde_json::json;

use crate::edit::text::editing::key;
use crate::files::fixture::{placed, rectangle};
use crate::files::saving::ctrl_shift;
use crate::support::{Rest, TempDir, Window, call, controlled, controlled_with, send};

/// One test for each part of the walk over the blank drawing and the built-in templates, and the list of the parts that have one.
macro_rules! parts {
    ($($name:ident: $part:expr,)*) => {
        $(
            #[test]
            fn $name() {
                no_font_said_of_new_drawings($part);
            }
        )*

        const TESTED_PARTS: &[usize] = &[$($part),*];
    };
}

/// The number of parts the walk is split in, so that each test is short.
const PARTS: usize = 24;
/// The lines of the list behind the status bar's mark of the window's drawing, after the picture of full quality has arrived.
fn findings_of(w: &mut Window, tx: &Sender<ControlRequest>) -> Vec<String> {
    w.rest();
    w.advance(Duration::from_millis(250));
    w.step();
    w.step();
    let inspected = call(w, tx, "ui.inspect", json!({})).unwrap();
    inspected["findings"]["lines"].as_array().unwrap().iter().map(|l| l.as_str().unwrap().to_owned()).collect()
}

/// The lines of the list behind the status bar's mark, after the picture of full quality has arrived.
fn findings_after(commands: &[(&str, serde_json::Value)]) -> Vec<String> {
    let (mut w, tx) = controlled();
    for (command, params) in commands {
        call(&mut w, &tx, "engine.execute", json!({"command": command, "params": params})).unwrap();
    }
    findings_of(&mut w, &tx)
}

/// A window on a control inbox whose Save dialog answers each of `paths` in turn.
fn saving_window(paths: Vec<PathBuf>) -> (Window, Sender<ControlRequest>) {
    let queue = Arc::new(std::sync::Mutex::new(paths.into_iter().collect::<std::collections::VecDeque<_>>()));
    let picker: SavePicker = Arc::new(move |_| queue.lock().unwrap().pop_front());
    controlled_with(move |app| app.with_save_picker(picker))
}

/// Save As from the window (Ctrl+Shift+S, the dialog answering the next path): the parts of the save card it leaves, the engine's words (empty when there is no card).
fn save_as(w: &mut Window, to: &Path) -> Vec<String> {
    key(w, Key::S, ctrl_shift());
    w.rest();
    assert!(to.exists(), "the window saved {}", to.display());
    w.state().save_note().map(<[String]>::to_vec).unwrap_or_default()
}

/// Opens `path` as the window does (`file.open` is read on a thread of the window's and answered when it is in place).
fn open_in(w: &mut Window, tx: &Sender<ControlRequest>, path: &Path) {
    let answer = send(tx, "engine.execute", json!({"command": "file.open", "params": {"path": path.to_str().unwrap()}}));
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(30) {
        w.step();
        if let Ok(reply) = answer.try_recv() {
            reply.unwrap_or_else(|e| panic!("{} opened: {e}", path.display()));
            w.rest();
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("{} was not opened in 30 s", path.display());
}

/// What a window says of fonts: the lines and parts of `said` that name one.
fn of_fonts(said: &[String]) -> Vec<String> {
    said.iter().filter(|line| line.to_lowercase().contains("font")).cloned().collect()
}

/// The faces of these windows lack Arial, which the test is about: a machine without it.
fn faces_without_arial() {
    let bundled = FontDb::bundled();
    assert!(!bundled.has_family("Arial"), "the bundled faces hold no Arial: {:?}", bundled.families());
}

/// A new drawing, blank (`None`) or from a built-in template, saved from the window as `ext`, opened again and saved as each of the three main formats: every line of the
/// findings and every part of a save card that names a font, as `template.ext: where: what`.
fn fonts_said_of_a_new_drawing(dir: &TempDir, template: Option<&str>, ext: &str) -> Vec<String> {
    let name = template.unwrap_or("blank");
    let first = dir.file(&format!("{name}.{ext}"));
    let again: Vec<PathBuf> = ["vsdx", "odg", "diacraft"].iter().map(|to| dir.file(&format!("{name}.{ext}.again.{to}"))).collect();
    let mut answers = vec![first.clone()];
    answers.extend(again.iter().cloned());
    let (mut w, tx) = saving_window(answers);
    let params = template.map_or_else(|| json!({}), |id| json!({ "template": id }));
    call(&mut w, &tx, "engine.execute", json!({"command": "file.new", "params": params})).unwrap();
    let mut said = Vec::new();
    let mut note = |when: &str, lines: Vec<String>| said.extend(of_fonts(&lines).into_iter().map(|line| format!("{name}.{ext}: {when}: {line}")));
    note("the new drawing", findings_of(&mut w, &tx));
    note("its first save", save_as(&mut w, &first));
    open_in(&mut w, &tx, &first);
    note("reopened", findings_of(&mut w, &tx));
    for to in &again {
        note(&format!("saved again as {}", to.display()), save_as(&mut w, to));
    }
    said
}

/// The new drawings of the part `part`: each of the blank one (`None`) and the built-in templates, with each of the three formats it is saved in first.
fn new_drawings(part: usize) -> Vec<(Option<&'static str>, &'static str)> {
    let templates = diacraft_engine::template::templates().iter().map(|t| Some(t.id));
    let drawings = std::iter::once(None).chain(templates);
    drawings.flat_map(|id| ["vsdx", "odg", "diacraft"].map(|ext| (id, ext))).skip(part).step_by(PARTS).collect()
}

/// The routes of [`fonts_said_of_a_new_drawing`] for the drawings of the part `part`: **a new drawing, blank or from any built-in template, saved as a VSDX file, an `.odg` or a `.diacraft` file,
/// opened again and saved as each format, names no font** on faces without Arial. The findings of the new and the reopened drawing hold no stand-in for the font table's unused row, and no save
/// card says a font is missing.
fn no_font_said_of_new_drawings(part: usize) {
    faces_without_arial();
    let dir = TempDir::new(&format!("default-font-{part}"));
    let said: Vec<String> = new_drawings(part).into_iter().flat_map(|(id, ext)| fonts_said_of_a_new_drawing(&dir, id, ext)).collect();
    assert!(said.is_empty(), "a drawing DiaCraft made, unmodified, names a font: {said:#?}");
}

parts! {
    a_new_drawing_saved_and_reopened_on_faces_without_arial_names_no_font_part_1: 0,
    a_new_drawing_saved_and_reopened_on_faces_without_arial_names_no_font_part_2: 1,
    a_new_drawing_saved_and_reopened_on_faces_without_arial_names_no_font_part_3: 2,
    a_new_drawing_saved_and_reopened_on_faces_without_arial_names_no_font_part_4: 3,
    a_new_drawing_saved_and_reopened_on_faces_without_arial_names_no_font_part_5: 4,
    a_new_drawing_saved_and_reopened_on_faces_without_arial_names_no_font_part_6: 5,
    a_new_drawing_saved_and_reopened_on_faces_without_arial_names_no_font_part_7: 6,
    a_new_drawing_saved_and_reopened_on_faces_without_arial_names_no_font_part_8: 7,
    a_new_drawing_saved_and_reopened_on_faces_without_arial_names_no_font_part_9: 8,
    a_new_drawing_saved_and_reopened_on_faces_without_arial_names_no_font_part_10: 9,
    a_new_drawing_saved_and_reopened_on_faces_without_arial_names_no_font_part_11: 10,
    a_new_drawing_saved_and_reopened_on_faces_without_arial_names_no_font_part_12: 11,
    a_new_drawing_saved_and_reopened_on_faces_without_arial_names_no_font_part_13: 12,
    a_new_drawing_saved_and_reopened_on_faces_without_arial_names_no_font_part_14: 13,
    a_new_drawing_saved_and_reopened_on_faces_without_arial_names_no_font_part_15: 14,
    a_new_drawing_saved_and_reopened_on_faces_without_arial_names_no_font_part_16: 15,
    a_new_drawing_saved_and_reopened_on_faces_without_arial_names_no_font_part_17: 16,
    a_new_drawing_saved_and_reopened_on_faces_without_arial_names_no_font_part_18: 17,
    a_new_drawing_saved_and_reopened_on_faces_without_arial_names_no_font_part_19: 18,
    a_new_drawing_saved_and_reopened_on_faces_without_arial_names_no_font_part_20: 19,
    a_new_drawing_saved_and_reopened_on_faces_without_arial_names_no_font_part_21: 20,
    a_new_drawing_saved_and_reopened_on_faces_without_arial_names_no_font_part_22: 21,
    a_new_drawing_saved_and_reopened_on_faces_without_arial_names_no_font_part_23: 22,
    a_new_drawing_saved_and_reopened_on_faces_without_arial_names_no_font_part_24: 23,
}

/// The parts together are the blank drawing and every built-in template in each of the three formats, each once, and every part has its test.
#[test]
fn the_parts_hold_every_new_drawing_in_every_format_once() {
    assert_eq!(TESTED_PARTS, (0..PARTS).collect::<Vec<_>>(), "a test for each part of the walk");
    let mut held: Vec<_> = (0..PARTS).flat_map(new_drawings).collect();
    let walked = held.len();
    held.sort_unstable();
    held.dedup();
    assert_eq!(held.len(), walked, "no drawing twice");
    assert_eq!(walked, 3 * (diacraft_engine::template::templates().len() + 1));
    assert!(held.contains(&(None, "odg")), "the blank drawing among them");
}

/// The words of the findings line for text blocks set in `face` that the machine lacks, up to the face that drew them.
fn stand_in_line(count: &str, face: &str) -> String {
    format!("{count} drawn in a stand-in font, as the font the file names is not on this machine: {face} (drawn in ")
}

/// **Control: a drawing whose text is genuinely set in Arial still says Arial is missing**, on the same faces, before and after a save as an `.odg`, and keeps the face: the file's
/// one row names Arial and no more (the row DiaCraft writes), a shape's text names it, the findings say one text block is drawn in a stand-in for it, the `.odg` declares the face
/// (no save card says a font is missing), and the drawing it reopens as still names Arial for the text and draws it in the same stand-in, so its layout is the same.
#[test]
fn a_drawing_whose_text_is_set_in_arial_still_says_so_and_keeps_the_face() {
    faces_without_arial();
    let dir = TempDir::new("default-font-used");
    let text = r#"<Section N="Character"><Row IX="0"><Cell N="Font" V="Arial"/></Row></Section><Text>Router</Text>"#;
    let bytes = VsdxBuilder::new()
        .face_names(r#"<FaceName NameU="Arial"/>"#)
        .page(
            PageSpec::new(1, "Page-1")
                .sheet(r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/>"#)
                .shapes(&shape(1, &[placed(2.0, 2.0, 2.0, 1.0), rectangle(2.0, 1.0), text.to_owned()].concat())),
        )
        .build();
    let source = crate::files::fixture::write(dir.path(), "arial.vsdx", &bytes);
    let odg = dir.file("arial.odg");
    let (mut w, tx) = saving_window(vec![odg.clone()]);
    open_in(&mut w, &tx, &source);
    let before = findings_of(&mut w, &tx);
    let fonts_before = of_fonts(&before);
    assert_eq!(fonts_before.len(), 1, "one line for the one face: {before:?}");
    assert!(fonts_before[0].starts_with(&stand_in_line("1 text block", "Arial")), "{before:?}");
    let card = save_as(&mut w, &odg);
    assert!(of_fonts(&card).is_empty(), "the `.odg` declares the face the text uses: {card:?}");
    let content = part_text(&odg, "content.xml");
    assert!(content.contains("svg:font-family=\"Arial\"") || content.contains("svg:font-family=\"'Arial'\""), "the file declares Arial: {content}");
    open_in(&mut w, &tx, &odg);
    let after = findings_of(&mut w, &tx);
    assert_eq!(of_fonts(&after), fonts_before, "the reopened drawing's text is drawn in the same stand-in: {after:?}");
    let (page, id) = {
        let doc = w.state().session().document().unwrap();
        let page = doc.pages.iter().next().unwrap();
        (page.id, page.shapes.iter().map(|s| s.id).next().unwrap())
    };
    let look = call(&mut w, &tx, "engine.execute", json!({"command": "shape.formatting", "params": {"page": page, "ids": [id]}})).unwrap();
    assert_eq!(look["shapes"][0]["font"], json!("Arial"), "the text still names Arial: {look}");
}

/// The text of the part `name` of the package at `path`.
fn part_text(path: &Path, name: &str) -> String {
    let bytes = std::fs::read(path).unwrap();
    let mut archive = Archive::read(&bytes, &diacraft_container::Limits::default()).unwrap();
    let at = archive.entries().iter().position(|e| e.name == name).unwrap_or_else(|| panic!("no part {name}"));
    String::from_utf8(archive.inflate(at, &mut diacraft_container::Work::default()).unwrap()).unwrap()
}

#[test]
fn a_text_in_a_font_the_machine_lacks_names_the_font_and_the_face_that_drew_it() {
    let lines = findings_after(&[
        ("file.new", json!({})),
        ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0})),
        ("shape.set_text", json!({"id": 1, "text": "Router"})),
        ("text.format", json!({"ids": [1], "font": "Liberation Sans"})),
    ]);
    let line = lines.iter().find(|l| l.contains("stand-in font")).unwrap_or_else(|| panic!("a line for the font: {lines:?}"));
    assert!(
        line.starts_with("1 text block drawn in a stand-in font, as the font the file names is not on this machine: Liberation Sans (drawn in "),
        "{line}"
    );
    assert!(line.ends_with(')'), "{line}");
    assert_eq!(lines.len(), 1, "one line for the one font: {lines:?}");
    assert!(!lines.iter().any(|l| l.contains("or cut short")), "the old catch-all words are gone: {lines:?}");
}

/// A drawing whose text is in a face the machine has says nothing: the bundled face is asked for by name.
#[test]
fn a_text_in_a_face_the_machine_has_says_nothing() {
    let lines = findings_after(&[
        ("file.new", json!({})),
        ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0})),
        ("shape.set_text", json!({"id": 1, "text": "Router"})),
    ]);
    assert!(!lines.iter().any(|l| l.contains("stand-in")), "{lines:?}");
}
