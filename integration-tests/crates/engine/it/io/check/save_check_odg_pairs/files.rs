//! The files that the pairs of edits start from: each has a box and a line. The box is a group in some.

use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::run;
use crate::support::native_common::{Dir, opened, pinned};
use crate::support::odg_build::{Drawing, rect_on};

/// What the common style above the shapes says of the fill.
pub(super) const SOLID: &str = r##"draw:fill="solid" draw:fill-color="#729fcf""##;
pub(super) const NO_FILL: &str = r##"draw:fill="none" draw:fill-color="#729fcf""##;
pub(super) const HATCH: &str = r##"draw:fill="hatch" draw:fill-color="#729fcf" draw:fill-hatch-name="Lines" draw:fill-hatch-solid="true""##;
pub(super) const GRADIENT: &str = r##"draw:fill="gradient" draw:fill-color="#729fcf" draw:fill-gradient-name="Dawn""##;
pub(super) const PICTURE: &str = r##"draw:fill="bitmap" draw:fill-color="#729fcf" draw:fill-image-name="Tile""##;

pub(super) const THEME: Command = ("theme.apply", r#"{"theme": "tidepool"}"#);

/// The dash that a shape's own style or the common one says, with no cap.
const DASHED: &str = r#"draw:stroke="dash" draw:stroke-dash="Dashes" svg:stroke-width="0.05cm""#;

const LINE: &str = r##"draw:stroke="solid" svg:stroke-width="0cm" svg:stroke-color="#3465a4""##;

/// The shade of the picture.
const TILE_SHADE: u8 = 90;

/// The fills, the marker and the dash that the styles name.
const NAMED: &str = concat!(
    r##"<draw:gradient draw:name="Dawn" draw:style="linear" draw:start-color="#ff0000" draw:end-color="#0000ff" draw:start-intensity="100%" draw:end-intensity="100%" draw:angle="0" draw:border="0%"/>"##,
    r##"<draw:hatch draw:name="Lines" draw:style="single" draw:color="#3465a4" draw:distance="0.2cm" draw:rotation="450"/>"##,
    r#"<draw:fill-image draw:name="Tile" xlink:href="Pictures/tile.png" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/>"#,
    r#"<draw:marker draw:name="Arrow" svg:viewBox="0 0 20 30" svg:d="M10 0l-10 30h20z"/>"#,
    r#"<draw:stroke-dash draw:name="Dashes" draw:style="rect" draw:dots1="1" draw:dots1-length="0.2cm" draw:distance="0.2cm"/>"#
);

/// The paragraph properties by which the words of a box run from top to bottom.
const DOWN: &str = r#"<style:paragraph-properties style:writing-mode="tb-rl"/>"#;

/// A file, and the ids of its box and its line.
pub(super) struct Start {
    pub(super) bytes: Vec<u8>,
    pub(super) the_box: u64,
    pub(super) the_line: u64,
}

/// A command and its parameters as the text of a JSON object.
type Command = (&'static str, &'static str);

fn style(name: &str, parent: &str, properties: &str) -> String {
    let parent = if parent.is_empty() { String::new() } else { format!(r#" style:parent-style-name="{parent}""#) };
    format!(r#"<style:style style:name="{name}" style:family="graphic"{parent}><style:graphic-properties {properties}/></style:style>"#)
}

/// A drawing as another program writes it: a box and a line whose looks stand in `common`, the box's style after `of_the_box` and the line's after `of_the_line`.
fn composed(common: &str, of_the_box: &str, of_the_line: &str) -> Start {
    composed_of(common, (of_the_box, of_the_line), ("", ""), &the_rect(""), 2)
}

/// The box, holding `words`.
fn the_rect(words: &str) -> String {
    rect_on("gr1", "Box", (2.0, 2.0, 4.0, 2.0), words)
}

/// [`composed`] with `the_box` as the markup of the box, whose shapes take the numbers before `the_line`. The shapes' own styles say `own`, and the box's holds `of_words`, the properties of its words.
fn composed_of(common: &str, (of_the_box, of_the_line): (&str, &str), (own, of_words): (&str, &str), the_box: &str, the_line: u64) -> Start {
    let mut drawing = Drawing::new().common(&format!("{NAMED}{common}")).file("Pictures/tile.png", &crate::io::across::across::png(TILE_SHADE));
    drawing.auto = [
        style("gr1", of_the_box, &format!(r#"draw:textarea-vertical-align="middle" {own}"#))
            .replace("</style:style>", &format!("{of_words}</style:style>")),
        style("gr2", of_the_line, &format!(r##"svg:stroke-color="#000000" {own}"##)),
        crate::support::odg_build::P1.to_owned(),
    ]
    .concat();
    let line = r#"<draw:line draw:style-name="gr2" draw:layer="layout" draw:name="Line" svg:x1="2cm" svg:y1="8cm" svg:x2="8cm" svg:y2="8cm"/>"#;
    let bytes = drawing.page(&format!("{the_box}{line}")).bytes();
    Start { bytes, the_box: 1, the_line }
}

/// The common styles of a file whose shapes fill as `fill` says.
fn common(fill: &str) -> String {
    let standard = style("standard", "", &format!("{fill} {LINE}"));
    standard + &style("arrowed", "standard", r#"draw:marker-end="Arrow" draw:marker-end-width="0.2cm""#)
}

/// [`foreign`] with words in its box that run from top to bottom.
pub(super) fn words_down() -> Start {
    let common = style("standard", "", &format!("{SOLID} {LINE}"));
    composed_of(&common, ("standard", "standard"), ("", DOWN), &the_rect("Down"), 2)
}

/// A file of another program whose shapes take their look from a common style that fills as `fill` says.
pub(super) fn foreign(fill: &str) -> Start {
    composed(&common(fill), "standard", "arrowed")
}

/// A file of another program whose box is a group of two boxes, with these attributes.
pub(super) fn foreign_group(attributes: &str) -> Start {
    let member = |y: f64| rect_on("gr1", "", (2.0, y, 4.0, 1.0), "");
    composed_of(&common(SOLID), ("standard", "arrowed"), ("", ""), &format!("<draw:g{attributes}>{}{}</draw:g>", member(2.0), member(4.0)), 4)
}

/// The file with its box made a group with another one.
pub(super) fn with_a_group(start: Start) -> Start {
    let dir = Dir::new();
    let mut session = opened(&dir.write("a.odg", &start.bytes));
    let page = session.document().unwrap().pages.get(0).unwrap().id;
    let of = |answer: &Json| answer["ids"][0].as_u64().or_else(|| answer["id"].as_u64()).unwrap_or_else(|| panic!("no ID in {answer}"));
    let other = of(&run(&mut session, "shape.duplicate", json!({ "ids": [start.the_box], "page": page, "dx": 0.0, "dy": -2.0 })));
    let the_box = of(&run(&mut session, "shape.group", json!({ "ids": [start.the_box, other], "page": page })));
    let bytes = saved(&mut session);
    let session = opened(&dir.write("a.odg", &bytes));
    let shapes = &session.document().unwrap().pages.get(0).unwrap().shapes;
    assert!(shapes.iter().any(|shape| u64::from(shape.id) == the_box && !shape.children.is_empty()), "the file keeps the group's number");
    Start { bytes, the_box, ..start }
}

/// A file of another program whose shapes have a fill, a line and a line end two styles above their own.
pub(super) fn two_styles_above() -> Start {
    let common = [
        style("standard", "", &format!(r#"{SOLID} {LINE} draw:marker-end="Arrow" draw:marker-end-width="0.2cm""#)),
        style("near", "standard", r#"draw:shadow="hidden""#),
    ];
    composed(&common.concat(), "near", "near")
}

/// A file of another program whose shapes say in their own styles the hidden shadow that the common style above them says as well.
pub(super) fn a_shadow_said_twice() -> Start {
    let hidden = r##"draw:shadow="hidden" draw:shadow-color="#808080" draw:shadow-offset-x="0.2cm" draw:shadow-offset-y="0.2cm""##;
    let common = style("standard", "", &format!("{SOLID} {LINE} {hidden}"));
    composed_of(&common, ("standard", "standard"), (hidden, ""), &the_rect(""), 2)
}

/// A file of another program whose shapes have a dash and no cap, said by their own styles or by the common one above them.
pub(super) fn dashed(by_their_own: bool) -> Start {
    let (own, above) = if by_their_own { (DASHED, LINE) } else { ("", DASHED) };
    composed_of(&style("standard", "", &format!("{SOLID} {above}")), ("standard", "standard"), (own, ""), &the_rect(""), 2)
}

/// A file of an older version of DiaCraft, which names no cap: the box takes its dash from its master.
pub(super) fn with_a_dashed_master() -> Start {
    Start { bytes: crate::io::formats::odgfile::odg_unnamed_cap::of_an_older_version(), the_box: 1, the_line: 3 }
}

/// The same file with a theme that draws the line of that master whole.
pub(super) fn with_a_master_dashed_before() -> Start {
    after(with_a_dashed_master(), &[("theme.apply", r#"{"theme": "fernwood", "variant": 1}"#)])
}

/// A file of DiaCraft's own, made by `first` in a new drawing, with a box and a line.
pub(super) fn own(first: &[Command]) -> Start {
    let mut session = pinned();
    for (command, params) in first {
        run(&mut session, command, serde_json::from_str(params).unwrap());
    }
    a_box_and_a_line(&mut session, 1)
}

pub(super) fn with_a_theme(start: Start) -> Start {
    after(start, &[THEME])
}

/// The file with a theme, whose styles its box and its line take.
pub(super) fn with_quick_styles(start: Start) -> Start {
    after(start, &[THEME, ("shape.quick_style", r#"{"ids": [1, 2], "row": 3, "column": 2}"#)])
}

/// A file of another program whose shapes are deleted, and a box of DiaCraft's own dropped there and a line drawn.
pub(super) fn with_a_master_dropped() -> Start {
    let start = foreign(SOLID);
    let dir = Dir::new();
    let mut session = opened(&dir.write("a.odg", &start.bytes));
    run(&mut session, "shape.delete", json!({ "ids": [start.the_box, start.the_line] }));
    a_box_and_a_line(&mut session, 0)
}

fn after(start: Start, commands: &[Command]) -> Start {
    let dir = Dir::new();
    let mut session = opened(&dir.write("a.odg", &start.bytes));
    for (command, params) in commands {
        run(&mut session, command, serde_json::from_str(params).unwrap());
    }
    Start { bytes: saved(&mut session), ..start }
}

fn a_box_and_a_line(session: &mut Session, page: u64) -> Start {
    run(session, "shape.drop", json!({ "master": "rectangle", "page": page, "x": 2, "y": 8 }));
    run(session, "shape.draw", json!({ "page": page, "tool": "line", "points": [[1, 4], [5, 4]] }));
    let ids: Vec<u64> = session.document().unwrap().pages.get(0).unwrap().shapes.iter().map(|shape| u64::from(shape.id)).collect();
    let [the_box, the_line] = ids[..] else { panic!("a box and a line: {ids:?}") };
    Start { bytes: saved(session), the_box, the_line }
}

/// The drawing of the session as a new `.odg` file.
fn saved(session: &mut Session) -> Vec<u8> {
    let dir = Dir::new();
    let path = dir.path("b.odg");
    let saved: Json = run(session, "file.save_as", json!({ "path": path }));
    assert_eq!(saved["checked"]["classes"], json!([]), "the first file");
    std::fs::read(path).unwrap()
}
