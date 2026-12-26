//! **A shape can name an automatic style that its family does not have**. Older programs spelled the family of a graphic style `graphics`, which no reader finds, and a
//! file can have a graphic style and a paragraph style of one name. No edit of such a shape is refused: it gets a style of its own that says what it shows.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_file::save;
use crate::run;
use crate::support::odg_build::{DRAWING, Dir, Drawing, content_of, open_bytes_in, package, rect_on};

const NOTE: &str = r##"<style:style style:name="note" style:family="paragraph"><style:text-properties fo:color="#336699"/></style:style>"##;
/// The look of a graphic style that a shape shows where its name is found.
const LOOK: &str = r##"<style:graphic-properties draw:fill="solid" draw:fill-color="#ffcc00" draw:stroke="solid" svg:stroke-width="0.1cm" svg:stroke-color="#cc0000"/>"##;

/// Edits of the frame, the box and the line, which are the shapes 1, 2 and 3.
const LATER: [Later; 11] = [
    ("bold", |_| (), |s| drop(run(s, "text.format", json!({ "ids": [1], "bold": true })))),
    ("a fill", |_| (), |s| drop(run(s, "shape.format", json!({ "ids": [1, 2, 3], "fill": "#00aa00", "line": "#0000cc" })))),
    ("a move", |_| (), |s| drop(run(s, "shape.move", json!({ "ids": [1], "dx": 0.5, "dy": 0.5 })))),
    ("a group", |_| (), |s| drop(run(s, "shape.group", json!({ "ids": [1, 2] })))),
    (
        "an ungroup",
        |s| drop(run(s, "shape.group", json!({ "ids": [1, 2] }))),
        |s| {
            let group = group_of(s);
            run(s, "shape.ungroup", json!({ "ids": [group] }));
        },
    ),
    (
        "a group moved",
        |s| drop(run(s, "shape.group", json!({ "ids": [1, 2] }))),
        |s| {
            let group = group_of(s);
            run(s, "shape.move", json!({ "ids": [group], "dx": 0.5, "dy": 0.5 }));
        },
    ),
    ("the frame deleted", |_| (), |s| drop(run(s, "shape.delete", json!({ "ids": [1] })))),
    ("the box beside it deleted", |_| (), |s| drop(run(s, "shape.delete", json!({ "ids": [2] })))),
    (
        "a paste",
        |_| (),
        |s| {
            run(s, "edit.copy", json!({ "ids": [1, 2, 3] }));
            run(s, "edit.paste", json!({}));
        },
    ),
    (
        "a layer",
        |_| (),
        |s| {
            run(s, "layer.add", json!({ "name": "New" }));
            run(s, "layer.assign", json!({ "ids": [1], "layers": ["New"] }));
        },
    ),
    ("a comment", |_| (), |s| drop(run(s, "comment.add", json!({ "id": 2, "text": "Later" })))),
];

