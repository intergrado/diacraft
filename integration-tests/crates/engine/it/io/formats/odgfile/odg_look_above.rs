//! **A shape that is pasted looks as the shape that was copied, also in the file.** The style of a shape can say a thing in part and leave the rest to the common style above it: a line names its
//! arrowhead, and the common style says how wide it is. A pasted shape is written as a new element with no common style above it, so it says the whole itself.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_page_drawn::drawn_again;
use crate::run;
use crate::support::odg_build::{Dir, Drawing, content_of, open_bytes_in, open_drawing};

/// What the drawings here define: two arrowheads, one of them a ring that is drawn about the end of its line, a dash, two gradients, a hatch.
const DEFINED: &str = r##"<draw:marker draw:name="Tip" svg:viewBox="0 0 20 30" svg:d="M10 0l-10 30h20z"/><draw:marker draw:name="Ring" svg:viewBox="0 0 1131 1131" svg:d="M462 1118l-102-29-102-51-93-72-72-93-51-102-29-102-13-105 13-102 29-106 51-102 72-89 93-72 102-50 102-34 106-9 101 9 106 34 98 50 93 72 72 89 51 102 29 106 13 102-13 105-29 102-51 102-72 93-93 72-98 51-106 29-101 13z"/><draw:stroke-dash draw:name="Dash" draw:style="rect" draw:dots1="1" draw:dots1-length="0.5cm" draw:distance="0.2cm"/><draw:gradient draw:name="Slope" draw:style="linear" draw:start-color="#ff0000" draw:end-color="#0000ff" draw:start-intensity="100%" draw:end-intensity="100%" draw:angle="30deg" draw:border="0%"/><draw:gradient draw:name="Square" draw:style="square" draw:cx="30%" draw:cy="60%" draw:start-color="#ffff00" draw:end-color="#008800" draw:start-intensity="100%" draw:end-intensity="100%" draw:angle="20deg" draw:border="10%"/><draw:hatch draw:name="Lines" draw:style="single" draw:color="#3465a4" draw:distance="0.2cm" draw:rotation="450"/>"##;

