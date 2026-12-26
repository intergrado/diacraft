//! The lines of a list of an `.odg` that LibreOffice wrote, formatted and saved: a bullet taken off, another one chosen, the text aligned. The save is made, the file read again shows each line as the
//! window did, and the lines that were not formatted stay in the file's list.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::check::save_check_misses::{named, png};
use crate::run;
use crate::support::odg_build::{Dir, Drawing, content_of, id_of, open_bytes_in, rect};

/// The two lines, and the characters of each and of both.
const LINES: &str = "First\nSecond";
const FIRST: (usize, usize) = (0, 5);
const SECOND: (usize, usize) = (6, 12);
const BOTH: (usize, usize) = (0, 12);

/// The list of the two lines, in the form LibreOffice Draw writes one.
const LIST: &str = r#"<text:list text:style-name="L1"><text:list-item><text:p>First</text:p></text:list-item><text:list-item><text:p>Second</text:p></text:list-item></text:list>"#;

/// The list style `L1` of ten levels, each with the mark `●` at a place its level states by the space before the label and the least width of it. `extra` is put on the text properties of a level.
fn style(extra: &str) -> String {
    let levels: String = (0..10)
        .map(|n| {
            let before = f64::from(n).mul_add(1.2, 0.3);
            format!(
                r#"<text:list-level-style-bullet text:level="{}" text:bullet-char="●"><style:list-level-properties text:space-before="{before}cm" text:min-label-width="0.9cm"/><style:text-properties{extra} fo:font-size="45%"/></text:list-level-style-bullet>"#,
                n + 1
            )
        })
        .collect();
    format!(r#"<text:list-style style:name="L1">{levels}</text:list-style>"#)
}

/// The drawing of a rectangle `A` that holds `text`.
fn drawing(extra: &str, text: &str) -> Drawing {
    let mut d = Drawing::new();
    d.auto.push_str(&style(extra));
    d.page(&rect("A", (2.0, 3.0, 6.0, 3.0), "").replace("<text:p/>", text))
}

/// A session with the sample open, and the shape's number.
fn sample(dir: &Dir) -> (Session, u32) {
    let s = open_bytes_in(dir, "a.odg", &drawing("", LIST).bytes());
    let id = id_of(s.document().unwrap(), 0, "A");
    (s, id)
}

fn format(s: &mut Session, id: u32, (start, end): (usize, usize), what: &Value) {
    let mut params = json!({ "ids": [id], "start": start, "end": end });
    for (name, value) in what.as_object().unwrap() {
        params[name.as_str()] = value.clone();
    }
    run(s, "text.format", params);
}

/// What the window shows of the paragraph that holds the characters `range`: its formatting, and what the Text dialog shows of it.
fn shown(s: &mut Session, id: u32, (start, end): (usize, usize)) -> Value {
    let formatting = run(s, "shape.formatting", json!({ "ids": [id], "start": start, "end": end }));
    let settings = run(s, "text.settings", json!({ "ids": [id], "start": start }));
    json!([formatting, settings])
}

fn both_shown(s: &mut Session, id: u32) -> [Value; 2] {
    [shown(s, id, FIRST), shown(s, id, SECOND)]
}

/// Saves the drawing, which the check of the save finds no difference in, and gives the file's content part.
#[track_caller]
fn saved(s: &mut Session, dir: &Dir, name: &str) -> String {
    let said = s.execute("file.save", &json!({}));
    let said = said.unwrap_or_else(|e| panic!("the save: {e}"));
    assert_eq!(named(&said), Vec::<String>::new(), "{}", said["checked"]);
    text_part(&dir.read(name))
}

/// The content of a package, or a flat drawing whole.
fn text_part(bytes: &[u8]) -> String {
    if bytes.starts_with(b"<?xml") { String::from_utf8(bytes.to_vec()).unwrap() } else { content_of(bytes) }
}

/// Opens the file `name` again: each line is as `before` has it, and a save with no edit gives the file's bytes.
#[track_caller]
fn assert_opens_as(dir: &Dir, name: &str, before: &[Value; 2]) {
    let bytes = dir.read(name);
    let mut again = open_bytes_in(dir, name, &bytes);
    let id = id_of(again.document().unwrap(), 0, "A");
    assert_eq!(&both_shown(&mut again, id), before, "{}", text_part(&bytes));
    again.execute("file.save", &json!({})).unwrap_or_else(|e| panic!("the save with no edit: {e}"));
    assert!(dir.read(name) == bytes, "a save with no edit gives the same bytes");
}

/// The text of the shape in `content` with the names of the paragraph styles taken out: the lists and the paragraphs as they stand.
fn markup(content: &str) -> String {
    let from = content.find("<draw:custom-shape").unwrap();
    let text = &content[from..content[from..].find("<draw:enhanced-geometry").unwrap() + from];
    let mut out = text[text.find('>').unwrap() + 1..].to_owned();
    while let Some(at) = out.find("<text:p text:style-name=\"") {
        let end = out[at + 8..].find('>').unwrap() + at + 8;
        out.replace_range(at + 7..end, "");
    }
    out
}

/// The list style `name` of `content`, whole.
fn list_style<'c>(content: &'c str, name: &str) -> &'c str {
    let from = content.find(&format!("<text:list-style style:name=\"{name}\">")).unwrap_or_else(|| panic!("no list style {name}: {content}"));
    let to = content[from..].find("</text:list-style>").unwrap() + from + "</text:list-style>".len();
    &content[from..to]
}

