//! **What the session draws after an edit is what the file draws after it is saved and opened again, also where the common style of the file says the same as the shape.** A read makes no cell of a value
//! that the style above says as well, and the style of a theme stands between the two in the drawing: the shape then showed the theme's fill, line and
//! letters, or the save was refused. Each edit of a shape is followed by each edit of its theme, with a save after both, on shapes whose fill, line and words are their own, their style's and none.

use diacraft_engine::Session;
use serde_json::{Value, json};

use super::odg_drawn_again::exported;
use crate::io::formats::odgfile::odg_file::save_loose;
use crate::run;
use crate::support::odg_build::{Dir, Drawing, id_of, open_bytes_in, open_drawing, package, part_bytes, part_names};

const LOOK: &str = r##"draw:fill="solid" draw:fill-color="#ffffff" draw:stroke="solid" svg:stroke-color="#000000" svg:stroke-width="0.02cm" draw:textarea-vertical-align="top" fo:padding-left="0.1cm""##;
const LETTERS: &str = r##"fo:color="#000000" fo:font-family="Arial" fo:font-size="14pt""##;

/// A look with a shadow, a gradient, a dash, a square cap and line ends, and what it names.
const RICH: &str = r##"draw:fill="gradient" draw:fill-gradient-name="G" draw:opacity="60%" draw:stroke="dash" draw:stroke-dash="D" svg:stroke-linecap="square" svg:stroke-opacity="70%" draw:marker-start="Arrow" draw:marker-start-width="0.2cm" draw:marker-end="Arrow" draw:marker-end-width="0.3cm" draw:shadow="visible" draw:shadow-offset-x="0.2cm" draw:shadow-offset-y="0.2cm" draw:shadow-color="#cc0000" draw:shadow-opacity="60%""##;
const NAMED: &str = r##"<draw:gradient draw:name="G" draw:style="linear" draw:start-color="#ff0000" draw:end-color="#0000ff" draw:angle="30deg" draw:border="0%"/><draw:stroke-dash draw:name="D" draw:style="rect" draw:dots1="1" draw:dots1-length="0.2cm" draw:distance="0.2cm"/><draw:marker draw:name="Arrow" svg:viewBox="0 0 20 30" svg:d="M10 0l-10 30h20z"/>"##;
/// A look of nothing: no fill, no line and no shadow.
const BARE: &str = r##"draw:fill="none" draw:stroke="none" draw:shadow="hidden" draw:shadow-offset-x="0.2cm" draw:shadow-offset-y="0.2cm" draw:shadow-color="#808080""##;

