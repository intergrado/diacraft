//! **A text with formats in a VSDX file that is opened can be formatted again and saved.** The file states the default face in each row of letters past the first, and the drawing that is opened does not hold it
//! (`row_faces.rs`), so the save has to compare the file with what the file says, and not with the drawing as it was opened.
//!
//! Each case saves a drawing, opens it in a session of its own, edits it, saves it, and opens it once more: every letter has the look that it had before the save. Every input is built here.

use diacraft_doc::Document;
use diacraft_engine::Session;
use diacraft_engine::recovery::{self, Recovered};
use diacraft_testkit::fixtures::{LetterLook, every_shape, letter_looks, misnumbered_texts};
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape};
use serde_json::{Value, json};

use crate::io::disk::vsdx_words::vsdx_string_units::rewritten;
use crate::run;
use crate::support::native_common::{Dir, opened, pinned};

const LINE: &str = "Hallo schoene Welt";
const LINES: &str = "Erste Zeile rot\nZweite Zeile\nDritte Zeile klein";

/// A command and what it is given.
type Call = (&'static str, Value);

/// A look for the letters `start..end` of the box 1.
fn look(start: u32, end: u32, mut of: Value) -> Call {
    (of["ids"], of["start"], of["end"]) = (json!([1]), json!(start), json!(end));
    ("text.format", of)
}

/// A look for all the words of the box 1.
fn all(mut of: Value) -> Call {
    of["ids"] = json!([1]);
    ("text.format", of)
}

fn bold(start: u32, end: u32) -> Call {
    look(start, end, json!({ "bold": true }))
}

fn underlined(start: u32, end: u32) -> Call {
    look(start, end, json!({ "underline": true }))
}

fn calls(s: &mut Session, calls: &[Call]) {
    for (command, params) in calls {
        run(s, command, params.clone());
    }
}

/// A new drawing with one box, the shape 1, that holds `words` with the looks `looks`.
fn boxed(words: &str, looks: &[Call]) -> Session {
    let mut s = pinned();
    run(&mut s, "shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[1, 1], [4, 3]] }));
    run(&mut s, "shape.set_text", json!({ "id": 1, "page": 1, "text": words }));
    calls(&mut s, looks);
    s
}

/// The look of each letter of every shape and master shape.
fn looks_of(doc: &Document) -> Vec<Vec<LetterLook>> {
    every_shape(doc).iter().map(|(at, _)| letter_looks(doc, at)).collect()
}

/// Saves `s` with `command`, given `params`, and opens the file `name`, which has to hold every look that `s` has, in rows as the program that opens such a file reads them.
fn saved_and_opened(s: &mut Session, dir: &Dir, call: Call, name: &str, case: &str) -> Session {
    let now = saved_with_its_looks(s, dir, call, name, case);
    assert_eq!(misnumbered_texts(now.document().unwrap()), Vec::<String>::new(), "{case}");
    now
}

/// Saves with `call` and opens the file `name`: nothing is missing, and every letter looks as it did.
fn saved_with_its_looks(s: &mut Session, dir: &Dir, (command, params): Call, name: &str, case: &str) -> Session {
    let said = run(s, command, params);
    assert_eq!(said["checked"]["classes"], json!([]), "{case}: {said}");
    let now = opened(&dir.path(name));
    assert_eq!(looks_of(now.document().unwrap()), looks_of(s.document().unwrap()), "{case}");
    now
}

fn save_as(dir: &Dir, name: &str) -> Call {
    ("file.save_as", json!({ "path": dir.path(name) }))
}

/// What the box holds when the file is written, and the edits that follow an opening: what a person does with a text that has a format.
fn cases() -> Vec<(&'static str, &'static str, Vec<Call>, Vec<Call>)> {
    let middle = || vec![bold(6, 13)];
    let two = || vec![bold(0, 5), look(20, 26, json!({ "size": 18 }))];
    vec![
        ("the bold word underlined", LINE, middle(), vec![underlined(6, 13)]),
        ("a part of the bold word underlined", LINE, middle(), vec![underlined(8, 10)]),
        ("the bold taken off", LINE, middle(), vec![look(6, 13, json!({ "bold": false }))]),
        ("all bold", LINE, middle(), vec![all(json!({ "bold": true }))]),
        ("all red", LINE, middle(), vec![all(json!({ "color": "#FF0000" }))]),
        ("all larger", LINE, middle(), vec![all(json!({ "size": 20 }))]),
        ("all in another font", LINE, middle(), vec![all(json!({ "font": "Carlito" }))]),
        ("the bold word in another font", LINE, middle(), vec![look(6, 13, json!({ "font": "Carlito" }))]),
        ("the last word bold, the first underlined", LINE, vec![bold(14, 18)], vec![underlined(0, 5)]),
        ("another word bold", LINE, middle(), vec![bold(0, 5)]),
        ("a red word underlined", LINE, vec![look(6, 13, json!({ "color": "#FF0000" }))], vec![underlined(6, 13)]),
        ("a larger word underlined", LINE, vec![look(6, 13, json!({ "size": 20 }))], vec![underlined(6, 13)]),
        ("three lines, a word between two formats", LINES, two(), vec![underlined(9, 14)]),
        ("three lines, a word after two formats", LINES, two(), vec![underlined(35, 40)]),
        ("a title and its words, all of one size", "Titel\nText", vec![bold(0, 5)], vec![all(json!({ "size": 14 }))]),
        ("the box moved", LINE, middle(), vec![("shape.move", json!({ "ids": [1], "dx": 1.0, "dy": 0.0 }))]),
        (
            "the box moved and the word underlined",
            LINE,
            middle(),
            vec![("shape.move", json!({ "ids": [1], "dx": 1.0, "dy": 0.0 })), underlined(6, 13)],
        ),
        ("other words", LINE, middle(), vec![("shape.set_text", json!({ "id": 1, "page": 1, "text": "andere Worte" }))]),
        (
            "words typed into the bold one",
            LINE,
            middle(),
            vec![("shape.set_text", json!({ "id": 1, "page": 1, "text": "sehr ", "start": 6, "end": 6 }))],
        ),
    ]
}

/// Save, and Save As to another VSDX file.
#[test]
fn a_formatted_text_is_formatted_again_after_an_opening() {
    for (case, words, looks, edits) in cases() {
        let dir = Dir::new();
        saved_and_opened(&mut boxed(words, &looks), &dir, save_as(&dir, "a.vsdx"), "a.vsdx", case);
        for (call, name) in [(save_as(&dir, "b.vsdx"), "b.vsdx"), (("file.save", json!({})), "a.vsdx")] {
            let mut s = opened(&dir.path("a.vsdx"));
            calls(&mut s, &edits);
            saved_and_opened(&mut s, &dir, call, name, &format!("{case}, {name}"));
        }
    }
}

/// Open, format, save: three times, each time with an opening between. A save with no edit keeps the bytes: it has a session and a file of its own, since a save reads the file anew and would hide what the next one finds.
#[test]
fn three_rounds_of_open_format_and_save() {
    let dir = Dir::new();
    let mut s = saved_and_opened(&mut boxed(LINES, &[bold(0, 5)]), &dir, save_as(&dir, "a.vsdx"), "a.vsdx", "the first save");
    let rounds = [underlined(0, 5), look(3, 20, json!({ "color": "#FF0000" })), all(json!({ "size": 20 }))];
    for (round, edit) in rounds.into_iter().enumerate() {
        let bytes = dir.read("a.vsdx");
        run(&mut opened(&dir.write("copy.vsdx", &bytes)), "file.save", json!({}));
        assert_eq!(dir.read("copy.vsdx"), bytes, "round {round}: a save with no edit");
        calls(&mut s, &[edit]);
        s = saved_and_opened(&mut s, &dir, ("file.save", json!({})), "a.vsdx", &format!("round {round}"));
    }
}

/// The box is in a group with another, and the group holds words of its own.
#[test]
fn a_member_of_a_group_is_formatted_again() {
    let dir = Dir::new();
    let mut s = boxed(LINE, &[bold(6, 13)]);
    run(&mut s, "shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[5, 1], [7, 3]] }));
    run(&mut s, "shape.set_text", json!({ "id": 2, "page": 1, "text": LINE }));
    run(&mut s, "text.format", json!({ "ids": [2], "start": 0, "end": 5, "italic": true }));
    let group = run(&mut s, "shape.group", json!({ "ids": [1, 2] }))["id"].clone();
    run(&mut s, "shape.set_text", json!({ "id": group, "page": 1, "text": LINE }));
    run(&mut s, "text.format", json!({ "ids": [group], "start": 0, "end": 5, "bold": true }));
    let mut s = saved_and_opened(&mut s, &dir, save_as(&dir, "a.vsdx"), "a.vsdx", "the group");
    for id in [json!(1), group] {
        run(&mut s, "text.format", json!({ "ids": [id], "start": 0, "end": 13, "underline": true }));
        s = saved_and_opened(&mut s, &dir, ("file.save", json!({})), "a.vsdx", &format!("the words of {id}"));
    }
}

/// The words are those of a master, which is changed in its window, and then those that its instance has of its own.
#[test]
fn a_masters_words_and_its_instances_are_formatted_again() {
    let dir = Dir::new();
    let mut s = boxed(LINE, &[bold(6, 13)]);
    run(&mut s, "master.from_shapes", json!({ "page": 1, "shapes": [1], "name": "Kasten" }));
    let instance = run(&mut s, "shape.drop", json!({ "stencil": "document", "master": "Kasten", "page": 1, "x": 6.0, "y": 6.0 }))["id"].clone();
    let mut s = saved_and_opened(&mut s, &dir, save_as(&dir, "a.vsdx"), "a.vsdx", "the master");
    in_the_window_of_the_master(&mut s, json!({ "master": "Kasten" }));
    let mut s = saved_and_opened(&mut s, &dir, ("file.save", json!({})), "a.vsdx", "the master's words");
    run(&mut s, "text.format", json!({ "ids": [instance], "start": 0, "end": 5, "color": "#FF0000" }));
    let mut s = saved_and_opened(&mut s, &dir, ("file.save", json!({})), "a.vsdx", "the instance's words");
    run(&mut s, "text.format", json!({ "ids": [instance], "start": 0, "end": 5, "size": 20 }));
    saved_and_opened(&mut s, &dir, ("file.save", json!({})), "a.vsdx", "the instance's words again");
}

/// Underlines the first word in the window of a master, and closes it with its changes.
fn in_the_window_of_the_master(s: &mut Session, master: Value) {
    run(s, "master.edit", master);
    let shape = s.document().unwrap().page(1).unwrap().shapes.iter().next().unwrap().id;
    run(s, "text.format", json!({ "ids": [shape], "start": 6, "end": 13, "underline": true }));
    run(s, "master.close", json!({ "update": true }));
}

/// A face that the master takes after the file was written is the one of its instances, those with formats of their own among them: no row of the file goes on saying the default one.
#[test]
fn an_instance_follows_its_master_to_another_font() {
    let dir = Dir::new();
    let mut s = boxed(LINE, &[]);
    run(&mut s, "master.from_shapes", json!({ "page": 1, "shapes": [1], "name": "Kasten" }));
    let instance = run(&mut s, "shape.drop", json!({ "stencil": "document", "master": "Kasten", "page": 1, "x": 6.0, "y": 6.0 }))["id"].clone();
    run(&mut s, "text.format", json!({ "ids": [instance], "start": 6, "end": 13, "bold": true }));
    let mut s = saved_and_opened(&mut s, &dir, save_as(&dir, "a.vsdx"), "a.vsdx", "the instance");
    run(&mut s, "master.edit", json!({ "master": "Kasten" }));
    let shape = s.document().unwrap().page(1).unwrap().shapes.iter().next().unwrap().id;
    run(&mut s, "text.format", json!({ "ids": [shape], "font": "Carlito" }));
    run(&mut s, "master.close", json!({ "update": true }));
    saved_and_opened(&mut s, &dir, ("file.save", json!({})), "a.vsdx", "the master in another font");
}

/// A stencil file that is opened for editing, a master of which is changed in its window.
#[test]
fn a_master_of_a_stencil_open_for_editing_is_formatted_again() {
    let dir = Dir::new();
    let mut s = boxed(LINE, &[bold(6, 13)]);
    let id = run(&mut s, "stencil.new", json!({ "units": "us" }))["id"].clone();
    run(&mut s, "master.from_shapes", json!({ "stencil": id, "page": 1, "shapes": [1], "name": "Kasten" }));
    run(&mut s, "stencil.save_as", json!({ "stencil": id, "path": dir.path("Teile.vssx") }));
    let in_file = || looks_of(&diacraft_vsdx::read(&dir.read("Teile.vssx"), &diacraft_vsdx::Limits::default()).unwrap().0);
    let before = in_file();
    let mut s = pinned();
    let id = run(&mut s, "stencil.open", json!({ "path": dir.path("Teile.vssx") }))["id"].clone();
    run(&mut s, "stencil.edit", json!({ "stencil": id }));
    in_the_window_of_the_master(&mut s, json!({ "stencil": id, "master": "Kasten" }));
    run(&mut s, "stencil.save", json!({ "stencil": id }));
    // Bold is 1 and 16, for letters of complex scripts, and a line under the words is 4.
    let underlined = |looks: &[Vec<LetterLook>]| -> Vec<Vec<LetterLook>> {
        let mut looks = looks.to_vec();
        for letter in looks.iter_mut().flat_map(|letters| letters.iter_mut().skip(6).take(7)) {
            letter.says.insert("Character.Style".to_owned(), "21".to_owned());
        }
        looks
    };
    assert_eq!(in_file(), underlined(&before), "bold and underlined, and the rest as it was");
}

/// The copy that a crash leaves of a drawing opened from a VSDX file, which the next start opens and the person saves into the file and as another one. What is saved is opened and formatted again.
#[test]
fn a_recovered_drawing_is_formatted_and_saved() {
    for name in ["a.vsdx", "b.vsdx"] {
        let dir = Dir::new();
        saved_and_opened(&mut boxed(LINE, &[bold(6, 13)]), &dir, save_as(&dir, "a.vsdx"), "a.vsdx", "the first save");
        let mut s = opened(&dir.path("a.vsdx"));
        calls(&mut s, &[underlined(6, 13)]);
        let copy = dir.path("copy.diacraft");
        s.recovery_capture().expect("the drawing has changes").write(std::path::Path::new(&copy)).unwrap();
        let held: Recovered = recovery::read(std::path::Path::new(&copy)).unwrap();
        let mut s = pinned();
        s.accept_recovery(held).unwrap();
        calls(&mut s, &[bold(0, 5)]);
        let mut call = save_as(&dir, name);
        call.1["force"] = json!(true);
        let mut s = saved_and_opened(&mut s, &dir, call, name, &format!("the recovered drawing, {name}"));
        calls(&mut s, &[underlined(0, 5)]);
        saved_and_opened(&mut s, &dir, ("file.save", json!({})), name, &format!("the recovered drawing formatted again, {name}"));
    }
}

/// A page with formatted words that nobody edited is the file's, to the byte. Its text block, which goes by the longest word, keeps the width that it has there: another machine measured it in faces of its own.
#[test]
fn a_page_with_a_formatted_word_that_nobody_edited_stays_as_it_is() {
    let dir = Dir::new();
    let mut s = pinned();
    run(&mut s, "shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[1, 1], [1.8, 1.6]] }));
    run(&mut s, "shape.set_text", json!({ "id": 1, "page": 1, "text": "Donaudampfschifffahrtsgesellschaft und mehr" }));
    run(&mut s, "sheet.add_section", json!({ "page": 1, "id": 1, "section": "User" }));
    run(&mut s, "sheet.add_row", json!({ "page": 1, "id": 1, "section": "User", "name": "DiaCraftWrap" }));
    run(&mut s, "sheet.set_cell", json!({ "page": 1, "id": 1, "cell": "User.DiaCraftWrap", "formula": "1" }));
    calls(&mut s, &[bold(2, 9)]);
    run(&mut s, "page.add", json!({}));
    run(&mut s, "file.save_as", json!({ "path": dir.path("a.vsdx") }));
    let width = r#"<Cell N="TxtWidth" V=""#;
    let of_another_machine = |name: &str, text: String| -> String {
        let Some((before, rest)) = text.split_once(width).filter(|_| name.ends_with("/page1.xml")) else { return text };
        format!("{before}{width}5.5{}", &rest[rest.find('"').unwrap()..])
    };
    let file = rewritten(&dir.read("a.vsdx"), of_another_machine);
    let page = |bytes: &[u8]| {
        let package = diacraft_opc::Package::read(bytes, &diacraft_opc::Limits::default()).unwrap();
        let name = package.parts().find(|name| name.ends_with("/page1.xml")).unwrap().to_owned();
        String::from_utf8(package.part(&name).unwrap().to_vec()).unwrap()
    };
    assert!(page(&file).contains(&format!("{width}5.5\"")) && page(&file).contains("MAX("), "the wider block, as another machine has it");
    for edit in
        [("shape.drop", json!({ "master": "rectangle", "page": 2, "x": 2.0, "y": 2.0 })), ("shape.format", json!({ "ids": [1], "fill": "#FF0000" }))]
    {
        let mut s = opened(&dir.write("b.vsdx", &file));
        calls(&mut s, std::slice::from_ref(&edit));
        run(&mut s, "file.save", json!({}));
        let now = page(&dir.read("b.vsdx"));
        assert!(now.contains(&format!("{width}5.5\"")), "{}: {now}", edit.0);
        assert!(edit.0 != "shape.drop" || now == page(&file), "the page that was not edited");
    }
}

/// In a file whose root style names no face, as those of DiaCraft 0.3.0, a row that names the default one says what a person chose: the drawing holds it, and a save after another format keeps it in the file.
#[test]
fn a_default_face_chosen_in_a_file_with_no_face_on_its_root_is_kept() {
    let dir = Dir::new();
    let page = r#"<Cell N="PinX" V="2"/><Cell N="PinY" V="2"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/><Section N="Character"><Row IX="0"><Cell N="Font" V="0"/></Row><Row IX="1"><Cell N="Font" V="Calibri"/><Cell N="Style" V="1"/></Row><Row IX="2"><Cell N="Font" V="0"/></Row></Section><Text><cp IX="0"/>Hallo <cp IX="1"/>schoene<cp IX="2"/> Welt</Text>"#;
    let app = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/extended-properties"><Application>DiaCraft</Application></Properties>"#;
    let faces = r#"<FaceName NameU="Arial"/><FaceName NameU="Calibri"/>"#;
    let file = VsdxBuilder::new().app(app).face_names(faces).page(PageSpec::new(1, "Page-1").shapes(&shape(1, page))).build();
    let mut s = opened(&dir.write("old.vsdx", &file));
    let chosen = |s: &Session| {
        let shape = s.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().clone();
        let rows = shape.sheet.sections.iter().find(|section| section.name.as_str() == "Character").unwrap().rows.clone();
        rows.get(1).unwrap().cells.get("Font").and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_owned())
    };
    assert_eq!(chosen(&s), Some("Calibri".to_owned()), "as it is opened");
    calls(&mut s, &[underlined(6, 13)]);
    let s = saved_with_its_looks(&mut s, &dir, ("file.save", json!({})), "old.vsdx", "a file with no face on its root");
    assert_eq!(chosen(&s), Some("Calibri".to_owned()), "after the save");
}
