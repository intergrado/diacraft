//! The lines of a list of an `.odg` that LibreOffice wrote, formatted and saved: a bullet taken off, another one chosen, the text aligned. The save is made, the file read again shows each line as the
//! window did, and the lines that were not formatted stay in the file's list.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::check::save_check_misses::{all, named, parse, png};
use crate::io::formats::odgfile::odg_file::save_loose;
use crate::run;
use crate::support::native_common::opened;
use crate::support::odg_build::{Dir, Drawing, content_of, id_of, open_bytes_in, rect};

use super::odg_list_files::{FILE_1, FILE_2, FILE_3};

/// The two lines, and the characters of each and of both.
const LINES: &str = "First\nSecond";
const FIRST: (usize, usize) = (0, 5);
const SECOND: (usize, usize) = (6, 12);
const BOTH: (usize, usize) = (0, 12);

/// The pixel of the picture level of the drawings.
const PIXEL: &str =
    "<office:binary-data>iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==</office:binary-data>";

/// The list of the two lines, in the form LibreOffice Draw writes one.
const LIST: &str = r#"<text:list text:style-name="L1"><text:list-item><text:p>First</text:p></text:list-item><text:list-item><text:p>Second</text:p></text:list-item></text:list>"#;

/// DiaCraft's word on a level that its mark is a number, which it says at a size that is not the mark's own.
const SAID: &str = " xmlns:diacraft=\"urn:app.diacraft:extension\" diacraft:bullet-number=\"true\"";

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
    // The changed level takes the face of the new mark, after what it already says.
    let changed = style("")
        .replacen('●', "▪", 1)
        .replacen("fo:font-size=\"45%\"", &format!("fo:font-size=\"45%\" fo:font-family=\"OpenSymbol\" style:font-charset=\"x-symbol\"{SAID}"), 1)
        .replace("\"L1\"", "\"L2\"");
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