/// How many looks the shapes have: nothing said, what is given as theirs, and [`ANOTHER`].
const LOOKS: usize = 3;
const ANOTHER: &str = r##"draw:fill="solid" draw:fill-color="#99ccff" draw:stroke="solid" svg:stroke-color="#cc0000" svg:stroke-width="0.1cm" draw:textarea-vertical-align="bottom""##;
/// The same of its words.
const WORDS: [&str; 3] = ["", LETTERS, r##"fo:color="#336699" fo:font-family="Liberation Serif" fo:font-size="10pt""##];

/// The rows of boxes: each look on a style based on `standard`, and on one with no style above it, which a theme puts on its own.
const ROWS: usize = 2 * LOOKS;

type Step = (&'static str, Value);

/// Boxes of each look with each kind of words, and a line of each look, where the common style `standard` or the default style says the look `above` and `letters`. `own` is the look of the shapes that say
/// one like it.
fn drawing(default: bool, (above, own): (&str, &str), letters: &str) -> Drawing {
    let says = format!("<style:graphic-properties {above}/><style:text-properties {letters}/>");
    let (above, standard) = if default { (says.as_str(), "") } else { ("", says.as_str()) };
    let common = format!(
        r#"{NAMED}<style:default-style style:family="graphic">{above}</style:default-style><style:style style:name="standard" style:family="graphic">{standard}</style:style>"#
    );
    let (mut auto, mut shapes) = (String::new(), String::new());
    for (at, words) in WORDS.iter().enumerate() {
        auto.push_str(&format!(r#"<style:style style:name="T{at}" style:family="text"><style:text-properties {words}/></style:style>"#));
    }
    for row in 0..ROWS {
        let (look, above) = (["", own, ANOTHER][row % LOOKS], if row < LOOKS { r#"style:parent-style-name="standard""# } else { "" });
        auto.push_str(&format!(
            r#"<style:style style:name="gr{row}" style:family="graphic" {above}><style:graphic-properties {look}/></style:style>"#
        ));
        for column in 0..WORDS.len() {
            shapes.push_str(&format!(
                r#"<draw:custom-shape draw:name="box{row}{column}" draw:style-name="gr{row}" svg:x="{}cm" svg:y="{}cm" svg:width="4cm" svg:height="1.6cm"><text:p><text:span text:style-name="T{column}">Ferry {row}{column}</text:span></text:p><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 Z N"/></draw:custom-shape>"#,
                1 + 5 * column,
                1 + 2 * row,
            ));
        }
        let y = 14 + row;
        shapes.push_str(&format!(
            r#"<draw:line draw:name="line{row}" draw:style-name="gr{row}" svg:x1="1cm" svg:y1="{y}cm" svg:x2="9cm" svg:y2="{y}cm"/>"#
        ));
    }
    let mut drawing = Drawing::new().common(&common);
    drawing.auto = auto;
    drawing.page(&shapes)
}

/// The boxes, and with them the lines.
fn ids_of(s: &Session) -> (Vec<u32>, Vec<u32>) {
    let of = |name: String| id_of(s.document().unwrap(), 0, &name);
    let boxes: Vec<u32> = (0..ROWS * WORDS.len()).map(|at| of(format!("box{}{}", at / WORDS.len(), at % WORDS.len()))).collect();
    let all = boxes.iter().copied().chain((0..ROWS).map(|row| of(format!("line{row}")))).collect();
    (boxes, all)
}

/// What is drawn: each path, text and stop with its attributes, but for the names that one part of the page gives another.
fn drawn(svg: &str) -> Vec<String> {
    let is_drawn = |tag: &&str| ["path", "text", "tspan", "rect", "ellipse", "stop"].iter().any(|name| tag.starts_with(&format!("{name} ")));
    let unnamed = |tag: &str| {
        let mut parts = tag.split("url(#");
        let first = parts.next().unwrap().to_owned();
        parts.fold(first, |out, part| out + "url(" + part.split_once(')').unwrap().1)
    };
    svg.split('<').filter(is_drawn).map(unnamed).filter(|tag| !tag.contains(" id=")).collect()
}

/// The edits of the shapes, then those of their theme.
fn first_edits(boxes: &[u32], all: &[u32]) -> [Vec<Step>; 4] {
    [
        vec![],
        vec![("shape.change", json!({ "ids": boxes, "master": "ellipse", "stencil": "basic" }))],
        vec![("edit.copy", json!({ "ids": all })), ("edit.paste", json!({ "x": 3.6, "y": 6.2 }))],
        vec![("shape.delete", json!({ "ids": all })), ("edit.undo", json!({}))],
    ]
}

fn second_edits(ids: &[u32]) -> [(&'static str, Vec<Step>); 4] {
    let theme = |name: &str| ("theme.apply", json!({ "theme": name, "variant": 1 }));
    [
        ("a theme", vec![theme("fernwood")]),
        ("two themes", vec![theme("fernwood"), theme("tidepool")]),
        ("a theme and none", vec![theme("fernwood"), ("theme.apply", json!({ "theme": "none" }))]),
        ("a Quick Style", vec![theme("fernwood"), ("shape.quick_style", json!({ "ids": ids, "row": 4, "column": 3 }))]),
    ]
}

/// Every `ID` of a shape of the page.
fn every_id(s: &Session) -> Vec<u32> {
    s.document().unwrap().pages.get(0).unwrap().shapes.iter().map(|shape| shape.id).collect()
}

#[track_caller]
fn assert_same(read: &[String], shown: &[String], what: &str) {
    assert_eq!(read.len(), shown.len(), "{what}: as many are drawn");
    let other: Vec<String> =
        read.iter().zip(shown).filter(|(read, shown)| read != shown).map(|(read, shown)| format!("  {read}\n  {shown}")).collect();
    assert!(other.is_empty(), "{what}: {} are drawn otherwise, from the file and before the save:\n{}", other.len(), other.join("\n"));
}

/// The edit `first` of the shapes and a save, in the same session or with the file opened again, then each edit of the theme and a save.
fn drawn_again(first: usize, drawing: &Drawing) {
    for second in 0..4 {
        for opened in [true, false] {
            let dir = Dir::new();
            let mut s = open_drawing(&dir, drawing);
            let (boxes, all) = ids_of(&s);
            for (command, params) in &first_edits(&boxes, &all)[first] {
                run(&mut s, command, params.clone());
            }
            if first > 0 {
                save_loose(&mut s);
            }
            if opened {
                s = open_bytes_in(&dir, "a.odg", &dir.read("a.odg"));
            }
            let edits = second_edits(&every_id(&s));
            let (name, steps) = &edits[second];
            for (command, params) in steps {
                run(&mut s, command, params.clone());
            }
            let what = format!("edit {first} of the shapes, then {name}, opened between: {opened}");
            let shown = drawn(&exported(&dir, &mut s));
            assert!(shown.iter().filter(|tag| tag.starts_with("text ")).count() >= ROWS * WORDS.len(), "{what}: every word is on the page");
            save_loose(&mut s);
            assert_eq!(save_loose(&mut s)["edited"], false, "{what}: a save with nothing changed is no edit");
            let mut again = open_bytes_in(&dir, "b.odg", &dir.read("a.odg"));
            assert_same(&drawn(&exported(&dir, &mut again)), &shown, &what);
            run(&mut s, "file.save_as", json!({ "path": dir.path("c.diacraft") }));
            let mut own = Session::isolated();
            run(&mut own, "file.open", json!({ "path": dir.path("c.diacraft") }));
            run(&mut own, "file.save_as", json!({ "path": dir.path("d.odg") }));
            let mut again = open_bytes_in(&dir, "e.odg", &dir.read("d.odg"));
            assert_same(&drawn(&exported(&dir, &mut again)), &shown, &format!("{what}, by way of a .diacraft file"));
        }
    }
}

#[test]
fn shapes_that_say_what_their_style_says_are_drawn_again_after_a_theme() {
    drawn_again(0, &drawing(false, (LOOK, LOOK), LETTERS));
}

#[test]
fn shapes_changed_into_another_are_drawn_again_after_a_theme() {
    drawn_again(1, &drawing(false, (LOOK, LOOK), LETTERS));
}

#[test]
fn copies_of_shapes_are_drawn_again_after_a_theme() {
    drawn_again(2, &drawing(false, (LOOK, LOOK), LETTERS));
}

#[test]
fn shapes_that_an_undo_brought_back_are_drawn_again_after_a_theme() {
    drawn_again(3, &drawing(false, (LOOK, LOOK), LETTERS));
}

/// The default style of the file says the look, and the common style nothing.
#[test]
fn shapes_that_say_what_the_default_style_says_are_drawn_again_after_a_theme() {
    for first in 0..4 {
        drawn_again(first, &drawing(true, (LOOK, LOOK), LETTERS));
    }
}

/// The common style says a fill and a face and no more: a shape changed into another writes a white fill, a black line and its own face.
#[test]
fn a_shape_on_a_style_that_says_a_fill_and_a_face_is_drawn_again_after_a_theme() {
    for first in 0..4 {
        drawn_again(first, &drawing(false, (r#"draw:fill="solid""#, LOOK), r#"fo:font-family="Arial""#));
    }
}

/// A shadow, a gradient, a dash, a cap, line ends and shares.
#[test]
fn a_shadow_a_gradient_and_line_ends_that_the_style_says_too_are_drawn_again_after_a_theme() {
    for first in 0..4 {
        drawn_again(first, &drawing(false, (RICH, RICH), LETTERS));
    }
}

/// No fill, no line and no shadow: a theme draws all three.
#[test]
fn shapes_with_no_fill_no_line_and_no_shadow_have_none_after_a_theme() {
    for first in 0..4 {
        drawn_again(first, &drawing(false, (BARE, BARE), LETTERS));
    }
}

/// Another program that gives the shape another fill, line or colour of its letters after the theme is followed, whatever DiaCraft's data holds of them.
#[test]
fn a_value_that_another_program_changes_after_a_theme_is_the_one_shown() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing(false, (LOOK, LOOK), LETTERS));
    run(&mut s, "theme.apply", json!({ "theme": "fernwood", "variant": 1 }));
    save_loose(&mut s);
    let bytes = dir.read("a.odg");
    let files = part_names(&bytes).into_iter().map(|name| {
        let part = part_bytes(&bytes, &name).unwrap();
        let changed = |xml: String| {
            let xml = xml.replace(r##"draw:fill-color="#ffffff""##, r##"draw:fill-color="#ffee00""##);
            xml.replace(r##"svg:stroke-color="#000000""##, r##"svg:stroke-color="#0000ee""##)
                .replace(r##"fo:color="#000000""##, r##"fo:color="#ee0000""##)
        };
        let part = if name == "content.xml" { changed(String::from_utf8(part).unwrap()).into_bytes() } else { part };
        (name, part)
    });
    let edited = package(
        "application/vnd.oasis.opendocument.graphics",
        files.filter(|(name, _)| !matches!(name.as_str(), "mimetype" | "META-INF/manifest.xml")).collect(),
    );
    let mut again = open_bytes_in(&dir, "b.odg", &edited);
    let id = id_of(again.document().unwrap(), 0, "box41");
    let mut value = |cell: &str| run(&mut again, "sheet.cell", json!({ "id": id, "cell": cell }))["value"].as_str().unwrap().to_ascii_lowercase();
    assert_eq!([value("FillForegnd"), value("LineColor"), value("Char.Color")], ["#ffee00", "#0000ee", "#ee0000"]);
}
