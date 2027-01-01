//! **A size or a font that is given to words of none stays in the `.odg` it is saved into**. The file says the size of words that state none in a text style of their own, with
//! DiaCraft's mark that no row states it, and a font the same way. A save that writes a stated one into that style takes the mark out, or the next opening passes over it: the words of a connector,
//! whose style is edited where it stands, were 12 points again.
//!
//! After each save the file is opened, and every character has the size and the font that it has in the drawing that was saved.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_file::save;
use crate::run;
use crate::support::native_common::opened;
use crate::support::odg_build::{Dir, Drawing, content_of, id_of, open_bytes_in, rect};

const FILE: &str = "a.odg";
const WORDS: &str = "zwei Worte";

/// A drawing, and the shape in it that has the words or gets them.
type Made = (Session, u32);

fn id(made: &Value) -> u32 {
    u32::try_from(made["id"].as_u64().unwrap_or_else(|| panic!("no id: {made}"))).unwrap()
}

/// The `ID` of the first page.
fn page_of(s: &Session) -> u32 {
    s.document().unwrap().pages.get(0).unwrap().id
}

fn blank() -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "template": "blank_drawing" }));
    s
}

fn drop(s: &mut Session, master: &str, x: f64) -> u32 {
    id(&run(s, "shape.drop", json!({ "stencil": "flowchart", "master": master, "page": 1, "x": x, "y": 5 })))
}

fn draw(s: &mut Session, tool: &str) -> u32 {
    id(&run(s, "shape.draw", json!({ "page": 1, "tool": tool, "points": [[1.0, 1.0], [4.0, 2.0]] })))
}

fn write(s: &mut Session, id: u32, words: &str) {
    let page = page_of(s);
    run(s, "shape.set_text", json!({ "id": id, "page": page, "text": words }));
}

fn format(s: &mut Session, id: u32, mut with: Value) {
    with["ids"] = json!([id]);
    with["page"] = json!(page_of(s));
    run(s, "text.format", with);
}

/// Two boxes of the flowchart stencil and the connector between them, with no words.
fn connected(s: &mut Session) -> u32 {
    let (from, to) = (drop(s, "process", 2.0), drop(s, "decision", 5.0));
    id(&run(s, "connector.add", json!({ "page": 1, "from": { "id": from }, "to": { "id": to } })))
}

/// The size in points, to a hundredth, and the font of each character of the words of the shape `id`.
fn looks(s: &mut Session, id: u32) -> Vec<(f64, Value)> {
    let page = page_of(s);
    let of = |at: usize| {
        let said = run(s, "shape.formatting", json!({ "ids": [id], "page": page, "start": at, "end": at + 1 }));
        let look = &said["shapes"][0];
        ((look["size"].as_f64().unwrap_or_else(|| panic!("no size: {said}")) * 100.0).round() / 100.0, look["font"].clone())
    };
    (0..WORDS.len()).map(of).collect()
}

fn sizes(s: &mut Session, id: u32) -> Vec<f64> {
    looks(s, id).into_iter().map(|(size, _)| size).collect()
}

/// The drawing is saved into its file with nothing named as lost, and the file, opened, shows the words as the drawing does.
#[track_caller]
fn saved_as_it_is(s: &mut Session, dir: &Dir, name: &str, id: u32, what: &str) {
    save(s);
    assert_eq!(looks(&mut opened(&dir.path(name)), id), looks(s, id), "{what}");
}

/// `edit` is made in the drawing of the file [`FILE`], opened again when `reopened`, and saved; then an edit of the whole size, and one of a part of it, each followed by a save. Undo of the three
/// takes them out of the file again.
#[track_caller]
fn formatted(mut s: Session, id: u32, edit: &Value, reopened: bool, what: &str) {
    let dir = Dir::new();
    run(&mut s, "file.save_as", json!({ "path": dir.path(FILE) }));
    if reopened {
        s = opened(&dir.path(FILE));
    }
    let first = looks(&mut s, id);
    let edits = [edit.clone(), json!({ "size": 14 }), json!({ "size": 30, "start": 5, "end": 10 })];
    for (at, edit) in edits.iter().enumerate() {
        format(&mut s, id, edit.clone());
        if let Some(size) = edit["size"].as_f64() {
            let last = usize::try_from(edit["end"].as_u64().unwrap_or(10)).unwrap() - 1;
            assert_eq!(sizes(&mut s, id)[last], size, "{what}");
        }
        saved_as_it_is(&mut s, &dir, FILE, id, &format!("{what}, edit {at}"));
    }
    for _ in edits {
        run(&mut s, "edit.undo", json!({}));
    }
    saved_as_it_is(&mut s, &dir, FILE, id, &format!("{what}, undone"));
    assert_eq!(looks(&mut opened(&dir.path(FILE)), id), first, "{what}, undone");
    run(&mut s, "edit.redo", json!({}));
    saved_as_it_is(&mut s, &dir, FILE, id, &format!("{what}, done again"));
}

