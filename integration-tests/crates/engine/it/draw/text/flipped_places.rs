//! Where the labels of flipped shapes from a `.drawio` and an `.odg` file stand on the page: where the reader put them before the block of a flipped shape was mirrored whole, at every side, and
//! the words drawn at the same places after a save in another format and an open. The numbers are those of the reader as it was, in inches about the middle of the shape on the page.

use diacraft_doc::{Document, Shape};
use diacraft_engine::Session;
use diacraft_engine::draw::{shape_corners, text_block_place};
use diacraft_testkit::mxfile::{ROOT_CELLS, mxfile};
use kurbo::Point;
use serde_json::json;

use crate::run;
use crate::support::native_common::{Dir, opened};
use crate::support::odg_build::Drawing;

const FLIPS: [&str; 4] = ["", "flipH=1;", "flipV=1;", "flipH=1;flipV=1;"];

/// draw.io's styles whose labels the reader places at a side by a pin of the block, each with the shape's turns.
const STYLES: [&str; 7] = [
    "align=left;",
    "align=right;",
    "labelPosition=left;align=right;",
    "labelPosition=right;align=left;",
    "swimlane;align=left;",
    "shape=cube;align=left;",
    "shape=mxgraph.arrows2.arrow;dy=0.6;dx=40;notch=15;labelPosition=right;align=left;",
];

const TURNS: [&str; 2] = ["", "rotation=30;"];

const NO_WRAP: &str = r#"<style:default-style style:family="graphic"><style:graphic-properties fo:wrap-option="no-wrap"/></style:default-style><style:style style:name="standard" style:family="graphic"/>"#;

