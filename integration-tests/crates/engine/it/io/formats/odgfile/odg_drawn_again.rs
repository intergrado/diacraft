//! **What the session draws after an edit is what the file draws after it is saved and opened again.** The markup of a shape can say another thing of its words or of its dashes than the cells do: words that
//! are typed into an empty shape get the block that its styles give words, and a dash of another program is matched by the weight and the cap of the line. The
//! drawing is compared as it is exported, on many shapes at once.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_file::save_loose;
use crate::run;
use crate::support::odg_build::{Dir, Drawing, id_of, open_bytes_in, open_drawing};

const LONG: &str = "alpha beta gamma delta epsilon zeta eta theta iota kappa lambda";

const ONE_LINE: &str = r#"fo:wrap-option="no-wrap""#;
const BREAKS: &str = r#"fo:wrap-option="wrap""#;

/// A dash by its lengths in centimetres, two kinds of mark, one in per cent of the weight, and one that the file has not.
const DASHES: [&str; 4] = [
    r#"<draw:stroke-dash draw:name="Dash" draw:style="rect" draw:dots1="1" draw:dots1-length="0.2cm" draw:distance="0.2cm"/>"#,
    r#"<draw:stroke-dash draw:name="Dash" draw:style="rect" draw:dots1="1" draw:dots1-length="0.4cm" draw:dots2="1" draw:dots2-length="0.1cm" draw:distance="0.1cm"/>"#,
    r#"<draw:stroke-dash draw:name="Dash" draw:style="rect" draw:dots1="1" draw:dots1-length="300%" draw:distance="100%"/>"#,
    "",
];

