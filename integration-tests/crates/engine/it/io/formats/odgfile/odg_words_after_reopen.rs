//! **The words of an `.odg` stand where the session showed them once a new element of their shape, or words typed into one, are saved and opened again**:
//! the cells that place the words, and the picture of the page, are the same before the save and after the file is opened again.

use diacraft_engine::Session;
use serde_json::json;

use crate::support::odg_build::{DRAWING, Dir, Drawing, content_of, open_bytes_in, package};
use crate::{check_session, run};

/// The cells that place the words of a shape.
const CELLS: [&str; 6] = ["VerticalAlign", "TextDirection", "TopMargin", "BottomMargin", "LeftMargin", "RightMargin"];

/// Four paddings that are all different.
const PADDINGS: &str = r#"fo:padding-top="0.5cm" fo:padding-bottom="0.2cm" fo:padding-left="0.3cm" fo:padding-right="0.4cm""#;

/// The paragraph properties that run the words down.
const DOWN: &str = r#"<style:paragraph-properties style:writing-mode="tb-rl"/>"#;

/// A text box of 4 by 6 cm.
const BOX: &str = r#"<draw:frame draw:style-name="gr1" svg:width="4cm" svg:height="6cm" svg:x="3cm" svg:y="3cm"><draw:text-box><text:p>Neap flat</text:p></draw:text-box></draw:frame>"#;

const TOP: &str = r#"<style:graphic-properties draw:textarea-vertical-align="top"/>"#;

/// Where a style says that its words run down.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Mode {
    Paragraph,
    Graphic,
    Both,
}

/// A common graphic style `standard` that places words at `height`.
fn standard(height: &str) -> String {
    format!(
        r#"<style:style style:name="standard" style:family="graphic"><style:graphic-properties draw:textarea-vertical-align="{height}"/></style:style>"#
    )
}