/// The mirrors of a custom shape's geometry.
const MIRRORS: [&str; 4] =
    ["", r#"draw:mirror-horizontal="true""#, r#"draw:mirror-vertical="true""#, r#"draw:mirror-horizontal="true" draw:mirror-vertical="true""#];

/// Each style of an `.odg` with its graphic and paragraph properties: words at the left and at the right of a line, and words that run down held to the top and to the foot.
const ODG_STYLES: [(&str, &str, &str); 4] = [
    ("l", r#"draw:textarea-horizontal-align="left""#, ""),
    ("r", r#"draw:textarea-horizontal-align="right""#, ""),
    ("t", r#"fo:wrap-option="wrap" draw:textarea-vertical-align="top""#, r#"style:writing-mode="tb-rl""#),
    ("b", r#"fo:wrap-option="wrap" draw:textarea-vertical-align="bottom""#, r#"style:writing-mode="tb-rl""#),
];

/// The blocks of the labels of [`drawio_drawing`], for each style and turn with each flip.
const DRAWIO: [Area; 56] = [
    [-0.6000, -0.4000, 0.6000, 0.4000],
    [-0.6000, -0.4000, 0.6000, 0.4000],
    [-0.6000, -0.4000, 0.6000, 0.4000],
    [-0.6000, -0.4000, 0.6000, 0.4000],
    [-0.7196, -0.6464, 0.7196, 0.6464],
    [-0.7196, -0.6464, 0.7196, 0.6464],
    [-0.7196, -0.6464, 0.7196, 0.6464],
    [-0.7196, -0.6464, 0.7196, 0.6464],
    [-0.6000, -0.4000, 0.6000, 0.4000],
    [-0.6000, -0.4000, 0.6000, 0.4000],
    [-0.6000, -0.4000, 0.6000, 0.4000],
    [-0.6000, -0.4000, 0.6000, 0.4000],
    [-0.7196, -0.6464, 0.7196, 0.6464],
    [-0.7196, -0.6464, 0.7196, 0.6464],
    [-0.7196, -0.6464, 0.7196, 0.6464],
    [-0.7196, -0.6464, 0.7196, 0.6464],
    [-1.8000, -0.4000, -0.6000, 0.4000],
    [-1.8000, -0.4000, -0.6000, 0.4000],
    [-1.8000, -0.4000, -0.6000, 0.4000],
    [-1.8000, -0.4000, -0.6000, 0.4000],
    [-1.7588, -0.0464, -0.3196, 1.2464],
    [-1.7588, -0.0464, -0.3196, 1.2464],
    [-1.7588, -0.0464, -0.3196, 1.2464],
    [-1.7588, -0.0464, -0.3196, 1.2464],
    [0.6000, -0.4000, 1.8000, 0.4000],
    [0.6000, -0.4000, 1.8000, 0.4000],
    [0.6000, -0.4000, 1.8000, 0.4000],
    [0.6000, -0.4000, 1.8000, 0.4000],
    [0.3196, -1.2464, 1.7588, 0.0464],
    [0.3196, -1.2464, 1.7588, 0.0464],
    [0.3196, -1.2464, 1.7588, 0.0464],
    [0.3196, -1.2464, 1.7588, 0.0464],
    [-0.6000, 0.1700, 0.6000, 0.4000],
    [-0.6000, 0.1700, 0.6000, 0.4000],
    [-0.6000, -0.4000, 0.6000, -0.1700],
    [-0.6000, -0.4000, 0.6000, -0.1700],
    [-0.4346, -0.1528, 0.7196, 0.6464],
    [-0.4346, -0.1528, 0.7196, 0.6464],
    [-0.7196, -0.6464, 0.4346, 0.1528],
    [-0.7196, -0.6464, 0.4346, 0.1528],
    [-0.6000, -0.4000, 0.6000, 0.4000],
    [-0.6000, -0.4000, 0.6000, 0.4000],
    [-0.6000, -0.4000, 0.6000, 0.4000],
    [-0.6000, -0.4000, 0.6000, 0.4000],
    [-0.7196, -0.6464, 0.7196, 0.6464],
    [-0.7196, -0.6464, 0.7196, 0.6464],
    [-0.7196, -0.6464, 0.7196, 0.6464],
    [-0.7196, -0.6464, 0.7196, 0.6464],
    [0.6000, -0.1575, 1.8000, 0.1575],
    [0.6000, -0.1575, 1.8000, 0.1575],
    [0.6000, -0.1575, 1.8000, 0.1575],
    [0.6000, -0.1575, 1.8000, 0.1575],
    [0.4409, -1.0364, 1.6376, -0.1636],
    [0.4409, -1.0364, 1.6376, -0.1636],
    [0.4409, -1.0364, 1.6376, -0.1636],
    [0.4409, -1.0364, 1.6376, -0.1636],
];

/// The blocks of the labels of [`odg_drawing`], for each style with each mirror.
const ODG: [Area; 16] = [
    [-0.7874, -0.3937, -0.5454, 0.3937],
    [-0.7874, -0.3937, -0.5454, 0.3937],
    [0.5454, -0.3937, 0.7874, 0.3937],
    [0.5454, -0.3937, 0.7874, 0.3937],
    [0.5454, -0.3937, 0.7874, 0.3937],
    [0.5454, -0.3937, 0.7874, 0.3937],
    [-0.7874, -0.3937, -0.5454, 0.3937],
    [-0.7874, -0.3937, -0.5454, 0.3937],
    [-0.7874, 0.1517, 0.7874, 0.3937],
    [-0.7874, 0.1517, 0.7874, 0.3937],
    [-0.7874, -0.3937, 0.7874, -0.1517],
    [-0.7874, -0.3937, 0.7874, -0.1517],
    [-0.7874, -0.3937, 0.7874, -0.1517],
    [-0.7874, -0.3937, 0.7874, -0.1517],
    [-0.7874, 0.1517, 0.7874, 0.3937],
    [-0.7874, 0.1517, 0.7874, 0.3937],
];

/// The box of a label about the middle of its shape: the least `x` and `y` of its block's corners, then the greatest.
type Area = [f64; 4];

/// A shape of 120 by 80 px for each style, turn and flip, in that order, a column to each flip.
fn drawio_drawing() -> String {
    let mut cells = String::new();
    let mut at = 0;
    for style in STYLES {
        for turn in TURNS {
            for flip in FLIPS {
                let (x, y) = (100 + 260 * (at % 4), 100 + 220 * (at / 4));
                cells.push_str(&format!(
                    "<mxCell id=\"c{at}\" value=\"Ab\" style=\"{style}{turn}{flip}html=1;fontFamily=DejaVu Sans;\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"{x}\" y=\"{y}\" width=\"120\" height=\"80\" as=\"geometry\"/></mxCell>"
                ));
                at += 1;
            }
        }
    }
    mxfile(&[format!(
        "<diagram id=\"p\" name=\"Page-1\"><mxGraphModel page=\"1\" pageScale=\"1\" pageWidth=\"1400\" pageHeight=\"3200\"><root>{ROOT_CELLS}{cells}</root></mxGraphModel></diagram>"
    )])
}

/// A custom rectangle of 4 by 2 cm for each style and mirror, in that order, a column to each mirror.
fn odg_drawing() -> Drawing {
    let styles: String = ODG_STYLES
        .iter()
        .map(|(name, graphic, paragraph)| {
            format!(
                r#"<style:style style:name="{name}" style:family="graphic" style:parent-style-name="standard"><style:graphic-properties draw:auto-grow-height="false" draw:auto-grow-width="false" {graphic}/><style:paragraph-properties {paragraph}/></style:style>"#
            )
        })
        .collect();
    let mut shapes = String::new();
    for (row, (name, ..)) in ODG_STYLES.iter().enumerate() {
        for (column, mirror) in MIRRORS.iter().enumerate() {
            let (x, y) = (1 + 5 * column, 2 + 4 * row);
            shapes.push_str(&format!(
                r#"<draw:custom-shape draw:style-name="{name}" svg:x="{x}cm" svg:y="{y}cm" svg:width="4cm" svg:height="2cm"><text:p>Ab</text:p><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 Z N" {mirror}/></draw:custom-shape>"#
            ));
        }
    }
    Drawing { auto: styles, ..Drawing::new() }.common(NO_WRAP).page(&shapes)
}

fn opened_drawio(dir: &Dir) -> Session {
    opened(&dir.write("flipped.drawio", drawio_drawing().as_bytes()))
}

fn opened_odg(dir: &Dir) -> Session {
    opened(&dir.write("flipped.odg", &odg_drawing().bytes()))
}

/// The `ID`s of the shapes of the first page that have words, members with them, in the order of the page.
fn with_words(doc: &Document) -> Vec<u32> {
    fn walk<'a>(shapes: impl Iterator<Item = &'a std::sync::Arc<Shape>>, out: &mut Vec<u32>) {
        for shape in shapes {
            if shape.text.is_some() {
                out.push(shape.id);
            }
            walk(shape.children.iter(), out);
        }
    }
    let mut ids = Vec::new();
    walk(doc.first_foreground_page().expect("a page").shapes.iter(), &mut ids);
    ids
}

/// The middle of shape `id` on the page.
fn middle_of(doc: &Document, page: u32, id: u32) -> (f64, f64) {
    shape_corners(doc, page, id).expect("a box").iter().fold((0.0, 0.0), |(x, y), corner| (x + corner.0 / 4.0, y + corner.1 / 4.0))
}

/// The box round `points` about `middle`.
fn area_of(middle: (f64, f64), points: impl Iterator<Item = (f64, f64)>) -> Area {
    points.fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |area, (x, y)| {
        let (x, y) = (x - middle.0, y - middle.1);
        [area[0].min(x), area[1].min(y), area[2].max(x), area[3].max(y)]
    })
}

/// The box of the block of each shape with words.
fn blocks(doc: &Document) -> Vec<Area> {
    let page = doc.first_foreground_page().expect("a page").id;
    let block = |id| area_of(middle_of(doc, page, id), text_block_place(doc, page, id).expect("a block").corners.into_iter());
    with_words(doc).into_iter().map(block).collect()
}

/// The middle of each shape with words and the box of the words about it, where the renderer draws their lines.
fn words(doc: &Document) -> Vec<((f64, f64), Area)> {
    let page = doc.first_foreground_page().expect("a page").id;
    let mut renderer = crate::support::untimed::renderer();
    with_words(doc)
        .into_iter()
        .map(|id| {
            let text = renderer.shape_text(doc, page, id).expect("its words");
            let middle = middle_of(doc, page, id);
            let corners = text.laid.lines.iter().flat_map(|line| {
                // A column of words that run down holds its right and left edges as its top and bottom, and how far down it starts and runs.
                let (left, right, low, high) = if line.vertical {
                    (line.bottom, line.top, text.size.1 - line.x - line.width, text.size.1 - line.x)
                } else {
                    (line.x, line.x + line.width, line.bottom, line.top)
                };
                [(left, low), (right, low), (right, high), (left, high)].map(|(x, y)| {
                    let at = text.to_paper * Point::new(x, y);
                    (at.x, at.y)
                })
            });
            (middle, area_of(middle, corners))
        })
        .collect()
}

/// Compares the blocks of the labels of `s` with `want`, and prints every box where they differ, to the ten thousandth of an inch.
#[track_caller]
fn assert_places(s: &Session, want: &[Area]) {
    let got = blocks(s.document().expect("a drawing"));
    let near = |(a, b): (&Area, &Area)| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 2e-4);
    let off: Vec<usize> = (0..got.len().max(want.len())).filter(|&at| !got.get(at).zip(want.get(at)).is_some_and(near)).collect();
    let table: String = got.iter().map(|a| format!("    [{:.4}, {:.4}, {:.4}, {:.4}],\n", a[0], a[1], a[2], a[3])).collect();
    assert!(off.is_empty(), "{} labels read, {} expected, off at {off:?}:\n{table}", got.len(), want.len());
}

/// Saves the drawing of `s` in each format, opens each file, and asks for the words of every label where they were drawn.
#[track_caller]
fn assert_kept_in_every_format(dir: &Dir, s: &mut Session) {
    let was = words(s.document().expect("a drawing"));
    let mut lost = Vec::new();
    for name in ["kept.vsdx", "kept.odg", "kept.drawio", "kept.diacraft"] {
        run(s, "file.save_as", json!({ "path": dir.path(name) }));
        let again = opened(&dir.path(name));
        let now = words(again.document().expect("a drawing"));
        for (at, (middle, area)) in was.iter().enumerate() {
            let theirs = now.iter().find(|(other, _)| (other.0 - middle.0).hypot(other.1 - middle.1) < 0.01).map(|(_, theirs)| *theirs);
            // A line that draw.io sets is a point shorter than one of an `.odg`: two hundredths of an inch take that and no flip, which moves words by a fifth of one or more.
            if !theirs.is_some_and(|theirs| area.iter().zip(&theirs).all(|(a, b)| (a - b).abs() < 0.02)) {
                lost.push((name, at, *area, theirs));
            }
        }
    }
    assert!(lost.is_empty(), "words not where they were: {lost:?}");
}

#[test]
fn the_labels_of_a_flipped_drawio_drawing_stand_where_they_did() {
    crate::share_the_bundled_faces();
    let dir = Dir::new();
    assert_places(&opened_drawio(&dir), &DRAWIO);
}

#[test]
fn the_labels_of_a_flipped_odg_drawing_stand_where_they_did() {
    crate::share_the_bundled_faces();
    let dir = Dir::new();
    assert_places(&opened_odg(&dir), &ODG);
}

#[test]
fn the_labels_of_a_flipped_drawio_drawing_stay_in_every_format() {
    crate::share_the_bundled_faces();
    let dir = Dir::new();
    let mut s = opened_drawio(&dir);
    assert_kept_in_every_format(&dir, &mut s);
}

#[test]
fn the_labels_of_a_flipped_odg_drawing_stay_in_every_format() {
    crate::share_the_bundled_faces();
    let dir = Dir::new();
    let mut s = opened_odg(&dir);
    assert_kept_in_every_format(&dir, &mut s);
}