/// What the style of a line says of it, and what the one above says.
const PLACES: [(&str, &str); 7] = [
    (r#"draw:stroke="dash" draw:stroke-dash="Dash""#, ""),
    (r#"draw:stroke="dash""#, r#"draw:stroke-dash="Dash""#),
    (r#"draw:stroke="dash""#, ""),
    (r#"draw:stroke-dash="Dash""#, r#"draw:stroke="dash""#),
    ("", r#"draw:stroke="dash" draw:stroke-dash="Dash""#),
    (r#"draw:stroke="dash" draw:stroke-dash="Dash" svg:stroke-width="0.05cm""#, r#"svg:stroke-linecap="round""#),
    (r#"draw:stroke-dash="Dash""#, ""),
];

type Step = (&'static str, Value);

/// The page as it is exported.
pub(super) fn exported(dir: &Dir, s: &mut Session) -> String {
    run(s, "file.export", json!({ "path": dir.path("page.svg") }));
    String::from_utf8(dir.read("page.svg")).unwrap()
}

/// The lines of words, in the order they are drawn.
fn words_drawn(svg: &str) -> Vec<String> {
    let texts = svg.split("<text").skip(1).map(|text| text.split("</text>").next().unwrap());
    texts.map(|text| text.split('>').skip(1).map(|run| run.split('<').next().unwrap()).collect::<String>()).collect()
}

/// The dashes and the weight of each line, in the order they are drawn.
fn lines_drawn(svg: &str) -> Vec<String> {
    let value = |tag: &str, name: &str| Some(tag.split_once(&format!(" {name}=\""))?.1.split('"').next()?.to_owned());
    let tags = svg.split('<').filter(|tag| tag.contains(" stroke-width=\""));
    tags.map(|tag| format!("{:?} {:?}", value(tag, "stroke-width"), value(tag, "stroke-dasharray"))).collect()
}

/// Saves the drawing and opens the file: `drawn` is what the session has. The save after it is no edit.
#[track_caller]
pub(super) fn assert_drawn_again(dir: &Dir, s: &mut Session, drawn: fn(&str) -> Vec<String>, what: &str) {
    let shown = drawn(&exported(dir, s));
    save_loose(s);
    assert_eq!(save_loose(s)["edited"], false, "{what}: a save with nothing changed is no edit");
    let mut again = open_bytes_in(dir, "b.odg", &dir.read("a.odg"));
    let read = drawn(&exported(dir, &mut again));
    assert_eq!(read.len(), shown.len(), "{what}: as many are drawn");
    for (at, (read, shown)) in read.iter().zip(&shown).enumerate() {
        assert_eq!(read, shown, "{what}: number {at}");
    }
}

/// The same for the drawing saved as DiaCraft's own file, opened, and saved as an `.odg`.
#[track_caller]
pub(super) fn assert_drawn_by_way_of_diacraft(dir: &Dir, s: &mut Session, drawn: fn(&str) -> Vec<String>, what: &str) {
    let shown = drawn(&exported(dir, s));
    run(s, "file.save_as", json!({ "path": dir.path("c.diacraft") }));
    let mut own = Session::isolated();
    run(&mut own, "file.open", json!({ "path": dir.path("c.diacraft") }));
    run(&mut own, "file.save_as", json!({ "path": dir.path("d.odg") }));
    let mut again = open_bytes_in(dir, "e.odg", &dir.read("d.odg"));
    assert_eq!(drawn(&exported(dir, &mut again)), shown, "{what}: by way of a .diacraft file");
}

/// The shapes that words are typed into: an outline with a text area of its own, one with none, a rectangle and an ellipse.
fn empty_shape(kind: usize, style: &str, name: &str, (x, y): (f64, f64)) -> String {
    let frame = format!(r#"draw:style-name="{style}" {name} svg:x="{x}cm" svg:y="{y}cm" svg:width="4cm" svg:height="2.5cm""#);
    let outline = |area: &str| {
        format!(
            r#"<draw:custom-shape {frame}><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" {area} draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 Z N"/></draw:custom-shape>"#
        )
    };
    match kind {
        0 => outline(r#"draw:text-areas="2000 1000 19600 20600""#),
        1 => outline(""),
        2 => format!("<draw:rect {frame}/>"),
        _ => format!("<draw:ellipse {frame}/>"),
    }
}

/// A drawing of empty shapes of each kind, with each place of the words along the line, each alignment of the paragraph style that the shape names, and each way that the shape or the words go. The
/// default graphic style says `default`, and each shape's own style `own`. Gives the names of the shapes, too.
fn empty_shapes(default: &str, own: &str) -> (Drawing, Vec<String>) {
    let (mut auto, mut shapes, mut names) = (String::new(), String::new(), Vec::new());
    for align in ["", "start", "center"] {
        let says = if align.is_empty() { String::new() } else { format!(r#"<style:paragraph-properties fo:text-align="{align}"/>"#) };
        auto.push_str(&format!(r#"<style:style style:name="P{align}" style:family="paragraph">{says}</style:style>"#));
        for (at, place) in ["", "left", "center", "justify"].into_iter().enumerate() {
            for (way, goes) in ["", r#"draw:auto-grow-height="false""#, r#"style:writing-mode="tb-rl""#].into_iter().enumerate() {
                let style = format!("g{align}{at}{way}");
                let place = if place.is_empty() { String::new() } else { format!(r#"draw:textarea-horizontal-align="{place}""#) };
                auto.push_str(&format!(
                    r#"<style:style style:name="{style}" style:family="graphic" style:parent-style-name="standard"><style:graphic-properties {own} {place} {goes}/></style:style>"#
                ));
                for kind in 0..4 {
                    let name = format!("{style}{kind}");
                    let row = u32::try_from(names.len()).unwrap();
                    // (A shape off the page is not exported. They may lie over one another.)
                    let spot = (0.5 + 1.4 * f64::from(row % 12), 1.0 + 2.0 * f64::from(row / 12));
                    shapes.push_str(&empty_shape(kind, &style, &format!(r#"draw:name="{name}" draw:text-style-name="P{align}""#), spot));
                    names.push(name);
                }
            }
        }
    }
    let common = format!(
        r#"<style:default-style style:family="graphic"><style:graphic-properties {default}/></style:default-style><style:style style:name="standard" style:family="graphic"/>"#
    );
    let mut drawing = Drawing::new().common(&common);
    drawing.auto = auto;
    (drawing.page(&shapes), names)
}

/// Types into every shape, takes the words out and types again, each with a save.
fn typed(default: &str, own: &str) {
    let (drawing, names) = empty_shapes(default, own);
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing);
    let ids: Vec<u32> = names.iter().map(|name| id_of(s.document().unwrap(), 0, name)).collect();
    for words in [true, false, true] {
        for (id, name) in ids.iter().zip(&names) {
            let text = if words { format!("{name} {LONG}") } else { String::new() };
            run(&mut s, "shape.set_text", json!({ "id": id, "text": text }));
        }
        let lines = words_drawn(&exported(&dir, &mut s)).len();
        assert!(if words { lines > names.len() } else { lines == 0 }, "every shape is on the page: {lines}");
        assert_drawn_again(&dir, &mut s, words_drawn, &format!("default {default}, own {own}, typed {words}"));
    }
    assert_drawn_by_way_of_diacraft(&dir, &mut s, words_drawn, &format!("default {default}, own {own}"));
}

#[test]
fn words_typed_into_empty_shapes_of_a_file_on_one_line_are_drawn_again() {
    typed(ONE_LINE, "");
}

#[test]
fn words_typed_into_empty_shapes_that_say_one_line_are_drawn_again() {
    typed("", ONE_LINE);
}

#[test]
fn words_typed_into_empty_shapes_of_a_file_whose_words_break_are_drawn_again() {
    typed(BREAKS, "");
}

#[test]
fn words_typed_into_empty_shapes_that_say_nothing_of_a_line_are_drawn_again() {
    typed("", "");
}

/// A drawing with a custom shape, a rectangle, a path, a line and a connector in each of [`PLACES`].
fn dashed(dash: &str) -> Drawing {
    let (mut common, mut auto, mut shapes) = (dash.to_owned(), String::new(), String::new());
    for (at, (own, above)) in PLACES.into_iter().enumerate() {
        let x = 0.5 + 2.9 * f64::from(u32::try_from(at).unwrap());
        common.push_str(&format!(r#"<style:style style:name="above{at}" style:family="graphic"><style:graphic-properties {above}/></style:style>"#));
        auto.push_str(&format!(
            r#"<style:style style:name="gr{at}" style:family="graphic" style:parent-style-name="above{at}"><style:graphic-properties {own}/></style:style>"#
        ));
        for kind in [0, 2] {
            let y = if kind == 0 { 1.0 } else { 4.0 };
            shapes.push_str(&empty_shape(kind, &format!("gr{at}"), &format!(r#"draw:name="box{at}{kind}""#), (x, y)));
        }
        let frame = format!(r#"draw:style-name="gr{at}" svg:x="{x}cm" svg:y="7cm" svg:width="2.5cm" svg:height="2cm""#);
        shapes.push_str(&format!(r#"<draw:path {frame} draw:name="path{at}" svg:viewBox="0 0 4000 2000" svg:d="M0 2000l2000-2000 2000 2000z"/>"#));
        let end = x + 2.5;
        let line = |y: f64| format!(r#"draw:style-name="gr{at}" svg:x1="{x}cm" svg:y1="{y}cm" svg:x2="{end}cm" svg:y2="{y}cm""#);
        shapes.push_str(&format!(r#"<draw:line draw:name="line{at}" {}/>"#, line(10.0)));
        shapes.push_str(&format!(r#"<draw:connector draw:name="connector{at}" draw:type="line" {}/>"#, line(11.0)));
    }
    let mut drawing = Drawing::new().common(&common);
    drawing.auto = auto;
    drawing.page(&shapes)
}

/// Edits of dashed lines by their `ID`s: `boxes` are those that can be changed into another shape, and `all` has every one.
fn edits_of_lines(boxes: &[u32], all: &[u32]) -> Vec<(&'static str, Vec<Step>)> {
    let weight = ("shape.format", json!({ "ids": all, "weight": 3 }));
    let copy = [("edit.copy", json!({ "ids": all })), ("edit.paste", json!({ "x": 4.1, "y": 3.8 }))];
    let caps = |cap: &str| all.iter().map(|id| ("sheet.set_cell", json!({ "id": id, "cell": "LineCap", "formula": cap }))).collect::<Vec<Step>>();
    let theme = ("theme.apply", json!({ "theme": "tidepool" }));
    let quick = vec![theme.clone(), ("shape.quick_style", json!({ "ids": all, "row": 4, "column": 3 }))];
    vec![
        ("another shape", vec![("shape.change", json!({ "ids": boxes, "master": "ellipse", "stencil": "basic" }))]),
        ("a weight", vec![weight.clone()]),
        ("a round cap", caps("0")),
        ("a square cap", caps("2")),
        ("a weight and a copy", [vec![weight.clone()], copy.to_vec()].concat()),
        ("a cap and a copy", [caps("0"), copy.to_vec()].concat()),
        ("a group and a weight", vec![("shape.group", json!({ "ids": all })), weight]),
        ("a theme and a copy", [vec![theme], copy.to_vec()].concat()),
        ("a quick style and a copy", [quick, copy.to_vec()].concat()),
    ]
}

fn lines_edited(dash: &str) {
    let drawing = dashed(dash);
    for at in 0..9 {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &drawing);
        let of = |names: &[&str]| -> Vec<u32> {
            let doc = s.document().unwrap();
            (0..PLACES.len())
                .flat_map(|at| names.iter().map(move |name| name.replace('#', &at.to_string())))
                .map(|name| id_of(doc, 0, &name))
                .collect()
        };
        let boxes = of(&["box#0", "box#2", "path#"]);
        let all = [boxes.clone(), of(&["line#", "connector#"])].concat();
        let (what, steps) = edits_of_lines(&boxes, &all).swap_remove(at);
        for (command, params) in &steps {
            run(&mut s, command, params.clone());
        }
        let drawn = lines_drawn(&exported(&dir, &mut s)).len();
        assert!(drawn >= if what.ends_with("a copy") { 2 * all.len() } else { all.len() }, "{what}: every line is on the page: {drawn}");
        let what = format!("{what}, on {dash:?}");
        assert_drawn_again(&dir, &mut s, lines_drawn, &what);
        assert_drawn_by_way_of_diacraft(&dir, &mut s, lines_drawn, &what);
    }
}

#[test]
fn lines_dashed_in_centimetres_are_drawn_again_after_an_edit() {
    lines_edited(DASHES[0]);
}

#[test]
fn lines_dashed_with_two_marks_are_drawn_again_after_an_edit() {
    lines_edited(DASHES[1]);
}

#[test]
fn lines_dashed_in_per_cent_are_drawn_again_after_an_edit() {
    lines_edited(DASHES[2]);
}

#[test]
fn lines_whose_dash_the_file_has_not_are_drawn_again_after_an_edit() {
    lines_edited(DASHES[3]);
}

/// A shape of a file that says nothing of its line is given a dash, and then it is copied or gets another shape, with a save of the same session between and without one. Where no cap is set, the ends are round.
#[test]
fn a_dash_given_in_a_session_is_drawn_again_after_two_saves() {
    let the_box = r#"<draw:custom-shape draw:name="Box" svg:x="3cm" svg:y="3cm" svg:width="3cm" svg:height="0.8cm"><draw:enhanced-geometry/></draw:custom-shape>"#;
    let next: [(&str, usize, Vec<Step>); 2] = [
        ("a copy", 2, vec![("edit.copy", json!({ "ids": [1] })), ("edit.paste", json!({ "x": 5, "y": 2 }))]),
        ("another shape", 1, vec![("shape.change", json!({ "ids": [1], "master": "diamond", "stencil": "basic" }))]),
    ];
    for cap in [None, Some("1"), Some("2")] {
        for (what, count, steps) in &next {
            for between in [true, false] {
                let dir = Dir::new();
                let mut s = open_drawing(&dir, &Drawing::new().page(the_box));
                assert_eq!(id_of(s.document().unwrap(), 0, "Box"), 1);
                run(&mut s, "shape.format", json!({ "ids": [1], "line": "#CC2222", "weight": 2.5, "pattern": 2 }));
                if let Some(cap) = cap {
                    run(&mut s, "sheet.set_cell", json!({ "id": 1, "cell": "LineCap", "formula": cap }));
                }
                if between {
                    save_loose(&mut s);
                }
                for (command, params) in steps {
                    run(&mut s, command, params.clone());
                }
                assert_eq!(lines_drawn(&exported(&dir, &mut s)).len(), *count);
                assert_drawn_again(&dir, &mut s, lines_drawn, &format!("{what}, cap {cap:?}, a save between: {between}"));
            }
        }
    }
}