/// Each of the edits a person makes on a line of the list, on the first, on the second and on both, is saved, and the file shows each line as the window did.
#[test]
fn a_line_of_a_list_formatted_in_any_way_is_saved_and_reads_as_the_window_shows_it() {
    let edits = [
        json!({ "bullet": 0 }),
        json!({ "bullet": 3 }),
        json!({ "align": "center" }),
        json!({ "indent": "increase" }),
        json!({ "space_before": 12, "space_after": 6, "line_spacing": 150 }),
        json!({ "ind_right": 0.5 }),
        json!({ "direction": "rtl" }),
        json!({ "bullet": 1, "bullet_chars": "\u{2013}" }),
        json!({ "bullet": 3, "align": "right" }),
    ];
    for edit in &edits {
        for range in [FIRST, SECOND, BOTH] {
            let dir = Dir::new();
            let (mut s, id) = sample(&dir);
            let first = both_shown(&mut s, id);
            format(&mut s, id, range, edit);
            let before = both_shown(&mut s, id);
            assert_ne!(first, before, "{edit} on {range:?} shows");
            let content = saved(&mut s, &dir, "a.odg");
            assert_eq!(both_shown(&mut s, id), before, "{edit} on {range:?}: the save changes nothing in the window");
            assert!(content.contains("First") && content.contains("Second"), "{content}");
            assert_opens_as(&dir, "a.odg", &before);
        }
    }
}

