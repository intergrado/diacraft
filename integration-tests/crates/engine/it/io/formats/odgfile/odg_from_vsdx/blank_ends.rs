//! **Blanks and a line end alone between two markers of a text**: what a `.vsdx` file has there is its own indentation, which draws nothing, and it draws
//! nothing from the `.odg` it is saved as. A blank that ends a paragraph, and the line end after it with a marker of its own, are drawn from both.

use std::sync::Arc;

use diacraft_doc::TextPart;
use serde_json::json;

use super::{Trip, drawing, rect};
use crate::run;
use crate::support::lines_drawn::{lines_drawn, same_lines};
use crate::support::native_common::opened;
use crate::support::odg_build::{Dir, content_of};

/// Two runs, the first bold.
const ROWS: &str = r#"<Section N="Character"><Row IX="0"><Cell N="Style" V="1"/><Cell N="Size" V="0.1666666666666667"/></Row><Row IX="1"><Cell N="Style" V="0"/><Cell N="Size" V="0.1666666666666667"/></Row></Section>"#;

/// A box with the words "one" and "two" and `between` between them.
fn boxed(between: &str) -> Vec<u8> {
    let words = format!(r#"<Text><cp IX="0"/>one<cp IX="1"/>{between}<cp IX="0"/>two</Text>"#);
    drawing(&rect(1, 3.0, 5.0).replace("<Text>hello</Text>", &format!("{ROWS}{words}")))
}

#[test]
fn the_indentation_of_a_vsdx_file_draws_nothing_from_the_odg_it_is_saved_as() {
    for between in ["\n    ", "\n ", " \n", " \n    ", "\t \n  ", " <!-- a comment -->\n"] {
        let trip = Trip::of(&boxed(between));
        let dir = Dir::new();
        let want = lines_drawn(&mut trip.first(), &dir);
        same_lines(&lines_drawn(&mut trip.open(), &dir), &want, &format!("{between:?}"));
        trip.same();
    }
}

#[test]
fn a_blank_and_a_line_end_with_a_marker_each_are_two_lines_in_both_files() {
    let alone = lines_drawn(&mut Trip::of(&boxed("\n")).first(), &Dir::new());
    assert_eq!(alone.len(), 2, "{alone:?}");
    for between in [r#" <cp IX="1"/>"#, "  \t<cp IX=\"1\"/>"] {
        let trip = Trip::of(&boxed(&format!("{between}\n")));
        let dir = Dir::new();
        same_lines(&lines_drawn(&mut trip.first(), &dir), &alone, between);
        same_lines(&lines_drawn(&mut trip.open(), &dir), &alone, between);
        trip.same();
    }
}

#[test]
fn the_indentation_of_a_vsdx_file_draws_nothing_after_an_edit_of_another_place() {
    for between in ["\n    ", " \n", " \n  "] {
        let trip = Trip::of(&boxed(between));
        for (command, params) in [
            ("text.format", json!({ "ids": [1], "start": 0, "end": 1, "italic": true })),
            ("shape.set_text", json!({ "id": 1, "start": 0, "end": 1, "text": "O" })),
            ("edit.replace", json!({ "what": "tw", "with": "TW", "scope": "all", "in": ["text"] })),
        ] {
            let mut s = trip.first();
            let dir = Dir::new();
            let lines = lines_drawn(&mut s, &dir);
            run(&mut s, command, params.clone());
            let now = lines_drawn(&mut s, &dir);
            assert_eq!((lines.len(), now.len()), (1, 1), "{between:?}, {command} {params}: {lines:?}, then {now:?}");
            let shape = s.document().unwrap().page(1).unwrap().shapes.get(0).unwrap().clone();
            let stays = TextPart::Chars(Arc::from(between));
            assert!(shape.text.as_ref().unwrap().parts.contains(&stays), "{between:?} stays as the file has it: {:?}", shape.text);
        }
    }
}

/// A file may hold a blank and the line end after it as one stretch of the text in DiaCraft's data, though its markup has two paragraphs.
#[test]
fn a_blank_that_ends_a_paragraph_is_drawn_from_data_that_has_no_marker_behind_it() {
    let trip = Trip::of(&boxed(" <cp IX=\"1\"/>\n"));
    let dir = Dir::new();
    let want = lines_drawn(&mut trip.first(), &dir);
    let content = content_of(&trip.bytes());
    let marked = " &lt;cp IX=&quot;1&quot;/>&#10;";
    assert_eq!(content.matches(marked).count(), 1, "the data carries the text: {content}");
    let bytes = trip.package_with("content.xml", content.replace(marked, " &#10;"));
    let path = dir.write("older.odg", &bytes);
    let mut s = opened(&path);
    same_lines(&lines_drawn(&mut s, &dir), &want, "the blank and the line end as one stretch");
    run(&mut s, "file.save", json!({}));
    assert!(dir.read("older.odg") == bytes, "a save with no change leaves the file as it is");
    run(&mut s, "shape.format", json!({ "ids": [1], "fill": "#123456" }));
    run(&mut s, "file.save", json!({}));
    same_lines(&lines_drawn(&mut s, &dir), &want, "after an edit");
    same_lines(&lines_drawn(&mut opened(&path), &dir), &want, "after an edit, from the file");
}
