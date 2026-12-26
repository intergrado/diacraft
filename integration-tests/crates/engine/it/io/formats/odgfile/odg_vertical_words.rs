//! Words that run from top to bottom in a file, through the engine: where the columns stand in the picture of the page,
//! and what a save writes. The cells that the file reads as are tested in the reader.

use diacraft_doc::Shape;
use diacraft_engine::Session;
use serde_json::json;

use crate::io::clipboard::external_paste::pixels;
use crate::support::odg_build::{Dir, Drawing, content_of, open_drawing};
use crate::{check_session, run};

/// Pixels to the centimetre of the pictures: 127 pixels to the inch.
const PX: f64 = 50.0;

/// How far the letters of Liberation Sans 12 pt that hang below the line reach under it, in cm: each word of these tests has one.
const BELOW: f64 = 0.088;

/// How far below the other shapes of these tests the stand, in cm: words that hang over the top of the shape stay on the page.
const LOWER: f64 = 3.0;

/// The paddings of the style.
const PADDINGS: &str = r#"fo:padding-top="0.5cm" fo:padding-bottom="0.2cm" fo:padding-left="0.3cm" fo:padding-right="0.4cm""#;

/// The paragraph properties that turn the words.
const DOWN: &str = r#"style:writing-mode="tb-rl""#;

/// The text style, and paragraph styles that stand the words in the middle and at the end of a line.
const TEXT_STYLES: &str = r#"<style:style style:name="T" style:family="text"><style:text-properties fo:font-family="'Liberation Sans'" fo:font-size="12pt"/></style:style><style:style style:name="C" style:family="paragraph"><style:paragraph-properties fo:text-align="center"/></style:style><style:style style:name="E" style:family="paragraph"><style:paragraph-properties fo:text-align="end"/></style:style>"#;

/// The paddings of V105, whose sums differ.
const UNEVEN: &str = r#"fo:padding-top="0.5cm" fo:padding-bottom="0.3cm" fo:padding-left="0.1cm" fo:padding-right="0.2cm""#;

/// One column of words in a picture, in cm from the left and the top of the shape at 2 cm from the page's.
#[derive(Debug)]
struct Column {
    left: f64,
    right: f64,
    top: f64,
    bottom: f64,
}

impl Column {
    /// Where the letters' line stands, for letters that lie on their side turned a quarter clockwise.
    fn line(&self) -> f64 {
        self.left + BELOW
    }

    /// The same for letters that are turned again by a half circle.
    fn line_turned(&self) -> f64 {
        self.right - BELOW
    }
}

/// The `graphic-properties` of the `S`, with `more` beside them.
fn graphic(more: &str) -> String {
    format!(
        r#"draw:stroke="none" draw:fill="none" fo:wrap-option="wrap" {PADDINGS} draw:auto-grow-height="false" draw:auto-grow-width="false" {more}"#
    )
}

