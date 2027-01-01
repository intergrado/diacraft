//! **Every stretch of a `Text` is drawn**, also one of blanks, tabs and line breaks alone in a run of its own: the words around it stand on lines of their own, as with the same characters in one
//! run. The drawing holds the text of a `.vsdx` file as the file says it.

use std::ops::Range;

use diacraft_engine::Session;
use diacraft_render::Renderer;
use serde_json::json;

use crate::draw::shapes::edit::doc;
use crate::io::formats::odgfile::odg_from_vsdx::{drawing, rect};
use crate::run;
use crate::support::lines_drawn::{Line, lines_drawn, same_lines};
use crate::support::odg_build::{Dir, content_of, open_bytes_in};

/// What stands between the two words, and the lines of the text. The last is the line break alone.
const BETWEEN: [(&str, &[&str]); 9] = [
    (" \n", &["one ", "two"]),
    ("  \n", &["one  ", "two"]),
    ("\n ", &["one", " two"]),
    (" \n ", &["one ", " two"]),
    ("\n \n", &["one", " ", "two"]),
    ("\n    ", &["one", "    two"]),
    ("\n\t", &["one", "\ttwo"]),
    (" \n\t", &["one ", "\ttwo"]),
    ("\n", &["one", "two"]),
];

/// Three rows of letters of one face and size, one for each run, the second bold.
const ROWS: &str = concat!(
    r#"<Section N="Character"><Row IX="0"><Cell N="Size" V="0.1666666666666667"/></Row><Row IX="1"><Cell N="Style" V="1"/><Cell N="Size" V="0.1666666666666667"/></Row>"#,
    r#"<Row IX="2"><Cell N="Size" V="0.1666666666666667"/></Row></Section>"#,
);

/// The rows of [`ROWS`] with nothing bold, for a width that is that of one run.
const PLAIN_ROWS: &str = concat!(
    r#"<Section N="Character"><Row IX="0"><Cell N="Size" V="0.1666666666666667"/></Row><Row IX="1"><Cell N="Size" V="0.1666666666666667"/></Row>"#,
    r#"<Row IX="2"><Cell N="Size" V="0.1666666666666667"/></Row></Section>"#,
);

/// A `.vsdx` file of one box with the rows `rows` and the `Text` `words`.
fn boxed(rows: &str, words: &str) -> Vec<u8> {
    drawing(&rect(1, 3.0, 5.0).replace("<Text>hello</Text>", &format!("{rows}<Text>{words}</Text>")))
}