/// What the style of a line says of its look, what the common style above says, and the one above that.
const LINES: [[&str; 3]; 9] = [
    [r#"draw:marker-end="Tip""#, r#"draw:marker-end-width="0.3cm""#, ""],
    [r#"draw:marker-end="Tip""#, "", r#"draw:marker-end-width="0.6cm""#],
    [r#"draw:marker-end="Tip""#, r#"draw:marker-end-width="0.3cm" svg:stroke-width="0.1cm""#, r#"draw:marker-end-width="0.8cm""#],
    [r#"draw:marker-end="Tip" draw:marker-end-width="0.3cm""#, r#"draw:marker-end-width="0.8cm""#, ""],
    [r#"draw:marker-end="Tip""#, "", ""],
    [r#"draw:marker-end-width="0.4cm""#, r#"draw:marker-end="Tip""#, ""],
    [r#"draw:marker-end="Ring""#, r#"draw:marker-end-width="0.4cm""#, r#"draw:marker-end-center="true""#],
    [
        r#"draw:marker-start="Tip" draw:marker-end="Ring""#,
        r#"draw:marker-start-width="0.5cm" draw:marker-start-center="true" draw:marker-end-width="0.3cm""#,
        "",
    ],
    ["", r#"draw:marker-end="Tip" draw:marker-end-width="0.3cm""#, ""],
];

/// The same of the fill of a shape.
const FILLS: [[&str; 3]; 10] = [
    [r#"draw:fill-gradient-name="Slope""#, r#"draw:fill="gradient""#, ""],
    [r#"draw:fill="gradient""#, r#"draw:fill-gradient-name="Slope""#, ""],
    [r#"draw:fill="gradient""#, "", r#"draw:fill-gradient-name="Slope""#],
    ["", r#"draw:fill="gradient" draw:fill-gradient-name="Slope""#, ""],
    [r#"draw:opacity="50%""#, r#"draw:fill="gradient" draw:fill-gradient-name="Slope""#, ""],
    [r#"draw:fill-gradient-name="Slope""#, r#"draw:fill="gradient" draw:fill-gradient-name="Square""#, ""],
    [r#"draw:fill="gradient" draw:fill-gradient-name="Slope""#, "", ""],
    [r#"draw:fill-gradient-name="Slope""#, r##"draw:fill="solid" draw:fill-color="#00cc00""##, r#"draw:fill="gradient""#],
    [r#"draw:fill="hatch""#, r##"draw:fill-hatch-name="Lines" draw:fill-hatch-solid="true" draw:fill-color="#ffff00""##, ""],
    [r#"draw:fill-gradient-name="Slope""#, r#"draw:fill="none""#, ""],
];

/// The same of the dash of a line.
const DASHES: [[&str; 3]; 5] = [
    [r#"draw:stroke="dash""#, r#"draw:stroke-dash="Dash""#, ""],
    [r#"draw:stroke="dash""#, "", r#"draw:stroke-dash="Dash""#],
    [r#"draw:stroke="dash""#, "", ""],
    [r#"draw:stroke-dash="Dash""#, r#"draw:stroke="dash""#, ""],
    ["", r#"draw:stroke="dash" draw:stroke-dash="Dash""#, ""],
];

/// A way to make new elements: its name, the page that it draws on, and its commands.
type Way = (&'static str, u32, Vec<(&'static str, Value)>);

/// An A4 page with `shapes`, whose style `gr1` says `own` under the common styles that say `above` and `top`.
fn drawing([own, above, top]: [&str; 3], shapes: &str) -> Drawing {
    let style = |name: &str, parent: &str, says: &str| {
        format!(r#"<style:style style:name="{name}" style:family="graphic"{parent}><style:graphic-properties {says}/></style:style>"#)
    };
    let mut drawing =
        Drawing::new().common(DEFINED).common(&style("top", "", top)).common(&style("above", r#" style:parent-style-name="top""#, above));
    drawing.auto = style("gr1", r#" style:parent-style-name="above""#, own);
    drawing.page(shapes).page("")
}

/// A line, one in a group, a connector and an open path in one, and a polyline.
fn lines() -> String {
    let line = |tag: &str, y: f64| format!(r#"<draw:{tag} draw:style-name="gr1" svg:x1="1cm" svg:y1="{y}cm" svg:x2="4cm" svg:y2="{}cm"/>"#, y + 1.0);
    let points = |y: f64| format!(r#"draw:style-name="gr1" svg:x="1cm" svg:y="{y}cm" svg:width="4cm" svg:height="3cm" svg:viewBox="0 0 4000 3000""#);
    format!(
        r#"{}<draw:g>{}</draw:g><draw:g>{}<draw:path {} svg:d="M0 0c1000 3000 3000 3000 4000 0"/></draw:g><draw:polyline {} draw:points="0,0 2000,3000 4000,1000"/>"#,
        line("line", 1.0),
        line("line", 3.0),
        line(r#"connector draw:type="line""#, 5.0),
        points(7.0),
        points(11.0)
    )
}

/// A rectangle, and a shape with an outline of its own in a group.
fn boxes() -> String {
    let frame = |y: f64| format!(r#"draw:style-name="gr1" svg:x="1cm" svg:y="{y}cm" svg:width="4cm" svg:height="3cm""#);
    format!(
        r#"<draw:rect {}/><draw:g><draw:custom-shape {}><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 Z N"/></draw:custom-shape></draw:g>"#,
        frame(1.0),
        frame(6.0)
    )
}

/// The page at `page` as it is exported, one text for each element. (A group with no place of its own, and the name that a save gives it, are elements of the file alone.)
fn exported(s: &mut Session, dir: &Dir, page: u32) -> Vec<String> {
    run(s, "file.export", json!({ "path": dir.path("page.svg"), "page": page }));
    let svg = String::from_utf8(dir.read("page.svg")).unwrap();
    let elements = svg.split('<').filter_map(|element| Some(element.split_once('>')?.0.to_owned()));
    elements.filter(|element| !["g", "title"].contains(&element.trim_start_matches('/'))).collect()
}

/// Whether two elements are one: each word and each number the same, the numbers to a tenth of a pixel. (A path of an `.odg` is written in whole hundredths of a millimetre.)
fn same(a: &str, b: &str) -> bool {
    let parts = |text: &str| -> Vec<String> {
        let mut parts = vec![String::new()];
        let mut digits = false;
        for letter in text.chars() {
            let is = letter.is_ascii_digit() || letter == '.' || letter == '-';
            if is != digits {
                parts.push(String::new());
                digits = is;
            }
            parts.last_mut().unwrap().push(letter);
        }
        parts
    };
    let (a, b) = (parts(a), parts(b));
    let one = |(a, b): (&String, &String)| a == b || matches!((a.parse::<f64>(), b.parse::<f64>()), (Ok(a), Ok(b)) if (a - b).abs() <= 0.12);
    a.len() == b.len() && a.iter().zip(&b).all(one)
}

#[track_caller]
fn assert_same(shown: &[String], read: &[String], what: &str) {
    let differ: Vec<_> = shown.iter().zip(read).filter(|(a, b)| !same(a, b)).collect();
    assert!(
        shown.len() == read.len() && differ.is_empty(),
        "{what}: {} elements, {} in the file, these differ: {differ:#?}",
        shown.len(),
        read.len()
    );
}

fn all_shapes(s: &mut Session) -> Vec<u32> {
    let ids = run(s, "select.by_type", json!({ "types": ["shape", "group"], "page": 0 }))["ids"].as_array().unwrap().clone();
    ids.iter().map(|id| u32::try_from(id.as_u64().unwrap()).unwrap()).collect()
}

/// The ways to make new elements of the shapes `ids`.
fn copies(ids: &[u32]) -> Vec<Way> {
    let copy = ("edit.copy", json!({ "ids": ids }));
    let paste = ("edit.paste", json!({ "x": 5.5, "y": 4.0 }));
    let weight = ("shape.format", json!({ "ids": ids, "weight": 5 }));
    let theme = ("theme.apply", json!({ "theme": "tidepool" }));
    vec![
        ("a copy", 0, vec![copy.clone(), paste.clone()]),
        ("a duplicate in a group", 0, vec![("shape.duplicate", json!({ "ids": ids, "dx": 3.0 })), ("shape.group", json!({ "ids": ids }))]),
        ("a copy on another page", 1, vec![copy.clone(), ("edit.paste", json!({ "x": 5.5, "y": 4.0, "page": 1 }))]),
        ("a cut and a paste", 0, vec![("edit.cut", json!({ "ids": ids })), paste.clone()]),
        ("another weight and a copy", 0, vec![weight, copy.clone(), paste.clone()]),
        ("a theme and a copy", 0, vec![theme.clone(), copy.clone(), paste.clone()]),
        ("a Quick Style and a copy", 0, vec![theme, ("shape.quick_style", json!({ "ids": ids, "row": 4, "column": 3 })), copy, paste]),
    ]
}

/// Each way to make new elements of `shapes`, whose styles say `says`: the file draws what the session draws, and so does the `.odg` made of a `.diacraft` file.
fn copied(says: [&str; 3], shapes: &str) {
    let drawing = drawing(says, shapes);
    for at in 0..7 {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &drawing);
        let ids = all_shapes(&mut s);
        let before = exported(&mut s, &dir, 0).len();
        let (what, page, steps) = copies(&ids).swap_remove(at);
        for (command, params) in steps {
            run(&mut s, command, params);
        }
        let what = format!("{what}, {says:?}");
        let shown = exported(&mut s, &dir, page);
        assert!(shown.len() + usize::from(page == 1 || what.starts_with("a cut")) > before, "{what}: the copies are on the page");
        run(&mut s, "file.save", json!({}));
        let mut again = open_bytes_in(&dir, "b.odg", &dir.read("a.odg"));
        assert_same(&shown, &exported(&mut again, &dir, page), &what);
        run(&mut s, "file.save_as", json!({ "path": dir.path("c.diacraft") }));
        let mut own = Session::isolated();
        run(&mut own, "file.open", json!({ "path": dir.path("c.diacraft") }));
        run(&mut own, "file.save_as", json!({ "path": dir.path("d.odg") }));
        let mut again = open_bytes_in(&dir, "e.odg", &dir.read("d.odg"));
        assert_same(&shown, &exported(&mut again, &dir, page), &format!("{what}, by way of a .diacraft file"));
    }
}

/// Copies the one group of the page of `line`, which has the arrowhead `Tip` under a common style that says 0.3 cm, pastes it and saves. → The attributes of the style that the pasted line names, and
/// what the save says of its check.
fn pasted_in_a_group(line: &str) -> (String, Value) {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing(LINES[0], &format!("<draw:g>{line}</draw:g>")));
    let group = all_shapes(&mut s);
    run(&mut s, "edit.copy", json!({ "ids": group }));
    run(&mut s, "edit.paste", json!({ "x": 5.0, "y": 2.0 }));
    drawn_again(&mut s, &dir, "the pasted group");
    let content = content_of(&dir.read("a.odg"));
    let name = content.split("draw:style-name=\"").last().unwrap().split('"').next().unwrap();
    let style = content.split(&format!("style:name=\"{name}\"")).nth(1).unwrap().split("</style:style>").next().unwrap().to_owned();
    // (The check after a save looks at the whole drawing. A save as a new file writes the pasted line again.)
    (style, run(&mut s, "file.save_as", json!({ "path": dir.path("new.odg") })))
}

#[test]
fn the_arrowhead_of_a_pasted_line_in_a_group_is_as_wide_as_the_common_style_says() {
    let (style, saved) = pasted_in_a_group(r#"<draw:line draw:style-name="gr1" svg:x1="9.5cm" svg:y1="15.8cm" svg:x2="11.3cm" svg:y2="16.3cm"/>"#);
    assert!(style.contains(r#"draw:marker-end="Tip""#) && style.contains(r#"draw:marker-end-width="0.3cm""#), "for other programs too: {style}");
    let differ = saved["checked"]["classes"].to_string();
    assert!(!differ.contains("line-ends"), "nothing is said of the line ends: {differ}");
}

#[test]
fn an_upright_line_pasted_with_its_group_starts_where_it_did() {
    pasted_in_a_group(r#"<draw:line draw:style-name="gr1" svg:x1="6.7cm" svg:x2="6.7cm" svg:y2="10.4cm"/>"#);
}

/// The Quick Style gives the line a weight, and no style says how wide the arrowhead is. The file with the style is opened again before the copy is made.
#[test]
fn the_arrowhead_of_a_copy_is_as_wide_as_a_quick_style_left_it() {
    let path = r#"<draw:path draw:style-name="gr1" svg:x="3cm" svg:y="3cm" svg:width="3.578cm" svg:height="3.248cm" svg:viewBox="0 0 3579 3249" svg:d="M0 395c1880-1100 1269 441 1469 495 528-13 536 221 623 523 920-524 1938-999 1275 1836"/>"#;
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing([r#"draw:marker-end="Tip""#, "", r#"svg:stroke-width="0cm""#], path));
    let ids = all_shapes(&mut s);
    run(&mut s, "theme.apply", json!({ "theme": "tidepool" }));
    run(&mut s, "shape.quick_style", json!({ "ids": ids, "row": 4, "column": 3 }));
    drawn_again(&mut s, &dir, "the line with its Quick Style");
    let mut s = open_bytes_in(&dir, "b.odg", &dir.read("a.odg"));
    let ids = all_shapes(&mut s);
    run(&mut s, "edit.copy", json!({ "ids": ids }));
    run(&mut s, "edit.paste", json!({ "x": 5.0, "y": 2.0 }));
    let shown = exported(&mut s, &dir, 0);
    let saved = run(&mut s, "file.save", json!({}));
    assert_eq!(saved["checked"]["classes"], json!([]), "the file holds what the drawing does");
    let mut again = open_bytes_in(&dir, "c.odg", &dir.read("b.odg"));
    assert_same(&shown, &exported(&mut again, &dir, 0), "the copy");
}

#[test]
fn the_line_ends_of_copies_are_drawn_again() {
    for says in LINES {
        copied(says, &lines());
    }
}

#[test]
fn the_fills_of_copies_are_drawn_again() {
    for says in FILLS {
        copied(says, &boxes());
    }
}

/// A copy that says a dashed stroke says its dash, also where no style of the file names one: other programs would draw it with the dash of the default style, or with none.
#[test]
fn the_dashes_of_copies_are_drawn_again_and_have_a_name() {
    for says in DASHES {
        copied(says, &lines());
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &drawing(says, &lines()));
        let ids = all_shapes(&mut s);
        run(&mut s, "edit.copy", json!({ "ids": ids }));
        run(&mut s, "edit.paste", json!({ "page": 1 }));
        let saved = run(&mut s, "file.save", json!({}));
        assert_eq!(saved["checked"]["classes"], json!([]), "{says:?}: the file holds what the drawing does");
        let content = content_of(&dir.read("a.odg"));
        let copies = content.split("<draw:page ").nth(2).unwrap();
        let mut dashed = 0;
        for name in copies.split("draw:style-name=\"").skip(1).map(|rest| rest.split('"').next().unwrap()) {
            let Some(style) = content.split(&format!("style:name=\"{name}\"")).nth(1) else { continue };
            let style = style.split("</style:style>").next().unwrap();
            dashed += usize::from(style.contains(r#"draw:stroke="dash""#));
            assert_eq!(style.contains(r#"draw:stroke="dash""#), style.contains("draw:stroke-dash="), "{says:?}: both or neither: {style}");
        }
        assert!(dashed > 0, "{says:?}: {content}");
    }
}

/// The dash that a common style names is written on the copy, which has no common style above it.
#[test]
fn a_copy_names_the_dash_the_gradient_and_the_hatch_of_the_common_style() {
    let dashed = [r#"draw:stroke="dash""#, r#"draw:stroke-dash="Dash""#, ""];
    for (says, shapes, wanted) in [
        (dashed, lines(), r#"draw:stroke-dash="Dash""#),
        (FILLS[1], boxes(), r#"draw:fill-gradient-name="Slope""#),
        (FILLS[3], boxes(), r#"draw:fill-gradient-name="Slope""#),
        (FILLS[8], boxes(), r#"draw:fill-hatch-name="Lines""#),
    ] {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &drawing(says, &shapes));
        let ids = all_shapes(&mut s);
        run(&mut s, "edit.copy", json!({ "ids": ids }));
        run(&mut s, "edit.paste", json!({ "page": 1 }));
        let saved = run(&mut s, "file.save", json!({}));
        let content = content_of(&dir.read("a.odg"));
        assert!(content.contains(wanted), "{says:?}: {content}");
        assert_eq!(saved["checked"]["classes"], json!([]), "{says:?}: the file holds what the drawing does");
    }
}

/// A copy of a shape with another program's hatch, saved and opened again: nothing says that another program changed it.
#[test]
fn a_copy_of_a_hatch_is_opened_again_with_no_word_of_another_program() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing(FILLS[8], &boxes()));
    let ids = all_shapes(&mut s);
    run(&mut s, "edit.copy", json!({ "ids": ids }));
    run(&mut s, "edit.paste", json!({ "page": 1 }));
    run(&mut s, "file.save", json!({}));
    let mut again = Session::isolated();
    let opened = run(&mut again, "file.open", json!({ "path": dir.path("a.odg") }));
    assert_eq!(opened["file"]["warnings"], json!([]), "{opened}");
}