/// A line whose bullet is taken off leaves its list and is a plain paragraph at its place: the other line stays in the file's list, and with both lines plain there is no list.
#[test]
fn a_line_without_its_bullet_is_a_plain_paragraph_beside_the_list() {
    for (range, wanted) in [
        (SECOND, r#"<text:list text:style-name="L1"><text:list-item><text:p>First</text:p></text:list-item></text:list><text:p>Second</text:p>"#),
        (FIRST, r#"<text:p>First</text:p><text:list text:style-name="L1"><text:list-item><text:p>Second</text:p></text:list-item></text:list>"#),
        (BOTH, "<text:p>First</text:p><text:p>Second</text:p>"),
    ] {
        let dir = Dir::new();
        let (mut s, id) = sample(&dir);
        format(&mut s, id, range, &json!({ "bullet": 0 }));
        let content = saved(&mut s, &dir, "a.odg");
        assert_eq!(markup(&content), wanted, "{range:?}");
    }
}

/// A line that gets another bullet is in a list of its own, whose style is the file's with that level's mark changed: the label's place and size stay. Two lines changed alike are one list.
#[test]
fn a_line_with_another_bullet_is_in_a_list_of_the_same_look_but_for_the_mark() {
    let dir = Dir::new();
    let (mut s, id) = sample(&dir);
    format(&mut s, id, BOTH, &json!({ "bullet": 3 }));
    let content = saved(&mut s, &dir, "a.odg");
    assert_eq!(markup(&content), LIST.replace("\"L1\"", "\"L2\""));
    let changed = style("").replacen('●', "▪", 1).replace("\"L1\"", "\"L2\"");
    assert_eq!(list_style(&content, "L2"), changed, "the rest of the style is the file's, byte for byte");

    let (mut s, id) = sample(&dir);
    format(&mut s, id, SECOND, &json!({ "bullet": 3 }));
    let content = saved(&mut s, &dir, "a.odg");
    assert_eq!(
        markup(&content),
        r#"<text:list text:style-name="L1"><text:list-item><text:p>First</text:p></text:list-item></text:list><text:list text:style-name="L2"><text:list-item><text:p>Second</text:p></text:list-item></text:list>"#
    );
    assert_eq!((list_style(&content, "L1"), list_style(&content, "L2")), (style("").as_str(), changed.as_str()));
}

/// The mark of the menu is shown in the face of the text: the face the file's level names for its own mark goes from the changed level, and stays in the others.
#[test]
fn another_mark_leaves_the_face_the_files_mark_was_in() {
    let dir = Dir::new();
    let face = r#" fo:font-family="StarSymbol""#;
    let mut s = open_bytes_in(&dir, "a.odg", &drawing(face, LIST).bytes());
    let id = id_of(s.document().unwrap(), 0, "A");
    format(&mut s, id, SECOND, &json!({ "bullet": 3 }));
    let before = both_shown(&mut s, id);
    let content = saved(&mut s, &dir, "a.odg");
    let changed = style(face).replacen('●', "▪", 1).replacen(face, "", 1).replace("\"L1\"", "\"L2\"");
    assert_eq!(list_style(&content, "L2"), changed);
    assert_opens_as(&dir, "a.odg", &before);
}

/// A line that is aligned, spaced or indented stays in its list, which keeps its bytes.
#[test]
fn a_line_whose_paragraph_is_formatted_stays_in_its_list() {
    for edit in [json!({ "align": "center" }), json!({ "indent": "increase" }), json!({ "space_before": 12 }), json!({ "direction": "rtl" })] {
        for range in [FIRST, SECOND, BOTH] {
            let dir = Dir::new();
            let (mut s, id) = sample(&dir);
            format(&mut s, id, range, &edit);
            let content = saved(&mut s, &dir, "a.odg");
            assert_eq!(markup(&content), LIST, "{edit} on {range:?}");
            assert_eq!(content.matches("<text:list-style ").count(), 1, "no list style is made: {content}");
        }
    }
}

/// A bullet taken off and saved, and put back by an undo or by the same mark, is in the look of the file's list: the list style the other line names is named again.
#[test]
fn a_bullet_put_back_after_a_save_has_the_look_of_the_files_list() {
    for range in [FIRST, SECOND] {
        for by_undo in [true, false] {
            let dir = Dir::new();
            let (mut s, id) = sample(&dir);
            let opened = both_shown(&mut s, id);
            format(&mut s, id, range, &json!({ "bullet": 0 }));
            saved(&mut s, &dir, "a.odg");
            if by_undo {
                run(&mut s, "edit.undo", json!({}));
                assert_eq!(both_shown(&mut s, id), opened);
            } else {
                format(&mut s, id, range, &json!({ "bullet": 1, "bullet_chars": "●" }));
            }
            let before = both_shown(&mut s, id);
            let content = saved(&mut s, &dir, "a.odg");
            assert_eq!(content.matches("<text:list text:style-name=\"L1\">").count(), 2, "{range:?}, {by_undo}: {content}");
            assert_eq!(content.matches("<text:list-style ").count(), 1, "no other list style is made: {content}");
            assert_opens_as(&dir, "a.odg", &before);
        }
    }
}

/// An undo after the save of each edit gives the lines back as they were opened, and saves.
#[test]
fn an_undo_after_the_save_is_saved_too() {
    for edit in [json!({ "bullet": 0 }), json!({ "bullet": 3 }), json!({ "align": "center" })] {
        for range in [FIRST, SECOND, BOTH] {
            let dir = Dir::new();
            let (mut s, id) = sample(&dir);
            let opened = both_shown(&mut s, id);
            format(&mut s, id, range, &edit);
            saved(&mut s, &dir, "a.odg");
            run(&mut s, "edit.undo", json!({}));
            assert_eq!(both_shown(&mut s, id), opened, "{edit} on {range:?}");
            saved(&mut s, &dir, "a.odg");
            assert_opens_as(&dir, "a.odg", &opened);
        }
    }
}

/// The drawing of a frame `A` that holds `inner`.
fn framed(inner: &str) -> Drawing {
    let frame = r#"draw:style-name="gr1" draw:text-style-name="P1" draw:layer="layout" draw:name="A" svg:width="6cm" svg:height="3cm" svg:x="2cm" svg:y="3cm""#;
    let mut d = Drawing::new();
    d.auto.push_str(&style(""));
    d.page(&format!("<draw:frame {frame}>{inner}</draw:frame>")).file("Pictures/1.png", &png())
}

/// The drawing of a picture `A` that shows the two lines with the round mark of the menu, as DiaCraft saves it: the words that another program puts in a picture are none of the picture's.
fn lettered_picture() -> Vec<u8> {
    let dir = Dir::new();
    let image = r#"<draw:image xlink:href="Pictures/1.png" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/>"#;
    let mut s = open_bytes_in(&dir, "a.odg", &framed(image).bytes());
    let id = id_of(s.document().unwrap(), 0, "A");
    run(&mut s, "shape.set_text", json!({ "id": id, "text": LINES }));
    format(&mut s, id, BOTH, &json!({ "bullet": 1 }));
    run(&mut s, "file.save", json!({}));
    dir.read("a.odg")
}

/// The list of a flat drawing, of a text box and of a picture's words is cut as a rectangle's is.
#[test]
fn the_list_of_a_flat_drawing_a_text_box_and_a_picture_is_saved_as_a_shapes_is() {
    let text_box = framed(&format!("<draw:text-box>{LIST}</draw:text-box>")).bytes();
    let files = [("flat.fodg", drawing("", LIST).flat_bytes()), ("box.odg", text_box), ("picture.odg", lettered_picture())];
    for (name, bytes) in &files {
        for edit in [json!({ "bullet": 0 }), json!({ "bullet": 3 }), json!({ "align": "center" })] {
            for range in [FIRST, SECOND, BOTH] {
                let dir = Dir::new();
                let mut s = open_bytes_in(&dir, name, bytes);
                let id = id_of(s.document().unwrap(), 0, "A");
                format(&mut s, id, range, &edit);
                let before = both_shown(&mut s, id);
                let content = saved(&mut s, &dir, name);
                let off = edit["bullet"] == 0;
                let lists = if off && range == BOTH {
                    0
                } else if edit.get("bullet").is_none() || off || range == BOTH {
                    1
                } else {
                    2
                };
                assert_eq!(content.matches("<text:list ").count(), lists, "{name}, {edit} on {range:?}: {content}");
                assert_opens_as(&dir, name, &before);
            }
        }
    }
}

/// The lines of the sample are the two the tests format.
#[test]
fn the_sample_reads_as_two_lines_with_the_files_mark() {
    let dir = Dir::new();
    let (mut s, id) = sample(&dir);
    let shape = s.document().unwrap().pages.get(0).unwrap().shapes.iter().find(|s| s.id == id).unwrap();
    let text: String = shape
        .text
        .iter()
        .flat_map(|t| t.parts.iter())
        .filter_map(|p| if let diacraft_doc::TextPart::Chars(c) = p { Some(c.to_string()) } else { None })
        .collect();
    assert_eq!(text, LINES);
    for range in [FIRST, SECOND] {
        let settings = run(&mut s, "text.settings", json!({ "ids": [id], "start": range.0 }))["shapes"][0].clone();
        assert_eq!(settings["bullet_chars"], "●", "{settings}");
    }
}
