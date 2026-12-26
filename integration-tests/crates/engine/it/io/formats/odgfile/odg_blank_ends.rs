//! **A paragraph is a line of its own, whatever blanks it ends with**: a blank in a format of its own before the end of a paragraph, and a paragraph of nothing but
//! blanks, are no indentation of the file, which draws nothing. Each drawing is compared with the one that has no blanks there.

use diacraft_engine::Session;
use serde_json::{Value, json};

use super::odg_page_drawn::drawn_again;
use crate::run;
use crate::support::lines_drawn::{Line, lines_drawn, same_lines};
use crate::support::odg_build::{Dir, Drawing, content_of, id_of, open_bytes_in, open_drawing};

/// The paragraphs of a text, `~` where the blanks go. The styles `T2` and `P9` are another look of the letters and another indent.
const TEXTS: [(&str, &str); 9] = [
    (
        "a blank that ends a paragraph",
        r#"<text:p><text:span text:style-name="T2">one</text:span>~</text:p><text:p><text:span text:style-name="T2">two</text:span></text:p>"#,
    ),
    (
        "blanks on both sides of the end",
        r#"<text:p><text:span text:style-name="T2">one</text:span>~</text:p><text:p>~<text:span text:style-name="T2">two</text:span></text:p>"#,
    ),
    (
        "a paragraph of blanks",
        r#"<text:p><text:span text:style-name="T2">one</text:span></text:p><text:p>~</text:p><text:p><text:span text:style-name="T2">two</text:span></text:p>"#,
    ),
    ("a first paragraph of blanks", r#"<text:p>~</text:p><text:p><text:span text:style-name="T2">one</text:span></text:p><text:p>two</text:p>"#),
    ("a paragraph of blanks with its own indent", r#"<text:p>one</text:p><text:p text:style-name="P9">~</text:p><text:p>two</text:p>"#),
    (
        "a blank between two fields",
        "<text:p>one<text:page-number>1</text:page-number>~</text:p><text:p><text:page-number>1</text:page-number>two</text:p>",
    ),
    (
        "a blank before a bookmark",
        r#"<text:p><text:span text:style-name="T2">one</text:span>~<text:bookmark text:name="m"/></text:p><text:p><text:span text:style-name="T2">two</text:span></text:p>"#,
    ),
    (
        "a blank behind a bookmark",
        r#"<text:p>one<text:bookmark text:name="m"/>~</text:p><text:p><text:span text:style-name="T2">two</text:span></text:p>"#,
    ),
    (
        "a list's item that ends with a blank",
        r#"<text:list><text:list-item><text:p><text:span text:style-name="T2">one</text:span>~</text:p></text:list-item><text:list-item><text:p><text:span text:style-name="T2">two</text:span></text:p></text:list-item></text:list>"#,
    ),
];

/// The blanks: one, several, and a tab among them.
const BLANKS: [&str; 3] = ["<text:s/>", r#"<text:s text:c="3"/>"#, "<text:s/><text:tab/>"];

/// The text `paragraphs` in a rectangle, or in a frame that grows with its words, and a rectangle with no words beside it.
fn drawing(paragraphs: &str, in_a_frame: bool) -> Drawing {
    let new = Drawing::new();
    let auto = format!(
        "{}{}",
        new.auto,
        concat!(
            r#"<style:style style:name="grows" style:family="graphic"><style:graphic-properties draw:stroke="none" draw:fill="none" draw:auto-grow-height="true"/></style:style>"#,
            r##"<style:style style:name="T2" style:family="text"><style:text-properties fo:color="#cc2222" fo:font-weight="bold"/></style:style>"##,
            r#"<style:style style:name="P9" style:family="paragraph"><style:paragraph-properties fo:margin-left="1cm"/></style:style>"#,
        )
    );
    let usual = r#"<style:default-style style:family="graphic"><style:text-properties fo:font-size="14pt" fo:font-family="'Liberation Sans'"/></style:default-style>"#;
    let label = if in_a_frame {
        format!(
            r#"<draw:frame draw:name="label" draw:style-name="grows" svg:x="3cm" svg:y="3cm" svg:width="6cm" svg:height="1cm"><draw:text-box>{paragraphs}</draw:text-box></draw:frame>"#
        )
    } else {
        format!(
            r#"<draw:rect draw:name="label" draw:style-name="gr1" svg:x="3cm" svg:y="3cm" svg:width="6cm" svg:height="5cm">{paragraphs}</draw:rect>"#
        )
    };
    let beside = r#"<draw:rect draw:name="beside" draw:style-name="gr2" svg:x="12cm" svg:y="3cm" svg:width="2cm" svg:height="2cm"/>"#;
    Drawing { auto, ..new }.common(usual).page(&format!("{label}{beside}"))
}

/// Each text with each kind of blanks, in both shapes: its name, its drawing, and the lines of the one with no blanks.
fn each(mut check: impl FnMut(&str, &Drawing, &[Line])) {
    for (name, text) in TEXTS {
        for in_a_frame in [false, true] {
            let dir = Dir::new();
            let want = lines_drawn(&mut open_drawing(&dir, &drawing(&text.replace('~', ""), in_a_frame)), &dir);
            for blanks in BLANKS {
                check(&format!("{name}, {blanks}, in a frame {in_a_frame}"), &drawing(&text.replace('~', blanks), in_a_frame), &want);
            }
        }
    }
}

fn opened(path: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    s
}

#[test]
fn odg_a_paragraph_is_a_line_of_its_own_whatever_blanks_it_ends_with() {
    each(|what, drawing, want| {
        let dir = Dir::new();
        same_lines(&lines_drawn(&mut open_drawing(&dir, drawing), &dir), want, what);
    });
}

#[test]
fn odg_the_lines_of_a_text_with_blanks_at_its_paragraphs_ends_stay_in_every_format() {
    each(|what, drawing, want| {
        for format in ["diacraft", "vsdx"] {
            let dir = Dir::new();
            let mut s = open_drawing(&dir, drawing);
            let path = dir.path(&format!("between.{format}"));
            run(&mut s, "file.save_as", json!({ "path": path }));
            let mut s = opened(&path);
            same_lines(&lines_drawn(&mut s, &dir), want, &format!("{what}, from a .{format} file"));
            run(&mut s, "file.save_as", json!({ "path": dir.path("after.odg") }));
            same_lines(&lines_drawn(&mut opened(&dir.path("after.odg")), &dir), want, &format!("{what}, by way of a .{format} file"));
        }
    });
}

#[test]
fn odg_a_text_with_blanks_at_its_paragraphs_ends_is_drawn_alike_after_an_edit_and_from_the_file() {
    let edits: [(&str, Value); 5] = [
        ("text.format", json!({ "position": "normal", "size": 18 })),
        ("text.format", json!({ "italic": true, "start": 1, "end": 5 })),
        ("text.format", json!({ "align": "right", "start": 4, "end": 5 })),
        ("shape.set_text", json!({ "text": "x", "start": 1, "end": 1 })),
        ("shape.set_text", json!({ "text": " ", "start": 0, "end": 0 })),
    ];
    for (name, text) in TEXTS {
        for (command, params) in &edits {
            let dir = Dir::new();
            let mut s = open_drawing(&dir, &drawing(&text.replace('~', BLANKS[0]), true));
            let id = id_of(s.document().unwrap(), 0, "label");
            let mut params = params.clone();
            if *command == "text.format" {
                params["ids"] = json!([id])
            } else {
                params["id"] = json!(id)
            }
            run(&mut s, command, params.clone());
            drawn_again(&mut s, &dir, &format!("{name}, {command} {params}"));
        }
    }
}

#[test]
fn odg_a_text_with_blanks_at_its_paragraphs_ends_keeps_its_bytes_through_a_save() {
    each(|what, drawing, _| {
        let dir = Dir::new();
        let bytes = drawing.bytes();
        let mut s = open_bytes_in(&dir, "a.odg", &bytes);
        run(&mut s, "file.save", json!({}));
        assert!(dir.read("a.odg") == bytes, "{what}: a save with no change leaves the file as it is");
        let beside = id_of(s.document().unwrap(), 0, "beside");
        run(&mut s, "shape.move", json!({ "ids": [beside], "dx": 0.5, "dy": 0.25 }));
        run(&mut s, "file.save", json!({}));
        let content = content_of(&bytes);
        let label = &content[content.find(r#"draw:name="label""#).unwrap()..content.find(r#"<draw:rect draw:name="beside""#).unwrap()];
        assert!(content_of(&dir.read("a.odg")).contains(label), "{what}: an edit of another shape leaves the element as it is");
    });
}