/// A drawing of one page with `shape`, on the automatic style `gr1` whose attributes are `parent` and whose properties are `properties`.
fn drawing(common: &str, parent: &str, properties: &str, shape: &str) -> Drawing {
    let auto = format!(r#"<style:style style:name="gr1" style:family="graphic"{parent}>{properties}</style:style>"#);
    Drawing { auto, ..Drawing::new() }.common(common).page(shape)
}

/// The bytes of `drawing`, with no `office:version` and no `meta.xml` where `versioned` is not set.
fn bytes(drawing: &Drawing, versioned: bool) -> Vec<u8> {
    if versioned {
        return drawing.bytes();
    }
    let without = |part: String| part.replace(r#" office:version="1.3""#, "").into_bytes();
    package(DRAWING, vec![("content.xml".to_owned(), without(drawing.content_xml())), ("styles.xml".to_owned(), without(drawing.styles_xml()))])
}

/// A custom shape of 6 by 3 cm that holds `words`, or an empty paragraph.
fn custom(words: &str) -> String {
    let paragraph = if words.is_empty() { "<text:p/>".to_owned() } else { format!("<text:p>{words}</text:p>") };
    format!(
        r#"<draw:custom-shape draw:style-name="gr1" svg:width="6cm" svg:height="3cm" svg:x="3cm" svg:y="3cm">{paragraph}<draw:enhanced-geometry/></draw:custom-shape>"#
    )
}

fn ids(s: &Session) -> Vec<u32> {
    s.document().unwrap().pages.get(0).unwrap().shapes.iter().map(|shape| shape.id).collect()
}

/// What each shape of the page shows of its words: [`CELLS`], in the order of the shapes.
fn cells(s: &mut Session) -> Vec<Vec<f64>> {
    let shapes = ids(s);
    let mut of = |id: u32| CELLS.map(|cell| as_said(&run(s, "sheet.cell", json!({ "id": id, "cell": cell })))).to_vec();
    shapes.into_iter().map(&mut of).collect()
}

/// The number of the cell that `read` answers. A length is said in the unit of its cell, and a padding that the file names gives the cell another than the
/// root's: each length is in centimetres here.
fn as_said(read: &serde_json::Value) -> f64 {
    let number = read["value"].as_f64().unwrap_or(-1.0);
    match read["unit"].as_str() {
        Some("IN") => number * 2.54,
        _ => number,
    }
}

/// The box of each path of the page's picture, the letters' outlines among them: left, top, right and bottom in pixels.
fn places(dir: &Dir, s: &mut Session) -> Vec<[f64; 4]> {
    run(s, "file.export", json!({ "path": dir.path("page.svg") }));
    let svg = String::from_utf8(dir.read("page.svg")).unwrap();
    svg.split("<path d=\"").skip(1).filter_map(|rest| box_of(rest.split('"').next()?)).collect()
}

fn box_of(path: &str) -> Option<[f64; 4]> {
    let numbers: Vec<f64> = path.split(|c: char| c != '.' && c != '-' && !c.is_ascii_digit()).filter_map(|number| number.parse().ok()).collect();
    let mut points = numbers.as_chunks::<2>().0.iter();
    let [x, y] = *points.next()?;
    Some(points.fold([x, y, x, y], |[left, top, right, bottom], &[x, y]| [left.min(x), top.min(y), right.max(x), bottom.max(y)]))
}

fn near(now: &[impl AsRef<[f64]>], then: &[impl AsRef<[f64]>], by: f64) -> bool {
    let same = |now: &[f64], then: &[f64]| now.len() == then.len() && now.iter().zip(then).all(|(a, b)| (a - b).abs() <= by);
    now.len() == then.len() && now.iter().zip(then).all(|(now, then)| same(now.as_ref(), then.as_ref()))
}

/// Saves the drawing of `s` and opens it again: → what differs from what the session showed, in a few words, and the content the save wrote.
fn reopened(dir: &Dir, s: &mut Session) -> (Vec<String>, String) {
    let (cells_then, places_then) = (cells(s), places(dir, s));
    run(s, "file.save_as", json!({ "path": dir.path("b.odg") }));
    let content = content_of(&dir.read("b.odg"));
    let mut back = open_bytes_in(dir, "c.odg", &dir.read("b.odg"));
    check_session(&back).unwrap();
    let (cells_now, places_now) = (cells(&mut back), places(dir, &mut back));
    let mut differs = Vec::new();
    if !near(&cells_now, &cells_then, 1.0e-3) {
        differs.push(format!("{CELLS:?} are {cells_now:?}, they were {cells_then:?}"));
    }
    // A path of an `.odg` is written in whole hundredths of a millimetre.
    if !near(&places_now, &places_then, 0.5) {
        let moved = places_now.iter().zip(&places_then).find(|(now, then)| !near(&[**now], &[**then], 0.5));
        differs.push(format!("{} paths, {} before, the first that moved: {moved:?}", places_now.len(), places_then.len()));
    }
    if !differs.is_empty() {
        let automatic = content.split("<office:automatic-styles>").nth(1).and_then(|rest| rest.split("</office:automatic-styles>").next());
        differs.push(format!("the styles written: {}", automatic.unwrap_or_default()));
    }
    (differs, content)
}

fn paste(s: &mut Session) {
    let id = ids(s)[0];
    run(s, "edit.copy", json!({ "ids": [id] }));
    run(s, "edit.paste", json!({ "x": 5.0, "y": 2.0 }));
}

fn change_to_an_ellipse(s: &mut Session) {
    let id = ids(s)[0];
    run(s, "shape.change", json!({ "ids": [id], "stencil": "basic", "master": "ellipse" }));
}

/// The save between the edit and its undo takes the element of the file away, so the next save writes the shape as a new one.
fn delete_and_undo(s: &mut Session) {
    let id = ids(s)[0];
    run(s, "shape.delete", json!({ "ids": [id] }));
    run(s, "file.save", json!({}));
    run(s, "edit.undo", json!({}));
}

fn change_and_undo(s: &mut Session) {
    change_to_an_ellipse(s);
    run(s, "file.save", json!({}));
    run(s, "edit.undo", json!({}));
}

/// What is wrong after `edit` on the drawing of `bytes` once it is saved and opened again, each line with `name` before it.
fn wrong(name: &str, bytes: &[u8], edit: impl Fn(&mut Session)) -> Vec<String> {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", bytes);
    edit(&mut s);
    check_session(&s).unwrap();
    reopened(&dir, &mut s).0.into_iter().map(|said| format!("{name}: {said}")).collect()
}

#[test]
fn odg_words_at_the_top_of_a_shape_that_is_written_anew_stay_there() {
    let drawing = drawing(&standard("middle"), "", TOP, &custom("Neap flat"));
    let bytes = bytes(&drawing, false);
    let rows = [("pasted", paste as fn(&mut Session)), ("deleted and undone", delete_and_undo), ("changed and undone", change_and_undo)];
    let found: Vec<String> = rows.into_iter().flat_map(|(name, edit)| wrong(name, &bytes, edit)).collect();
    assert!(found.is_empty(), "{}", found.join("\n"));
}

#[test]
fn odg_words_at_the_top_of_a_pasted_shape_stay_there_under_every_standard_style() {
    let based = r#" style:parent-style-name="standard""#;
    let rows: [(&str, bool, String, &str); 7] = [
        ("middle", true, standard("middle"), ""),
        ("bottom", true, standard("bottom"), ""),
        ("bottom, no office:version", false, standard("bottom"), ""),
        ("no standard", true, String::new(), ""),
        ("no standard, no office:version", false, String::new(), ""),
        ("parent middle", true, standard("middle"), based),
        ("parent bottom", true, standard("bottom"), based),
    ];
    let found: Vec<String> = rows
        .into_iter()
        .flat_map(|(name, versioned, common, parent)| wrong(name, &bytes(&drawing(&common, parent, TOP, &custom("Neap flat")), versioned), paste))
        .collect();
    assert!(found.is_empty(), "{}", found.join("\n"));
}

#[test]
fn odg_words_typed_into_an_empty_shape_of_the_file_stand_where_the_session_showed_them() {
    let type_words = |s: &mut Session| {
        let id = ids(s)[0];
        run(s, "shape.set_text", json!({ "id": id, "text": "Neap flat" }));
    };
    let rows = [("own top, standard middle", TOP, "middle"), ("no own place, standard bottom", "", "bottom")];
    let found: Vec<String> =
        rows.into_iter().flat_map(|(name, own, height)| wrong(name, &drawing(&standard(height), "", own, &custom("")).bytes(), type_words)).collect();
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// The properties of a text box whose words run down, aligned across by `across` and placed along the columns by `along`, with the four paddings.
fn down(across: &str, along: &str, mode: Mode) -> String {
    let graphic = if mode == Mode::Paragraph { "" } else { r#"style:writing-mode="tb-rl""# };
    let paragraph = if mode == Mode::Graphic { "" } else { DOWN };
    format!(
        r#"<style:graphic-properties draw:textarea-horizontal-align="{across}" draw:textarea-vertical-align="{along}" {PADDINGS} draw:auto-grow-height="false" draw:auto-grow-width="false" {graphic}/>{paragraph}"#
    )
}

/// The number of a length in centimetres.
fn centimetres(length: &str) -> Option<f64> {
    let at = length.find(|c: char| c.is_ascii_alphabetic())?;
    let (number, unit) = length.split_at(at);
    let by = match unit {
        "cm" => 1.0,
        "mm" => 0.1,
        "in" => 2.54,
        "pt" => 2.54 / 72.0,
        _ => return None,
    };
    Some(number.parse::<f64>().ok()? * by)
}

/// The value of the attribute `name` in the start tags of `markup`.
fn said<'a>(markup: &'a str, name: &str) -> Option<&'a str> {
    markup.split_once(&format!(" {name}=\""))?.1.split('"').next()
}

/// What the automatic styles that the frames and custom shapes of `content` name say otherwise than the file, which aligned them by `across` and `along`.
fn turned_wrong(content: &str, across: &str, along: &str) -> Vec<String> {
    let shapes = content.split("<draw:frame ").skip(1).chain(content.split("<draw:custom-shape ").skip(1));
    let mut wrong = Vec::new();
    for name in shapes.filter_map(|shape| said(&format!(" {}", shape.split('>').next()?), "draw:style-name").map(str::to_owned)) {
        let style =
            content.split_once(&format!("style:name=\"{name}\"")).and_then(|(_, rest)| rest.split("</style:style>").next()).unwrap_or_default();
        for (attribute, file) in [("draw:textarea-horizontal-align", across), ("draw:textarea-vertical-align", along)] {
            if said(style, attribute) != Some(file) {
                wrong.push(format!("{name} says {attribute} {:?}, the file said {file:?}", said(style, attribute)));
            }
        }
        for (side, file) in [("top", 0.5), ("bottom", 0.2), ("left", 0.3), ("right", 0.4)] {
            let attribute = format!("fo:padding-{side}");
            let now = said(style, &attribute).and_then(centimetres);
            if now.is_none_or(|now| (now - file).abs() > 1.0e-3) {
                wrong.push(format!("{name} says {attribute} {now:?} cm, the file said {file}"));
            }
        }
    }
    wrong
}

#[test]
fn odg_words_that_run_down_keep_their_place_in_a_pasted_shape_and_in_a_changed_one() {
    let rows = [
        ("center", "justify", Mode::Paragraph),
        ("left", "justify", Mode::Paragraph),
        ("right", "justify", Mode::Paragraph),
        ("center", "justify", Mode::Graphic),
        ("center", "justify", Mode::Both),
        ("left", "top", Mode::Paragraph),
        ("right", "bottom", Mode::Paragraph),
        ("center", "middle", Mode::Paragraph),
    ];
    let mut found = Vec::new();
    for (across, along, mode) in rows {
        let bytes = drawing("", "", &down(across, along, mode), BOX).bytes();
        for (edit, done) in [("pasted", paste as fn(&mut Session)), ("changed", change_to_an_ellipse)] {
            let name = format!("{across} and {along}, mode of the {mode:?} properties, {edit}");
            let dir = Dir::new();
            let mut s = open_bytes_in(&dir, "a.odg", &bytes);
            done(&mut s);
            check_session(&s).unwrap();
            let (differs, content) = reopened(&dir, &mut s);
            found.extend(differs.into_iter().chain(turned_wrong(&content, across, along)).map(|said| format!("{name}: {said}")));
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

#[test]
fn odg_level_words_that_are_justified_stay_justified_in_a_pasted_shape() {
    let own = format!(
        r#"<style:graphic-properties draw:textarea-vertical-align="justify" {PADDINGS} draw:auto-grow-height="false" draw:auto-grow-width="false"/>"#
    );
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &drawing("", "", &own, BOX).bytes());
    paste(&mut s);
    let (differs, content) = reopened(&dir, &mut s);
    assert!(differs.is_empty(), "{}", differs.join("\n"));
    let said: Vec<&str> = content.split("draw:textarea-vertical-align=\"").skip(1).filter_map(|rest| rest.split('"').next()).collect();
    assert!(!said.is_empty() && said.iter().all(|word| *word == "justify"), "{content}");
    let shapes = content.split("<draw:frame ").skip(1).chain(content.split("<draw:custom-shape ").skip(1));
    let named: Vec<&str> = shapes.filter_map(|shape| shape.split("draw:style-name=\"").nth(1)?.split('"').next()).collect();
    let justified = |name: &&str| {
        content
            .split(&format!("style:name=\"{name}\""))
            .nth(1)
            .is_some_and(|style| style.split("</style:style>").next().unwrap_or_default().contains("justify"))
    };
    assert_eq!(named.len(), 2, "{content}");
    assert!(named.iter().all(justified), "{content}");
}