/// The formats that are given: the size, the font, the two, and each to a part of the words.
fn formats() -> [Value; 7] {
    let serif = "Liberation Serif";
    [
        json!({ "size": 20 }),
        json!({ "size": 20, "bold": true }),
        json!({ "font": serif }),
        json!({ "size": 20, "font": serif }),
        json!({ "size": 20, "start": 0, "end": 4 }),
        json!({ "font": serif, "start": 0, "end": 4 }),
        json!({ "size": 20, "font": serif, "start": 5, "end": 10 }),
    ]
}

/// The reported steps: the words of a connector get a size after the first save, with the drawing opened again or not.
#[test]
fn the_words_of_a_connector_keep_a_format_that_is_given_after_a_save() {
    for reopened in [true, false] {
        for edit in formats() {
            let mut s = blank();
            let line = connected(&mut s);
            write(&mut s, line, WORDS);
            formatted(s, line, &edit, reopened, &format!("{edit}, opened again: {reopened}"));
        }
    }
}

/// The same for the connector that AutoConnect draws, under a theme, in the drawing of another template, and for one of two connectors whose words share a style.
#[test]
fn the_words_of_every_connector_keep_a_format_that_is_given_after_a_save() {
    let by_autoconnect = || {
        let mut s = blank();
        let from = drop(&mut s, "process", 2.0);
        let before = connectors(&s);
        run(&mut s, "connector.autoconnect", json!({ "from": from, "direction": "right", "page": 1 }));
        let line = connectors(&s).into_iter().find(|id| !before.contains(id)).expect("the connector");
        (s, line)
    };
    let themed = || {
        let mut s = blank();
        run(&mut s, "theme.apply", json!({ "theme": "fernwood", "page": 1 }));
        let line = connected(&mut s);
        (s, line)
    };
    let of_the_flowchart_template = || {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({}));
        let line = connected(&mut s);
        (s, line)
    };
    let one_of_two = || {
        let mut s = blank();
        let line = connected(&mut s);
        let other = id(&run(&mut s, "connector.add", json!({ "page": 1, "from": { "id": 1 }, "to": { "x": 2.0, "y": 8.0 } })));
        write(&mut s, other, WORDS);
        (s, line)
    };
    let drawings: [(&str, &dyn Fn() -> Made); 4] =
        [("AutoConnect", &by_autoconnect), ("a theme", &themed), ("the flowchart template", &of_the_flowchart_template), ("one of two", &one_of_two)];
    for (what, drawing) in drawings {
        for edit in [json!({ "size": 20 }), json!({ "size": 20, "font": "Liberation Serif" })] {
            let (mut s, line) = drawing();
            write(&mut s, line, WORDS);
            formatted(s, line, &edit, true, &format!("{what}: {edit}"));
        }
    }
}

/// The `ID`s of the lines of the first page.
fn connectors(s: &Session) -> Vec<u32> {
    let page = s.document().unwrap().pages.get(0).unwrap();
    page.shapes.iter().filter(|shape| shape.sheet.cells.iter().any(|(name, _)| name.as_str() == "BeginX")).map(|shape| shape.id).collect()
}

/// A connector whose words had a size of their own in the first save, and one that gets its words and their size in one save.
#[test]
fn the_words_of_a_connector_keep_a_size_that_was_given_with_them() {
    for before in [true, false] {
        let mut s = blank();
        let line = connected(&mut s);
        if before {
            write(&mut s, line, WORDS);
            format(&mut s, line, json!({ "size": 20 }));
        }
        let dir = Dir::new();
        run(&mut s, "file.save_as", json!({ "path": dir.path(FILE) }));
        let mut s = opened(&dir.path(FILE));
        if !before {
            write(&mut s, line, WORDS);
        }
        for size in [30, 20, 12, 9] {
            format(&mut s, line, json!({ "size": size }));
            assert_eq!(sizes(&mut s, line), [f64::from(size); 10]);
            saved_as_it_is(&mut s, &dir, FILE, line, &format!("{size}, with words in the first save: {before}"));
        }
    }
}