/// A mark of the menu is written in the symbol face: the changed level takes it in the place of the face the file's level names for its own mark, which the other levels keep.
#[test]
fn another_mark_leaves_the_face_the_files_mark_was_in() {
    let dir = Dir::new();
    let face = r#" fo:font-family="StarSymbol""#;
    let mut s = open_bytes_in(&dir, "a.odg", &drawing(face, LIST).bytes());
    let id = id_of(s.document().unwrap(), 0, "A");
    format(&mut s, id, SECOND, &json!({ "bullet": 3 }));
    let before = both_shown(&mut s, id);
    let content = saved(&mut s, &dir, "a.odg");
    let changed = style(face)
        .replacen('●', "▪", 1)
        .replacen(face, " fo:font-family=\"OpenSymbol\"", 1)
        .replacen("fo:font-size=\"45%\"", &format!("fo:font-size=\"45%\" style:font-charset=\"x-symbol\"{SAID}"), 1)
        .replace("\"L1\"", "\"L2\"");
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

/// The number of the first shape of the first page.
fn first_shape_id(s: &Session) -> u32 {
    s.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().id
}

/// The flat drawing `xml` saved as the package `name` and opened again from it.
fn packaged(dir: &Dir, name: &str, xml: &str) -> Session {
    let mut seed = open_bytes_in(dir, "seed.fodg", xml.as_bytes());
    run(&mut seed, "file.save_as", json!({ "path": dir.path(name) }));
    opened(&dir.path(name))
}

/// The `fo:margin-left` of the paragraph style of the paragraph whose words are `words`, in the file's markup `content`.
fn margin_left(content: &str, words: &str) -> String {
    let root = parse(content);
    let mut list = Vec::new();
    all(&root, &mut list);
    let para = list.iter().find(|el| el.is("p") && el.text() == words).unwrap_or_else(|| panic!("no paragraph {words}: {content}"));
    let name = para.attr_local("style-name").unwrap_or_else(|| panic!("the paragraph {words} names no style: {content}"));
    let style = list
        .iter()
        .find(|el| el.is("style") && el.attr_local("family") == Some("paragraph") && el.attr_local("name") == Some(name))
        .unwrap_or_else(|| panic!("no paragraph style {name}: {content}"));
    let props = style.child("paragraph-properties").unwrap_or_else(|| panic!("style {name} has no paragraph properties: {content}"));
    props.attr_local("margin-left").unwrap_or_else(|| panic!("style {name} says no margin-left: {content}")).to_owned()
}

/// A length attribute's number in centimetres.
fn cm_of(text: &str) -> f64 {
    if let Some(number) = text.strip_suffix("cm") {
        number.parse().unwrap_or_else(|_| panic!("no number in {text}"))
    } else if let Some(number) = text.strip_suffix("mm") {
        number.parse::<f64>().unwrap_or_else(|_| panic!("no number in {text}")) / 10.0
    } else if let Some(number) = text.strip_suffix("in") {
        number.parse::<f64>().unwrap_or_else(|_| panic!("no number in {text}")) * 2.54
    } else if let Some(number) = text.strip_suffix("pt") {
        number.parse::<f64>().unwrap_or_else(|_| panic!("no number in {text}")) * 2.54 / 72.0
    } else {
        panic!("no length unit in {text}")
    }
}

/// The list style `levels` named `L1`, in the drawing `base` in place of its list style; `common` puts it in `office:styles`.
fn with_style(base: &str, levels: &str, common: bool) -> String {
    let style = format!(r#"<text:list-style style:name="L1">{levels}</text:list-style>"#);
    let from = base.find("<text:list-style style:name=\"L1\">").unwrap();
    let to = base[from..].find("</text:list-style>").unwrap() + from + "</text:list-style>".len();
    let mut xml = format!("{}{}{}", &base[..from], style, &base[to..]);
    if common {
        let at = xml.find(&style).unwrap();
        xml.replace_range(at..at + style.len(), "");
        let open = xml.find("<office:automatic-styles>").unwrap();
        xml.insert_str(open, &format!("<office:styles>{style}</office:styles>"));
    }
    xml
}

fn bullet_level(level: usize, space: f64, width: f64, mark: &str) -> String {
    format!(
        r#"<text:list-level-style-bullet text:level="{level}" text:bullet-char="{mark}"><style:list-level-properties text:space-before="{space}cm" text:min-label-width="{width}cm"/></text:list-level-style-bullet>"#
    )
}

fn picture_level(level: usize, space: f64, width: f64) -> String {
    format!(
        r#"<text:list-level-style-image text:level="{level}"><style:list-level-properties text:space-before="{space}cm" text:min-label-width="{width}cm"/>{PIXEL}</text:list-level-style-image>"#
    )
}

/// The margin of the indented line of a list whose second level is a picture is the level of that line's, in the file and in a new `.odg`.
#[test]
fn an_indented_line_of_a_list_with_a_picture_level_says_the_margin_the_file_gives_it() {
    for (what, xml) in [("file 1", FILE_1), ("file 3", FILE_3)] {
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, "in.fodg", xml.as_bytes());
        let id = first_shape_id(&s);
        run(&mut s, "text.format", json!({ "ids": [id], "start": 4, "end": 7, "indent": "increase" }));
        run(&mut s, "file.save", json!({}));
        let content = text_part(&dir.read("in.fodg"));
        assert_eq!(margin_left(&content, "two"), "1.34cm", "{what}, into the file: {content}");

        let dir = Dir::new();
        let mut s = packaged(&dir, "in.odg", xml);
        let id = first_shape_id(&s);
        run(&mut s, "text.format", json!({ "ids": [id], "start": 4, "end": 7, "indent": "increase" }));
        run(&mut s, "file.save", json!({}));
        let content = text_part(&dir.read("in.odg"));
        assert_eq!(margin_left(&content, "two"), "1.34cm", "{what}, into the .odg: {content}");

        let dir = Dir::new();
        let mut s = packaged(&dir, "in.odg", xml);
        let id = first_shape_id(&s);
        run(&mut s, "text.format", json!({ "ids": [id], "start": 4, "end": 7, "indent": "increase" }));
        run(&mut s, "file.save_as", json!({ "path": dir.path("out.odg") }));
        let content = text_part(&dir.read("out.odg"));
        assert_eq!(margin_left(&content, "two"), "1.34cm", "{what}, as an .odg: {content}");
    }
}

/// A line joined with another level's through the picture level keeps its margin and the window's look.
#[test]
fn a_joined_line_of_a_list_with_a_picture_level_keeps_its_margin() {
    for (what, package) in [("flat, into the file", false), ("package, into the .odg", true), ("package, as an .odg", true)] {
        let dir = Dir::new();
        let mut s = if package { packaged(&dir, "in.odg", FILE_2) } else { open_bytes_in(&dir, "in.fodg", FILE_2.as_bytes()) };
        let id = first_shape_id(&s);
        run(&mut s, "shape.set_text", json!({ "id": id, "text": "X", "start": 10, "end": 16 }));
        let before = run(&mut s, "shape.formatting", json!({ "ids": [id], "start": 10, "end": 14 }));
        let save_as = what.ends_with("as an .odg");
        let name = if save_as {
            "out.odg"
        } else if package {
            "in.odg"
        } else {
            "in.fodg"
        };
        if save_as {
            run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
        } else {
            run(&mut s, "file.save", json!({}));
        }
        let bytes = dir.read(name);
        let content = text_part(&bytes);
        assert_eq!(margin_left(&content, "Xtwo"), "1.2cm", "{what}: {content}");
        let mut again = open_bytes_in(&dir, &format!("again-{name}"), &bytes);
        let id = first_shape_id(&again);
        let after = run(&mut again, "shape.formatting", json!({ "ids": [id], "start": 10, "end": 14 }));
        assert_eq!(after, before, "{what}, opened again: {content}");
    }
}

/// The levels after a picture level keep their own places, in the file and in a new `.odg`.
#[test]
fn the_levels_around_a_picture_level_keep_their_margins() {
    let numbered = r#"<text:list-level-style-number text:level="2" text:num-format="1" text:num-suffix="."><style:list-level-properties text:space-before="0.3cm" text:min-label-width="0.9cm"/></text:list-level-style-number>"#;
    let cases = [
        ("a picture at level 1 and a dot at level 2", format!("{}{}", picture_level(1, 1.6, 0.8), bullet_level(2, 0.3, 0.9, "○")), 1.27),
        ("a picture at every level", format!("{}{}", picture_level(1, 0.3, 0.9), picture_level(2, 1.6, 0.8)), 1.27),
        ("a numbered level after a picture", format!("{}{numbered}", picture_level(1, 1.6, 0.8)), 1.27),
    ];
    for (what, levels, wanted) in cases {
        for common in [false, true] {
            let xml = with_style(FILE_1, &levels, common);
            let dir = Dir::new();
            let mut s = open_bytes_in(&dir, "in.fodg", xml.as_bytes());
            let id = first_shape_id(&s);
            run(&mut s, "text.format", json!({ "ids": [id], "start": 4, "end": 7, "indent": "increase" }));
            let path = dir.path("out.odg");
            run(&mut s, "file.save_as", json!({ "path": path }));
            let content = text_part(&dir.read("out.odg"));
            let margin = margin_left(&content, "two");
            assert!((cm_of(&margin) - wanted).abs() < 0.02, "{what}, common {common}: margin {margin}: {content}");
        }
    }
}

/// A picture level after a bullet level is not taken for the bullet: formatting the bullet's line writes the bullet's new indent to the bullet.
#[test]
fn a_picture_level_after_a_bullet_level_leaves_the_bullets_place() {
    let dir = Dir::new();
    let style = r#"<text:list-style style:name="L1"><text:list-level-style-bullet text:level="1" text:bullet-char="●"><style:list-level-properties text:list-level-position-and-space-mode="label-alignment"><style:list-level-label-alignment text:label-followed-by="listtab" fo:margin-left="0.5cm" fo:text-indent="-0.5cm"/></style:list-level-properties></text:list-level-style-bullet><text:list-level-style-image text:level="2" xlink:href="Pictures/mark.png"><style:list-level-properties text:list-level-position-and-space-mode="label-alignment"><style:list-level-label-alignment text:label-followed-by="listtab" fo:margin-left="1.5cm" fo:text-indent="-0.5cm"/></style:list-level-properties></text:list-level-style-image></text:list-style>"#;
    let item = r#"<text:list text:style-name="L1"><text:list-item><text:p>One</text:p></text:list-item></text:list>"#;
    let mut d = Drawing::new();
    d.auto.push_str(style);
    let d = d.page(&rect("A", (2.0, 3.0, 6.0, 3.0), "").replace("<text:p/>", item)).file("Pictures/mark.png", &png());
    let mut s = open_bytes_in(&dir, "a.odg", &d.bytes());
    let id = id_of(s.document().unwrap(), 0, "A");
    run(&mut s, "text.format", json!({ "ids": [id], "ind_left": 1.0 }));
    save_loose(&mut s);
    let mut again = open_bytes_in(&dir, "b.odg", &dir.read("a.odg"));
    let id = id_of(again.document().unwrap(), 0, "A");
    let settings = run(&mut again, "text.settings", json!({ "ids": [id], "start": 0 }));
    let ind = settings["shapes"][0]["ind_left"].as_f64().unwrap_or(f64::NAN);
    assert!((ind - 1.0).abs() < 1e-6, "{settings}");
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