type Step = (&'static str, Value);

/// The name of an edit, what comes before the save and the opening, and the edit.
type Later = (&'static str, fn(&mut Session), fn(&mut Session));

fn style(name: &str, family: &str, properties: &str) -> String {
    format!(r#"<style:style style:name="{name}" style:family="{family}">{properties}</style:style>"#)
}

/// A frame of two paragraphs, a box and a line, that all name the style `own`. The default graphic style says how clear its letters are, which no cell of a text says.
fn drawing(styles: &str) -> Drawing {
    let clear = r#"<style:text-properties xmlns:loext="urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0" loext:opacity="0%"/>"#;
    let mut drawing = Drawing::new().common(&format!(r#"<style:default-style style:family="graphic">{clear}</style:default-style>"#));
    drawing.auto = format!("{styles}{NOTE}");
    let frame = r#"<draw:frame draw:style-name="own" draw:layer="layout" svg:width="14cm" svg:height="3cm" svg:x="2cm" svg:y="2cm"><draw:text-box><text:p text:style-name="note">Harbour timetable</text:p><text:p text:style-name="own">Winter boats</text:p></draw:text-box></draw:frame>"#;
    let line = r#"<draw:line draw:style-name="own" draw:layer="layout" svg:x1="2cm" svg:y1="12cm" svg:x2="8cm" svg:y2="12cm"/>"#;
    drawing.page(&format!("{frame}{}{line}", rect_on("own", "Box", (2.0, 8.0, 4.0, 2.0), "words")))
}

/// What the line and the fill of each shape of the page show, the members of a group after the group. A color set by hand is told in the letters of the command, and a cell that a shape
/// does not have shows as its default.
fn looks(s: &Session) -> Vec<Vec<Option<String>>> {
    const LOOK_CELLS: [(&str, &str); 4] = [("FillPattern", "1"), ("FillForegnd", "#ffffff"), ("LinePattern", "1"), ("LineColor", "#000000")];
    let document = s.document().unwrap();
    let said = |shape: &diacraft_doc::Shape, (cell, default): (&str, &str)| {
        let value = shape.sheet.cell(cell).and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_lowercase());
        Some(value.unwrap_or_else(|| default.to_owned()))
    };
    let shown = |shape: &diacraft_doc::Shape| LOOK_CELLS.map(|cell| said(shape, cell)).to_vec();
    document.pages.get(0).unwrap().shapes.walk().map(|(shape, _)| shown(shape)).collect()
}

fn edits(id: u32) -> Vec<Vec<Step>> {
    vec![
        vec![("text.format", json!({ "ids": [id], "bold": true }))],
        vec![("text.format", json!({ "ids": [id], "italic": true, "size": 30 }))],
        vec![("shape.format", json!({ "ids": [id], "fill": "#00aa00" }))],
        vec![("shape.format", json!({ "ids": [id], "line": "#0000cc", "weight": 3, "pattern": 2 }))],
        vec![("shape.move", json!({ "ids": [id], "dx": 0.5, "dy": 0.5 }))],
        vec![("theme.apply", json!({ "theme": "tidepool" })), ("shape.quick_style", json!({ "ids": [id], "row": 3, "column": 2 }))],
        vec![("shape.duplicate", json!({ "ids": [id] }))],
    ]
}

/// Each edit of each of the three shapes is saved, the file says what the drawing shows, and the shapes that were not edited look as before.
#[test]
fn an_edit_of_a_shape_whose_style_is_of_another_family_is_saved() {
    let look = style("own", "graphic", LOOK);
    let of_words = style("own", "paragraph", r#"<style:text-properties fo:font-style="italic"/>"#);
    let second = style("own", "graphic", r#"<style:graphic-properties draw:fill="none"/>"#);
    let files = [
        ("graphics", vec![style("own", "graphics", LOOK)], false),
        ("paragraph", vec![of_words.clone()], false),
        ("graphic, paragraph", vec![look.clone(), of_words.clone()], true),
        ("paragraph, graphic", vec![of_words, look.clone()], true),
        ("graphic, graphic", vec![look, second], true),
    ];
    for (family, styles, is_found) in files {
        let start = drawing(&styles.concat()).bytes();
        for id in 1..=3 {
            for steps in edits(id) {
                let what = format!("{family}, {id}: {steps:?}");
                let dir = Dir::new();
                let mut s = open_bytes_in(&dir, "a.odg", &start);
                let before = looks(&s);
                assert_eq!(before[1][1].as_deref() == Some("#ffcc00"), is_found, "{what}: {before:?}");
                for (command, params) in &steps {
                    run(&mut s, command, params.clone());
                }
                save(&mut s);
                let bytes = dir.read("a.odg");
                let shown = looks(&s);
                assert_eq!(looks(&open_bytes_in(&dir, "b.odg", &bytes)), shown, "{what}");
                for other in (0..3).filter(|other| *other + 1 != id as usize && steps.len() == 1) {
                    assert_eq!(shown[other], before[other], "{what}");
                }
                // (A style that the save makes can stand between them.)
                let content = content_of(&bytes);
                let stands_once = |style: &String| content.matches(style.as_str()).count() == 1;
                assert!(styles.iter().all(stands_once), "the styles that others name stay as they were: {what}: {content}");
            }
        }
    }
}

/// The one group of the page.
fn group_of(s: &Session) -> u32 {
    s.document().unwrap().pages.get(0).unwrap().shapes.iter().find(|shape| !shape.children.is_empty()).unwrap().id
}

/// A comment on the frame, a save and an opening put the shapes on another way through the writer: there too each edit is saved, whether the family of the style is misspelled or not
/// said, and whether the content says its version or not.
#[test]
fn an_edit_after_a_comment_and_an_opening_is_saved_for_a_style_of_no_family() {
    let named = style("own", "graphics", LOOK);
    let unsaid = named.replace(r#" style:family="graphics""#, "");
    for (styles, version) in [(&named, true), (&named, false), (&unsaid, true), (&unsaid, false)] {
        let made = drawing(styles);
        let content = if version { made.content_xml() } else { made.content_xml().replacen(r#" office:version="1.3""#, "", 1) };
        assert_eq!(content.contains("office:version"), version);
        let parts = [("content.xml", content), ("styles.xml", made.styles_xml()), ("meta.xml", made.meta_xml())];
        let start = package(DRAWING, parts.map(|(name, part)| (name.to_owned(), part.into_bytes())).to_vec());
        for (name, first, later) in LATER {
            let what = format!("{name}, version {version}: {styles}");
            let dir = Dir::new();
            let mut s = open_bytes_in(&dir, "a.odg", &start);
            run(&mut s, "comment.add", json!({ "id": 1, "text": "First" }));
            first(&mut s);
            save(&mut s);
            let shown = looks(&s);
            let mut s = open_bytes_in(&dir, "b.odg", &dir.read("a.odg"));
            assert_eq!(looks(&s), shown, "{what}");
            later(&mut s);
            save(&mut s);
            let bytes = dir.read("b.odg");
            assert_eq!(looks(&open_bytes_in(&dir, "c.odg", &bytes)), looks(&s), "{what}");
            assert!(content_of(&bytes).contains(styles.as_str()), "the styles that others name stay as they were: {what}");
        }
    }
}