/// The two alignments of the shape's own style, "" for none.
fn aligned(vertical: &str, horizontal: &str) -> String {
    let said = |name: &str, value: &str| if value.is_empty() { String::new() } else { format!(r#"{name}="{value}""#) };
    format!("{} {}", said("draw:textarea-vertical-align", vertical), said("draw:textarea-horizontal-align", horizontal))
}

/// An automatic graphic style `S` with its graphic and paragraph properties and `parent` (an attribute or nothing).
fn style(parent: &str, graphic: &str, paragraph: &str) -> String {
    format!(
        r#"<style:style style:name="S" style:family="graphic"{parent}><style:graphic-properties {graphic}/><style:paragraph-properties {paragraph}/></style:style>"#
    )
}

/// `lines` as paragraphs of the text style `T`, each in the paragraph style `p_style` (empty: none).
fn paragraphs(lines: &[&str], p_style: &str) -> String {
    let named = if p_style.is_empty() { String::new() } else { format!(r#" text:style-name="{p_style}""#) };
    lines.iter().map(|line| format!(r#"<text:p{named}><text:span text:style-name="T">{line}</text:span></text:p>"#)).collect()
}

/// A custom rectangle of `size` cm at 2 cm from the top and left, with `more` among its attributes and `geometry` among its geometry's.
fn custom(size: (u32, u32), more: &str, geometry: &str, body: &str) -> String {
    let (width, height) = size;
    format!(
        r#"<draw:custom-shape draw:style-name="S" svg:x="2cm" svg:y="2cm" svg:width="{width}cm" svg:height="{height}cm" {more}>{body}<draw:enhanced-geometry svg:viewBox="0 0 21600 21600" {geometry} draw:type="rectangle" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 0 0 Z N"/></draw:custom-shape>"#
    )
}

/// The words of V100.
fn two_lines(p_style: &str) -> String {
    paragraphs(&["Alpha beta", "gamma"], p_style)
}

/// A drawing of one page with `shape`, whose style is `s`, in a file whose default graphic style says nothing.
fn drawing(s: &str, shape: &str) -> Drawing {
    Drawing { auto: format!("{s}{TEXT_STYLES}"), ..Drawing::new() }.common(r#"<style:default-style style:family="graphic"/>"#).page(shape)
}

/// The shape under the first row: the alignments of the shape's own style at the top and the right.
fn first_row() -> Drawing {
    drawing(&style("", &graphic(&aligned("top", "right")), DOWN), &custom((4, 6), "", "", &two_lines("")))
}

fn shapes(s: &Session) -> Vec<Shape> {
    s.document().unwrap().pages.get(0).unwrap().shapes.iter().map(|shape| Shape::clone(shape)).collect()
}

fn first(s: &Session) -> Shape {
    shapes(s).into_iter().next().expect("a shape")
}

/// The value of the shape's own cell `name`, 0 for none, in centimetres for lengths (`cm`).
fn value(shape: &Shape, name: &str) -> f64 {
    shape.sheet.cell(name).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap_or(0.0)
}

/// The formula of the shape's own cell `name`, "-" for no cell.
fn formula(shape: &Shape, name: &str) -> String {
    shape.sheet.cell(name).map_or_else(|| "-".to_owned(), |c| c.formula.text().unwrap_or("value").to_owned())
}

/// What the shape says of its words that run down: the direction, the alignment, the margins and the three cells, the lengths in cm to the thousandth.
fn said(shape: &Shape) -> String {
    let cm = |name: &str| (value(shape, name) * 2540.0).round() / 1000.0;
    let margins = ["TopMargin", "BottomMargin", "LeftMargin", "RightMargin"].map(cm);
    let along = ["TxtHeight", "TxtPinY", "TxtLocPinY"].map(|name| format!("{} {}", formula(shape, name), cm(name)));
    format!("TextDirection {} VerticalAlign {} margins {margins:?} {along:?}", value(shape, "TextDirection"), value(shape, "VerticalAlign"))
}

/// The columns of dark pixels of the first page's picture, from the right.
fn columns(dir: &Dir, s: &mut Session) -> Vec<Column> {
    run(s, "file.export", json!({ "path": dir.path("page.png"), "dpi": 127 }));
    let (width, height, pixels) = pixels(&dir.read("page.png"));
    let dark = |x: u32, y: u32| {
        let p = pixels[(y * width + x) as usize];
        p[3] > 128 && u32::from(p[0]) + u32::from(p[1]) + u32::from(p[2]) < 384
    };
    // The ink of each column of pixels: its first and last row.
    let inked: Vec<Option<(u32, u32)>> = (0..width)
        .map(|x| {
            let rows: Vec<u32> = (0..height).filter(|y| dark(x, *y)).collect();
            rows.first().copied().zip(rows.last().copied())
        })
        .collect();
    let mut found: Vec<(u32, u32, u32, u32)> = Vec::new();
    for (x, ink) in inked.iter().enumerate() {
        let Some((top, bottom)) = *ink else { continue };
        let x = x as u32;
        match found.last_mut() {
            // Two columns of letters stand apart by an empty column of pixels, and the letters of one column leave none.
            Some(last) if x <= last.1 + 1 => *last = (last.0, x, last.2.min(top), last.3.max(bottom)),
            _ => found.push((x, x, top, bottom)),
        }
    }
    let from = |px: u32| f64::from(px) / PX - 2.0;
    found
        .iter()
        .rev()
        .map(|&(left, right, top, bottom)| Column { left: from(left), right: from(right + 1), top: from(top), bottom: from(bottom + 1) })
        .collect()
}

/// Whether `actual` is within `low` below and `high` above `expected`.
#[track_caller]
fn within(actual: f64, expected: f64, low: f64, high: f64, what: &str) {
    assert!(actual >= expected - low && actual <= expected + high, "{what}: {actual:.3}, not {expected} (-{low}, +{high})");
}

/// The first column's line and start against the spec's. DiaCraft's columns stand up to 0.15 cm further right than LibreOffice's, as its level lines stand
/// higher, and up to 0.1 cm further left where they stand at the left side: its lines are 0.42 cm apart at 12 pt, level and down, and LibreOffice's 0.48.
/// Its starts differ by up to 0.12 cm where the block stands in the middle or at the bottom (the space that adds).
#[track_caller]
fn placed(columns: &[Column], line: f64, start: f64, what: &str) {
    let column = columns.first().unwrap_or_else(|| panic!("{what}: nothing is drawn"));
    within(column.line(), line, 0.1, 0.17, &format!("{what}: the line of the first column"));
    within(column.top, start, 0.15, 0.06, &format!("{what}: the start of the first column"));
}

#[test]
fn odg_vertical_words_stand_in_columns_from_the_right_beside_their_turned_paddings() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing(&style("", &graphic(""), DOWN), &custom((4, 6), "", "", &two_lines(""))));
    assert!(!s.is_dirty());
    let read = first(&s);
    assert_eq!(value(&read, "TextDirection"), 1.0);
    let found = columns(&dir, &mut s);
    assert_eq!(found.len(), 2, "{found:?}");
    placed(&found, 3.1, 0.3, "V101");
    within(found[1].line(), 2.6, 0.05, 0.17, "The line of the second column");
    within(found[1].top, 0.3, 0.05, 0.06, "The start of the second column");
    within(found[0].bottom - found[0].top, 2.0, 0.06, 0.06, "How long `Alpha beta` is");
}

#[test]
fn odg_vertical_words_stand_where_the_alignments_of_the_shapes_own_style_say() {
    // Vertical and horizontal alignment, the line of the first column from the left and its start from the top.
    let rows = [
        ("top", "right", 3.1, 0.3),
        ("top", "center", 1.9, 0.3),
        ("top", "left", 0.8, 0.3),
        ("middle", "right", 3.1, 1.9),
        ("bottom", "justify", 0.8, 3.6),
        ("justify", "center", 1.9, 0.3),
    ];
    for (vertical, horizontal, line, start) in rows {
        let dir = Dir::new();
        let s_style = style("", &graphic(&aligned(vertical, horizontal)), DOWN);
        let mut s = open_drawing(&dir, &drawing(&s_style, &custom((4, 6), "", "", &two_lines(""))));
        let read = first(&s);
        if vertical != "justify" {
            within(value(&read, "TxtHeight") * 2.54, 2.84, 0.02, 0.02, &format!("{vertical}/{horizontal}: TxtHeight"));
        }
        placed(&columns(&dir, &mut s), line, start, &format!("V102 {vertical}/{horizontal}"));
    }
}

#[test]
fn odg_vertical_words_of_paragraphs_stand_along_their_columns_as_the_text_align_says() {
    for (p_style, vertical, first_start, second_start) in [("C", "", 1.9, 2.2), ("E", "", 3.6, 4.2), ("C", "top", 0.3, 0.6)] {
        let dir = Dir::new();
        let s_style = style("", &graphic(&aligned(vertical, "right")), DOWN);
        let mut s = open_drawing(&dir, &drawing(&s_style, &custom((4, 6), "", "", &two_lines(p_style))));
        let found = columns(&dir, &mut s);
        assert_eq!(found.len(), 2, "{p_style} {vertical}: {found:?}");
        placed(&found, 3.1, first_start, &format!("V102 {p_style} {vertical}"));
        within(found[1].top, second_start, 0.15, 0.1, &format!("V102 {p_style} {vertical}: the second column"));
    }
}

#[test]
fn odg_vertical_words_stand_where_the_inherited_alignments_say() {
    let base = r#"<style:style style:name="Base" style:family="graphic"><style:graphic-properties draw:textarea-vertical-align="bottom" draw:textarea-horizontal-align="left"/></style:style>"#;
    for (own, line, start) in [("", 0.8, 3.6), ("center", 1.9, 3.6)] {
        let dir = Dir::new();
        let s_style = style(r#" style:parent-style-name="Base""#, &graphic(&aligned("", own)), DOWN);
        let shape = custom((4, 6), "", "", &two_lines(""));
        let mut s = open_drawing(&dir, &drawing(&s_style, &shape).common(base));
        placed(&columns(&dir, &mut s), line, start, &format!("V103 {own}"));
    }
}

/// The shape of `element` and `size`, one paragraph of `words`, with `flags` in place of the wrap and grow attributes.
fn opened(dir: &Dir, size: (u32, u32), paddings: &str, flags: &str, words: &str, text_box: bool) -> Session {
    let s_style = style("", &format!(r#"draw:stroke="none" draw:fill="none" {paddings} {flags}"#), DOWN);
    let body = paragraphs(&[words], "");
    let shape = if text_box {
        let (width, height) = size;
        format!(
            r#"<draw:frame draw:style-name="S" svg:x="2cm" svg:y="2cm" svg:width="{width}cm" svg:height="{height}cm"><draw:text-box>{body}</draw:text-box></draw:frame>"#
        )
    } else {
        custom(size, "", "", &body)
    };
    open_drawing(dir, &drawing(&s_style, &shape.replace(r#"svg:y="2cm""#, r#"svg:y="5cm""#)))
}

#[test]
fn odg_vertical_words_break_into_columns_or_run_on_in_one() {
    let words = "Alpha beta gamma delta epsilon";
    let off = r#"draw:auto-grow-height="false" draw:auto-grow-width="false" draw:textarea-horizontal-align="right""#;
    let wrap = format!(r#"fo:wrap-option="wrap" {off}"#);
    let no_wrap = format!(r#"fo:wrap-option="no-wrap" {off}"#);
    let top = |flags: &str| format!(r#"{flags} draw:textarea-vertical-align="top""#);
    let bottom = |flags: &str| format!(r#"{flags} draw:textarea-vertical-align="bottom""#);
    let grows_high =
        r#"fo:wrap-option="wrap" draw:auto-grow-height="true" draw:textarea-horizontal-align="right" draw:textarea-vertical-align="top""#.to_owned();
    // The flags, whether a text box, how many columns and where the first starts.
    let rows: [(String, bool, usize, f64); 7] = [
        (wrap.clone(), false, 3, 0.3),
        (top(&wrap), false, 3, 0.3),
        (no_wrap.clone(), false, 1, -1.1),
        (top(&no_wrap), false, 1, 0.3),
        (bottom(&no_wrap), false, 1, -2.5),
        (top(&wrap), true, 3, 0.3),
        (grows_high, true, 1, 0.3),
    ];
    for (flags, text_box, count, start) in rows {
        let dir = Dir::new();
        let mut s = opened(&dir, (3, 4), PADDINGS, &flags, words, text_box);
        let found = columns(&dir, &mut s);
        assert_eq!(found.len(), count, "{flags} {text_box}: {found:?}");
        within(found[0].top - LOWER, start, 0.15, 0.08, &format!("V104 {flags} {text_box}: the start"));
    }
}

#[test]
fn odg_vertical_words_of_uneven_paddings_are_measured_with_the_margins_at_their_ends() {
    // The place along the columns, the wrap, the height of the block and where the words start.
    let rows = [("middle", "no-wrap", 2.44, 0.9), ("top", "no-wrap", 2.44, 0.1), ("", "no-wrap", 4.0, 0.1), ("bottom", "wrap", 2.44, 1.8)];
    for (vertical, wrap, height, start) in rows {
        let dir = Dir::new();
        let flags = format!(r#"fo:wrap-option="{wrap}" {}"#, aligned(vertical, "right"));
        let mut s = opened(&dir, (3, 4), UNEVEN, &flags, "Alpha beta", false);
        within(value(&first(&s), "TxtHeight") * 2.54, height, 0.02, 0.02, &format!("V105 {vertical} {wrap}: TxtHeight"));
        let found = columns(&dir, &mut s);
        within(found[0].top - LOWER, start, 0.15, 0.06, &format!("V105 {vertical} {wrap}: the start"));
    }
}

#[test]
fn odg_vertical_words_of_a_scaled_drawing_stand_where_those_of_a_drawing_at_full_size_do() {
    let dir = Dir::new();
    let items = r#"<config:config-item-set config:name="ooo:configuration-settings"><config:config-item config:name="ScaleNumerator" config:type="int">1</config:config-item><config:config-item config:name="ScaleDenominator" config:type="int">10</config:config-item></config:config-item-set>"#;
    let settings = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><office:document-settings xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:config="urn:oasis:names:tc:opendocument:xmlns:config:1.0" office:version="1.3"><office:settings>{items}</office:settings></office:document-settings>"#
    );
    let flags = format!(r#"fo:wrap-option="no-wrap" {}"#, aligned("middle", "right"));
    let s_style = style("", &format!(r#"draw:stroke="none" draw:fill="none" {UNEVEN} {flags}"#), DOWN);
    let shape = custom((3, 4), "", "", &paragraphs(&["Alpha beta"], ""));
    let mut s = open_drawing(&dir, &drawing(&s_style, &shape).file("settings.xml", settings.as_bytes()));
    within(value(&first(&s), "TxtHeight") * 2.54, 24.4, 0.2, 0.2, "TxtHeight of the scaled drawing");
    let found = columns(&dir, &mut s);
    within(found[0].top, 0.9, 0.15, 0.06, "V105 scaled: the start");
}

#[test]
fn odg_vertical_words_stand_in_the_text_area_and_turn_with_a_mirrored_shape() {
    let area = r#"draw:text-areas="5400 5400 16200 21600""#;
    let low = r#"draw:text-areas="5400 0 16200 16200""#;
    for (geometry, vertical, horizontal, line, start) in [(area, "top", "right", 2.1, 1.8), (low, "bottom", "left", 1.8, 2.1)] {
        let dir = Dir::new();
        let s_style = style("", &graphic(&aligned(vertical, horizontal)), DOWN);
        let mut s = open_drawing(&dir, &drawing(&s_style, &custom((4, 6), "", geometry, &two_lines(""))));
        placed(&columns(&dir, &mut s), line, start, &format!("V106 {geometry}"));
    }
    let s_style = style("", &graphic(&aligned("top", "right")), DOWN);
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing(&s_style, &custom((4, 6), "", r#"draw:mirror-horizontal="true""#, &two_lines(""))));
    placed(&columns(&dir, &mut s), 3.1, 0.3, "V106 mirrored across");
    // Mirrored up and down, the block is turned by a half circle: the first column is at the left and the words run up.
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing(&s_style, &custom((4, 6), "", r#"draw:mirror-vertical="true""#, &two_lines(""))));
    let found = columns(&dir, &mut s);
    assert_eq!(found.len(), 2, "{found:?}");
    let leftmost = found.last().expect("two columns");
    within(leftmost.line_turned(), 0.9, 0.17, 0.05, "V106 mirrored up: the line of the first column");
    within(leftmost.bottom, 5.7, 0.06, 0.15, "V106 mirrored up: the words run up from");
}

/// The first shape's cell `name` set to `formula`.
fn set(s: &mut Session, name: &str, formula: &str) {
    let id = first(s).id;
    run(s, "sheet.set_cells", json!({ "id": id, "writes": [{ "cell": name, "formula": formula }] }));
}

/// The drawing saved as `name` and that file opened.
fn saved(dir: &Dir, s: &mut Session, name: &str) -> (Vec<u8>, Session) {
    let path = dir.path(name);
    run(s, "file.save_as", json!({ "path": path }));
    let mut t = Session::isolated();
    run(&mut t, "file.open", json!({ "path": path }));
    check_session(&t).unwrap();
    (dir.read(name), t)
}

/// The paddings of the file's style, as they stand in the content.
fn paddings_as_read(content: &str) -> bool {
    [r#"fo:padding-top="0.5cm""#, r#"fo:padding-bottom="0.2cm""#, r#"fo:padding-left="0.3cm""#, r#"fo:padding-right="0.4cm""#]
        .iter()
        .all(|a| content.contains(a))
}

#[test]
fn odg_vertical_words_saved_with_no_edit_are_the_bytes_of_the_file() {
    let dir = Dir::new();
    let drawing = first_row();
    let mut s = open_drawing(&dir, &drawing);
    let before = dir.read("a.odg");
    let read = said(&first(&s));
    run(&mut s, "file.save", json!({}));
    assert_eq!(dir.read("a.odg"), before);
    let (bytes, t) = saved(&dir, &mut s, "b.odg");
    assert_eq!(content_of(&bytes), content_of(&before));
    let content = content_of(&bytes);
    assert!(!content.contains("TxtHeight") && !content.contains("TextDirection"), "no cell of the text block is DiaCraft's data: {content}");
    assert_eq!(said(&first(&t)), read);
}

#[test]
fn odg_vertical_words_save_an_alignment_as_the_attribute_across() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &first_row());
    set(&mut s, "VerticalAlign", "2");
    let (bytes, mut t) = saved(&dir, &mut s, "b.odg");
    let content = content_of(&bytes);
    assert!(content.contains(r#"draw:textarea-horizontal-align="left""#), "{content}");
    assert!(!content.contains(r#"draw:textarea-horizontal-align="right""#), "{content}");
    assert!(content.contains(r#"draw:textarea-vertical-align="top""#), "{content}");
    assert!(paddings_as_read(&content), "{content}");
    assert_eq!(value(&first(&t), "VerticalAlign"), 2.0);
    placed(&columns(&dir, &mut t), 0.8, 0.3, "V107 aligned at the left");
}

#[test]
fn odg_vertical_words_save_a_margin_as_the_padding_that_stands_at_its_side() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &first_row());
    set(&mut s, "TopMargin", "1 cm");
    let (bytes, t) = saved(&dir, &mut s, "b.odg");
    let content = content_of(&bytes);
    assert!(content.contains(r#"fo:padding-left="1cm""#), "{content}");
    for kept in [r#"fo:padding-top="0.5cm""#, r#"fo:padding-bottom="0.2cm""#, r#"fo:padding-right="0.4cm""#] {
        assert!(content.contains(kept), "{kept}: {content}");
    }
    within(value(&first(&t), "TopMargin") * 2.54, 1.0, 0.001, 0.001, "TopMargin");
}

#[test]
fn odg_vertical_words_that_a_person_turns_level_keep_the_attributes_of_the_file() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &first_row());
    let read = first(&s);
    set(&mut s, "TextDirection", "0");
    let (bytes, mut t) = saved(&dir, &mut s, "b.odg");
    let content = content_of(&bytes);
    assert!(paddings_as_read(&content), "{content}");
    assert!(content.contains(r#"draw:textarea-horizontal-align="right""#) && content.contains(r#"draw:textarea-vertical-align="top""#), "{content}");
    let level = first(&t);
    assert_eq!(value(&level, "TextDirection"), 0.0);
    for name in ["TopMargin", "BottomMargin", "LeftMargin", "RightMargin", "VerticalAlign"] {
        assert!((value(&level, name) - value(&read, name)).abs() < 1e-9, "{name}");
    }
    // What the file's markup says decides how a margin is written, and not the cell.
    set(&mut t, "TopMargin", "1 cm");
    let (bytes, _) = saved(&dir, &mut t, "c.odg");
    assert!(content_of(&bytes).contains(r#"fo:padding-left="1cm""#), "{}", content_of(&bytes));
}

#[test]
fn odg_vertical_words_keep_their_attributes_when_the_shape_gets_a_style_of_its_own() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &first_row());
    let read = said(&first(&s));
    let id = first(&s).id;
    run(
        &mut s,
        "sheet.set_cells",
        json!({ "id": id, "writes": [{ "cell": "FillForegnd", "formula": "RGB(255,200,0)" }, { "cell": "FillPattern", "formula": "1" }] }),
    );
    let (bytes, t) = saved(&dir, &mut s, "b.odg");
    let content = content_of(&bytes);
    assert!(paddings_as_read(&content), "{content}");
    assert!(content.contains(r#"draw:textarea-horizontal-align="right""#), "{content}");
    assert_eq!(said(&first(&t)), read);
}

#[test]
fn odg_vertical_words_of_a_copy_and_of_a_saved_drawing_of_diacraft_read_as_the_file() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &first_row());
    let read = said(&first(&s));
    let id = first(&s).id;
    run(&mut s, "shape.duplicate", json!({ "ids": [id] }));
    let (_, t) = saved(&dir, &mut s, "b.odg");
    let both = shapes(&t);
    assert_eq!(both.len(), 2);
    for shape in &both {
        assert_eq!(said(shape), read);
    }
    // A drawing saved as DiaCraft's own file and then as an `.odg` is written from the drawing alone.
    let other = Dir::new();
    let (_, mut own) = saved(&dir, &mut open_drawing(&other, &first_row()), "c.diacraft");
    let (bytes, mut back) = saved(&dir, &mut own, "d.odg");
    assert_eq!(said(&first(&back)), read, "{}", content_of(&bytes));
    placed(&columns(&dir, &mut back), 3.1, 0.3, "V107 written from the drawing alone");
}

/// The style `standard` stands the columns of a shape that names no style, too. A copy whose columns a person put at the right side says so.
#[test]
fn odg_vertical_words_of_a_copy_keep_their_columns_over_the_style_standard() {
    let dir = Dir::new();
    let standard = r#"<style:style style:name="standard" style:family="graphic"><style:graphic-properties draw:textarea-vertical-align="middle"/></style:style>"#;
    let mut s = open_drawing(&dir, &drawing(&style("", &graphic(""), DOWN), &custom((4, 6), "", "", &two_lines(""))).common(standard));
    let id = first(&s).id;
    assert_eq!(value(&first(&s), "VerticalAlign"), 1.0);
    set(&mut s, "VerticalAlign", "0");
    run(&mut s, "shape.duplicate", json!({ "ids": [id] }));
    let (bytes, t) = saved(&dir, &mut s, "b.odg");
    let columns: Vec<f64> = shapes(&t).iter().map(|shape| value(shape, "VerticalAlign")).collect();
    assert_eq!(columns, [0.0, 0.0], "{}", content_of(&bytes));
}

#[test]
fn odg_vertical_words_of_a_file_saved_as_vsdx_keep_their_cells() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &first_row());
    let read = first(&s);
    let (_, t) = saved(&dir, &mut s, "b.vsdx");
    let back = first(&t);
    assert_eq!(value(&back, "TextDirection"), 1.0);
    within(value(&back, "TopMargin") * 2.54, 0.3, 0.001, 0.001, "TopMargin");
    assert_eq!(formula(&back, "TxtHeight"), formula(&read, "TxtHeight"));
    within(value(&back, "TxtHeight") * 2.54, 2.84, 0.02, 0.02, "TxtHeight");
}

#[test]
fn odg_vertical_words_typed_anew_are_as_long_as_they_are_and_leave_no_height_in_the_file() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &first_row());
    let before = value(&first(&s), "TxtHeight");
    let id = first(&s).id;
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "Alpha beta gamma delta\ngamma" }));
    let longer = value(&first(&s), "TxtHeight");
    assert!(longer > before + 0.1, "{before} and {longer}");
    let (bytes, t) = saved(&dir, &mut s, "b.odg");
    assert!(!content_of(&bytes).contains("TxtHeight"), "{}", content_of(&bytes));
    assert!((value(&first(&t), "TxtHeight") - longer).abs() < 1e-6);
}