/// The words of a box, of a drawn rectangle and a drawn line, and of a text box.
#[test]
fn the_words_of_other_shapes_keep_a_format_that_is_given_after_a_save() {
    for edit in formats() {
        for what in ["a box", "a rectangle", "a line", "a text box"] {
            let mut s = blank();
            let at = match what {
                "a box" => drop(&mut s, "process", 2.0),
                "a rectangle" => draw(&mut s, "rectangle"),
                "a line" => draw(&mut s, "line"),
                _ => id(&run(&mut s, "text.box", json!({ "page": 1, "x": 3, "y": 5, "width": 2, "height": 1, "text": WORDS }))),
            };
            write(&mut s, at, WORDS);
            formatted(s, at, &edit, true, &format!("{what}: {edit}"));
        }
    }
}

/// A connector with words in a drawing whose root names a font: the words name none, and the `.odg` says the font for them, with its mark.
fn with_a_font_of_the_root() -> Made {
    let mut s = blank();
    run(&mut s, "sheet.set_cell", json!({ "style": 0, "cell": "Char.Font", "formula": r#""Liberation Mono""# }));
    let line = connected(&mut s);
    write(&mut s, line, WORDS);
    (s, line)
}

/// The font that words have from the root of a drawing, and another that is given to them after a save.
#[test]
fn words_keep_a_font_that_is_given_over_the_one_of_the_root() {
    let (dir, (mut s, _)) = (Dir::new(), with_a_font_of_the_root());
    run(&mut s, "file.save_as", json!({ "path": dir.path(FILE) }));
    let content = content_of(&dir.read(FILE));
    assert!(content.contains(r#"diacraft:default-font="true""#) && content.contains(r#"diacraft:default-size="true""#), "{content}");
    for edit in formats() {
        let (s, line) = with_a_font_of_the_root();
        formatted(s, line, &edit, true, &edit.to_string());
    }
}

/// The mark stays in the file where no size is given: a colour, and a move of a box. It goes with the size that the words have already, which a person gives them.
#[test]
fn the_mark_of_the_size_goes_with_a_size_alone() {
    let mut s = blank();
    let line = connected(&mut s);
    write(&mut s, line, WORDS);
    let dir = Dir::new();
    run(&mut s, "file.save_as", json!({ "path": dir.path(FILE) }));
    let marks = |dir: &Dir| content_of(&dir.read(FILE)).matches(r#"diacraft:default-size="true""#).count();
    assert_eq!(marks(&dir), 1);
    let mut s = opened(&dir.path(FILE));
    format(&mut s, line, json!({ "color": "#CC0000" }));
    saved_as_it_is(&mut s, &dir, FILE, line, "a colour");
    run(&mut s, "shape.move", json!({ "page": 1, "ids": [1], "dx": 0.5, "dy": 0.25 }));
    saved_as_it_is(&mut s, &dir, FILE, line, "a move");
    assert_eq!(marks(&dir), 1);
    format(&mut s, line, json!({ "size": 12 }));
    saved_as_it_is(&mut s, &dir, FILE, line, "the size it has");
    assert_eq!(marks(&dir), 0);
}

/// A drawing that is one flat file, written by another program: the connector that is added to it gets words, and then a size.
#[test]
fn the_words_of_a_connector_of_a_flat_drawing_keep_a_size() {
    let dir = Dir::new();
    let drawing = Drawing::new().page(&(rect("A", (2.0, 2.0, 3.0, 2.0), "a") + &rect("B", (9.0, 2.0, 3.0, 2.0), "b")));
    let mut s = open_bytes_in(&dir, "a.fodg", &drawing.flat_bytes());
    let [from, to] = ["A", "B"].map(|name| id_of(s.document().unwrap(), 0, name));
    let page = page_of(&s);
    let line = id(&run(&mut s, "connector.add", json!({ "page": page, "from": { "id": from }, "to": { "id": to } })));
    write(&mut s, line, WORDS);
    saved_as_it_is(&mut s, &dir, "a.fodg", line, "the words");
    let mut s = opened(&dir.path("a.fodg"));
    for edit in [json!({ "size": 20 }), json!({ "font": "Liberation Serif" }), json!({ "size": 14, "start": 0, "end": 4 })] {
        format(&mut s, line, edit.clone());
        saved_as_it_is(&mut s, &dir, "a.fodg", line, &format!("{edit}"));
    }
}
