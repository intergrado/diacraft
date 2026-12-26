//! **A format of a range, or typed words, take no line break away**: blanks and a line break left alone between two markers would be a file's indentation, which
//! draws nothing.

use diacraft_doc::TextPart;
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, drop_shape};
use crate::support::lines_drawn::{Line, lines_drawn, same_lines};
use crate::support::odg_build::Dir;
use crate::{blank_session, check_session, run};

/// A rectangle that says `text`.
fn typed(text: &str) -> (Session, u32) {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    run(&mut s, "shape.set_text", json!({ "id": id, "text": text }));
    (s, id)
}

fn parts_of(s: &Session, id: u32) -> Vec<TextPart> {
    let page = doc(s).page(1).unwrap();
    page.shapes.iter().find(|shape| shape.id == id).unwrap().text.as_ref().map(|text| text.parts.clone()).unwrap_or_default()
}

/// The drawing saved in each format and opened again draws `want`.
#[track_caller]
fn from_every_format(s: &mut Session, dir: &Dir, want: &[Line], what: &str) {
    for format in ["diacraft", "vsdx", "odg"] {
        let path = dir.path(&format!("saved.{format}"));
        run(s, "file.save_as", json!({ "path": path }));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({ "path": path }));
        same_lines(&lines_drawn(&mut again, dir), want, &format!("{what}, from the .{format} file"));
    }
}

#[test]
fn a_format_of_a_range_takes_no_line_break_away() {
    let bold = |start: u32, end: u32| json!({ "start": start, "end": end, "bold": true });
    let texts: [(&str, &[Value]); 7] = [
        ("one \ntwo", &[bold(0, 3), bold(5, 8)]),
        ("one\n two", &[bold(0, 3), bold(5, 8)]),
        ("one\n \ntwo", &[bold(0, 4), bold(6, 9)]),
        ("one\n \ntwo", &[json!({ "start": 4, "end": 5, "align": "right" })]),
        (" \none\ntwo", &[bold(2, 9)]),
        ("one\ntwo\n ", &[bold(0, 7)]),
        ("one \t\n\n  two", &[json!({ "start": 3, "end": 9, "color": "#ff0000" }), json!({ "start": 5, "end": 6, "align": "right" })]),
    ];
    for (text, formats) in texts {
        let (mut s, id) = typed(text);
        let dir = Dir::new();
        let before = parts_of(&s, id);
        let want = lines_drawn(&mut s, &dir);
        for format in formats {
            let mut params = format.clone();
            params["ids"] = json!([id]);
            run(&mut s, "text.format", params);
            same_lines(&lines_drawn(&mut s, &dir), &want, &format!("{text:?} after {format}"));
        }
        check_session(&s).unwrap();
        from_every_format(&mut s, &dir, &want, &format!("{text:?}"));
        for _ in formats {
            run(&mut s, "edit.undo", json!({}));
        }
        assert_eq!(parts_of(&s, id), before, "{text:?} after the formats are undone");
    }
}

/// "one" and "two" on two lines, both bold, and the line break between them plain.
fn two_bold_words() -> (Session, u32) {
    let (mut s, id) = typed("one\ntwo");
    for (start, end) in [(0, 3), (4, 7)] {
        run(&mut s, "text.format", json!({ "ids": [id], "start": start, "end": end, "bold": true }));
    }
    (s, id)
}

#[test]
fn a_blank_typed_or_left_beside_a_line_break_takes_it_not_away() {
    // Typed before the second word, where it is in the format of the line break.
    let (mut s, id) = two_bold_words();
    let dir = Dir::new();
    let want = lines_drawn(&mut s, &dir);
    run(&mut s, "shape.set_text", json!({ "id": id, "start": 4, "end": 4, "text": " " }));
    same_lines(&lines_drawn(&mut s, &dir), &want, "a blank typed");
    from_every_format(&mut s, &dir, &want, "a blank typed");
    // Several ranges in one step.
    let (mut s, id) = two_bold_words();
    run(&mut s, "shape.set_text", json!({ "id": id, "edits": [{ "start": 3, "end": 4, "text": " \n" }] }));
    same_lines(&lines_drawn(&mut s, &dir), &want, "the line break replaced by a blank and a line break");
    // Left when the words beside it are taken away, by Replace and by typing.
    for replaced in [false, true] {
        let (mut s, id) = typed("one x\ntwo");
        for (start, end) in [(0, 3), (6, 9)] {
            run(&mut s, "text.format", json!({ "ids": [id], "start": start, "end": end, "bold": true }));
        }
        if replaced {
            run(&mut s, "edit.replace", json!({ "what": "x", "with": "", "scope": "all", "in": ["text"] }));
        } else {
            run(&mut s, "shape.set_text", json!({ "id": id, "start": 4, "end": 5, "text": "" }));
        }
        same_lines(&lines_drawn(&mut s, &dir), &want, &format!("the letter beside the blank taken away, by Replace {replaced}"));
        from_every_format(&mut s, &dir, &want, &format!("the letter beside the blank taken away, by Replace {replaced}"));
    }
}

#[test]
fn a_field_put_behind_a_line_of_blanks_leaves_the_line() {
    let field = json!({ "category": "page", "field": "page_number" });
    let with_field = |text: &str, at: usize| {
        let (mut s, id) = typed(text);
        let mut params = field.clone();
        (params["id"], params["at"]) = (json!(id), json!(at));
        run(&mut s, "text.insert_field", params);
        s
    };
    let dir = Dir::new();
    let want = lines_drawn(&mut with_field("\ntwo", 1), &dir);
    let mut s = with_field(" \ntwo", 2);
    same_lines(&lines_drawn(&mut s, &dir), &want, "a blank on the line before the field");
    from_every_format(&mut s, &dir, &want, "a blank on the line before the field");
}