/// `one`, `between` in a run of its own, and `two`.
fn apart(rows: &str, between: &str) -> Vec<u8> {
    boxed(rows, &format!(r#"<cp IX="0"/>one<cp IX="1"/>{between}<cp IX="2"/>two"#))
}

/// The same characters in one run.
fn together(rows: &str, between: &str) -> Vec<u8> {
    boxed(rows, &format!(r#"<cp IX="0"/>one{between}two"#))
}

/// What a layout of the box's text is: each line's characters and height, and for each character of the text the laid one.
fn laid(s: &Session) -> (Vec<(Range<usize>, f64)>, Vec<usize>) {
    let text = Renderer::new().shape_text(doc(s), 1, 1).expect("the box has words");
    (text.laid.lines.iter().map(|line| (line.chars.clone(), line.height)).collect(), text.chars)
}

/// The line that holds the character `at` of the text.
fn line_of(lines: &[(Range<usize>, f64)], chars: &[usize], at: usize) -> usize {
    lines.iter().rposition(|(of, _)| of.start <= chars[at]).expect("a first line")
}

fn measured(s: &mut Session, formula: &str) -> f64 {
    let answer = run(s, "sheet.evaluate", json!({ "page": 1, "id": 1, "formula": formula }));
    answer["value"].as_f64().unwrap_or_else(|| panic!("{formula}: {answer}"))
}

fn words(lines: &[Line]) -> Vec<&str> {
    lines.iter().map(|(_, words)| words.as_str()).collect()
}

#[test]
fn a_line_break_among_blanks_in_a_run_of_its_own_is_drawn_and_measured_as_in_one_run() {
    for (between, want) in BETWEEN {
        let dir = Dir::new();
        let mut split = open_bytes_in(&dir, "a.vsdx", &apart(ROWS, between));
        let mut one = open_bytes_in(&dir, "b.vsdx", &together(ROWS, between));
        let (lines, chars) = laid(&split);
        let characters: Vec<char> = format!("one{between}two").chars().collect();
        let said: Vec<String> = lines.iter().map(|(of, _)| characters[of.clone()].iter().collect()).collect();
        assert_eq!(said, want, "{between:?}");
        assert_eq!((lines.clone(), chars.clone()), laid(&one), "{between:?}: as high and as long as in one run");
        // The caret after the first line break stands on the second line.
        let after = "one".len() + between.find('\n').expect("a line break") + 1;
        assert_eq!(line_of(&lines, &chars, after), 1, "{between:?}");
        assert_eq!(line_of(&lines, &chars, "one".len() + between.len()), lines.len() - 1, "{between:?}: the last word");
        assert_eq!(measured(&mut split, "TEXTHEIGHT(TheText,Width)"), measured(&mut one, "TEXTHEIGHT(TheText,Width)"), "{between:?}");
        let mut plain = open_bytes_in(&dir, "c.vsdx", &apart(PLAIN_ROWS, between));
        let mut plain_one = open_bytes_in(&dir, "d.vsdx", &together(PLAIN_ROWS, between));
        assert_eq!(measured(&mut plain, "TEXTWIDTH(TheText)"), measured(&mut plain_one, "TEXTWIDTH(TheText)"), "{between:?}");
        same_lines(&lines_drawn(&mut split, &dir), &lines_drawn(&mut one, &dir), between);
    }
}

/// The page of a `.vsdx` file as the file says it.
fn page_of(bytes: &[u8]) -> Vec<u8> {
    let package = diacraft_opc::Package::read(bytes, &diacraft_opc::Limits::default()).expect("a package");
    let name = package.parts().find(|part| part.ends_with("page1.xml")).expect("a page").to_owned();
    package.part(&name).expect("the page").to_vec()
}

#[test]
fn every_format_written_from_such_a_drawing_has_its_two_lines() {
    for between in [" \n", "  \n", "\n ", " \n ", "\n    ", " \n\t"] {
        let dir = Dir::new();
        let bytes = apart(ROWS, between);
        // The first save of another program's file names DiaCraft, so the bytes are compared from the file that save writes.
        run(&mut open_bytes_in(&dir, "a.vsdx", &bytes), "file.save", json!({}));
        let own = dir.read("a.vsdx");
        assert_eq!(page_of(&own), page_of(&bytes), "{between:?}: a save keeps the characters and the markers");
        run(&mut open_bytes_in(&dir, "own.vsdx", &own), "file.save", json!({}));
        assert!(dir.read("own.vsdx") == own, "{between:?}: a save with no change writes the file's own bytes");
        let lines = lines_drawn(&mut open_bytes_in(&dir, "c.vsdx", &together(ROWS, between)), &dir);
        assert_eq!(lines.len(), 2, "{between:?}: {lines:?}");
        for format in ["odg", "vsdx", "diacraft"] {
            let path = dir.path(&format!("saved.{format}"));
            let mut from = open_bytes_in(&dir, "b.vsdx", &bytes);
            run(&mut from, "file.save_as", json!({ "path": path }));
            if format == "odg" {
                let content = content_of(&dir.read("saved.odg"));
                assert_eq!(content.matches("</text:p>").count(), 2, "{between:?}: {content}");
            }
            let mut again = Session::isolated();
            run(&mut again, "file.open", json!({ "path": path }));
            same_lines(&lines_drawn(&mut again, &dir), &lines, &format!("{between:?}, from the .{format} file"));
        }
        // A draw.io file and a Mermaid text are made of the drawing again, so their words are compared and not where they stand.
        for (command, name) in [("file.save_as", "saved.drawio"), ("file.export", "saved.mmd")] {
            let path = dir.path(name);
            let mut from = open_bytes_in(&dir, "b.vsdx", &bytes);
            run(&mut from, command, json!({ "path": path }));
            let mut again = Session::isolated();
            run(&mut again, "file.open", json!({ "path": path }));
            assert_eq!(words(&lines_drawn(&mut again, &dir)), words(&lines), "{between:?}, from the {name} file");
        }
    }
}
