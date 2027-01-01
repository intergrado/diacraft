//! **A table of an `.odg` taken apart.** Ungroup gives a rectangle for each cell, a cell whose four sides one solid line covers draws that line itself, and Undo brings the table back.

use diacraft_doc::{MemberMark, Shape, ShapeType, TableMark, TextPart};
use diacraft_engine::Session;
use serde_json::json;

use crate::io::formats::odgfile::odg_cross_fontname::{entry_text, with_entry};
use crate::io::formats::odgfile::odg_file::save;
use crate::run;
use crate::support::odg_build::{Dir, Drawing, content_of, open_bytes_in, part_bytes, rect};

const LINKS: &str = "xlink:type=\"simple\" xlink:show=\"embed\" xlink:actuate=\"onLoad\"";
const PREVIEW: &str = "Pictures/TablePreview1.svm";

/// The styles of the columns, rows and cells: columns of 3 cm, rows of 1 cm, and a cell style for each line a table can have round its cells.
fn styles() -> String {
    let cell = |name: &str, border: &str| {
        format!(
            "<style:style style:name=\"{name}\" style:family=\"table-cell\"><style:graphic-properties draw:fill=\"none\" fo:padding-left=\"0.1cm\" fo:padding-right=\"0.1cm\" fo:padding-top=\"0.05cm\" fo:padding-bottom=\"0.05cm\"/><style:paragraph-properties fo:border=\"{border}\"/></style:style>"
        )
    };
    let tracks = "<style:style style:name=\"col3\" style:family=\"table-column\"><style:table-column-properties style:column-width=\"3cm\"/></style:style><style:style style:name=\"row1\" style:family=\"table-row\"><style:table-row-properties style:row-height=\"1cm\"/></style:style>";
    format!(
        "{tracks}{}{}{}{}",
        cell("black", "1pt solid #000000"),
        cell("red", "2pt solid #FF0000"),
        cell("dash", "1pt dashed #aa00aa"),
        cell("none", "none")
    )
}

/// The frame `T` of a table of the rows `rows`, each cell its style and its word.
pub(super) fn frame(rows: &[&[(&str, &str)]]) -> String {
    let columns = rows.first().map_or(0, |row| row.len());
    let mut table = String::from("<table:table xmlns:table=\"urn:oasis:names:tc:opendocument:xmlns:table:1.0\">");
    table.push_str(&"<table:table-column table:style-name=\"col3\"/>".repeat(columns));
    for row in rows {
        table.push_str("<table:table-row table:style-name=\"row1\">");
        for (style, word) in *row {
            table.push_str(&format!("<table:table-cell table:style-name=\"{style}\"><text:p>{word}</text:p></table:table-cell>"));
        }
        table.push_str("</table:table-row>");
    }
    table.push_str("</table:table>");
    format!(
        "<draw:frame draw:style-name=\"gr1\" draw:layer=\"layout\" draw:name=\"T\" svg:width=\"{}cm\" svg:height=\"{}cm\" svg:x=\"2cm\" svg:y=\"9cm\">{table}<draw:image xlink:href=\"./{PREVIEW}\" {LINKS}/></draw:frame>",
        3 * columns,
        rows.len()
    )
}

/// A drawing of the rectangle `A` and `shapes`.
fn drawing(shapes: &str) -> Drawing {
    Drawing::new().common(&styles()).page(&format!("{}{shapes}", rect("A", (12.0, 3.0, 4.0, 2.0), "hello"))).file(PREVIEW, b"VCLMTF-preview")
}

/// Two rows of two cells, all with the line `style`.
pub(super) fn square(style: &'static str) -> String {
    frame(&[&[(style, "a1"), (style, "b1")], &[(style, "a2"), (style, "b2")]])
}

/// Opens the drawing of `shapes`. → the session and the `ID` of the table.
pub(super) fn open(dir: &Dir, shapes: &str) -> (Session, u32) {
    let s = open_bytes_in(dir, "t.odg", &drawing(shapes).bytes());
    let table = named(&s, "T").id;
    (s, table)
}

/// The shapes of the first page, members of groups too.
pub(super) fn every(s: &Session) -> Vec<Shape> {
    s.document().expect("a drawing").pages.get(0).expect("a page").shapes.walk().map(|(shape, _)| Shape::clone(shape)).collect()
}

pub(super) fn named(s: &Session, name: &str) -> Shape {
    every(s).into_iter().find(|shape| shape.name_u.as_deref() == Some(name)).expect("the shape")
}

pub(super) fn words(shape: &Shape) -> String {
    let parts = shape.text.iter().flat_map(|text| text.parts.iter());
    parts.filter_map(|part| if let TextPart::Chars(chars) = part { Some(chars.to_string()) } else { None }).collect::<String>().trim().to_owned()
}

/// The shape of the page whose words are `word`.
pub(super) fn saying(s: &Session, word: &str) -> Shape {
    every(s).into_iter().find(|shape| words(shape) == word).expect("a shape with the word")
}

fn number(shape: &Shape, cell: &str) -> Option<f64> {
    shape.sheet.cell(cell)?.value.as_ref()?.number()
}

/// The text of the cell `cell` of `shape`.
fn text_of(shape: &Shape, cell: &str) -> Option<String> {
    shape.sheet.cell(cell)?.value.as_ref().map(|value| value.text().to_owned())
}

/// Whether the shape draws a line of its own.
pub(super) fn has_line(shape: &Shape) -> bool {
    number(shape, "LinePattern").is_some_and(|pattern| pattern != 0.0)
}

/// The strokes a shape's `Geometry` draws, each a move and a line, as shares of its box.
pub(super) fn strokes(shape: &Shape) -> Vec<[(f64, f64); 2]> {
    let section = shape.sheet.sections.iter().find(|section| section.name.as_str() == "Geometry").expect("a path");
    let point = |row: &diacraft_doc::Row| {
        let at = |name: &str| row.cells.get(name).and_then(|cell| cell.value.as_ref()).and_then(diacraft_doc::Value::number).expect("a point");
        (at("X"), at("Y"))
    };
    let rows: Vec<_> = section.rows.iter().collect();
    rows.chunks(2).map(|pair| [point(pair[0]), point(pair[1])]).collect()
}

/// The members of the table of `s` that draw lines of a look, and the members that are cells.
pub(super) fn members(s: &Session, table: u32) -> (Vec<Shape>, Vec<Shape>) {
    let group = every(s).into_iter().find(|shape| shape.id == table).expect("the table");
    let marked = |shape: &Shape, lines: bool| {
        shape.ext.get().and_then(|data| MemberMark::of(&data.odf)).is_some_and(|mark| matches!(mark, MemberMark::Lines) == lines)
    };
    let of = |lines| group.children.iter().filter(|m| marked(m, lines)).map(|m| Shape::clone(m)).collect::<Vec<_>>();
    (of(true), of(false))
}

/// The shapes of the page that are no `A` and no group: what an Ungroup left of the table.
fn pieces(s: &Session) -> Vec<Shape> {
    every(s).into_iter().filter(|shape| shape.name_u.as_deref() != Some("A") && shape.kind != ShapeType::Group).collect()
}

/// How many tables the file holds.
pub(super) fn tables_in(bytes: &[u8]) -> usize {
    content_of(bytes).matches("<table:table ").count()
}

/// Saves the drawing as `name`. → what the save said.
pub(super) fn save_as(s: &mut Session, dir: &Dir, name: &str) -> serde_json::Value {
    run(s, "file.save_as", json!({ "path": dir.path(name) }))
}

pub(super) fn ungroup(s: &mut Session, id: u32) -> usize {
    let done = run(s, "shape.ungroup", json!({ "ids": [id] }));
    done["ids"].as_array().expect("the members").len()
}

#[test]
fn ungrouping_a_table_gives_each_cell_the_line_its_four_sides_share() {
    let dir = Dir::new();
    let (mut s, table) = open(&dir, &square("black"));
    let (lines, _) = members(&s, table);
    let pen = lines.first().expect("the lines of the table").clone();
    assert_eq!(ungroup(&mut s, table), 4, "the cells alone, for they draw every line");
    let left = pieces(&s);
    assert_eq!(left.len(), 4, "{left:?}");
    for cell in &left {
        assert_eq!(number(cell, "LinePattern"), Some(1.0), "{}", words(cell));
        assert_eq!(text_of(cell, "LineColor"), text_of(&pen, "LineColor"), "{}", words(cell));
        assert_eq!(number(cell, "LineWeight"), number(&pen, "LineWeight"), "{}", words(cell));
        assert!(!cell.ext.get().is_some_and(|data| MemberMark::of(&data.odf).is_some()), "no mark is left");
    }
    // A cell moved on keeps its line.
    let moved = saying(&s, "a1").id;
    run(&mut s, "shape.move", json!({ "ids": [moved], "dx": 3.0, "dy": 0.0 }));
    assert!(has_line(&saying(&s, "a1")));
}

#[test]
fn the_cells_of_an_ungrouped_table_keep_their_lines_in_the_file() {
    let dir = Dir::new();
    let (mut s, table) = open(&dir, &square("black"));
    ungroup(&mut s, table);
    save(&mut s);
    let bytes = dir.read("t.odg");
    assert_eq!(tables_in(&bytes), 0);
    assert_eq!(part_bytes(&bytes, PREVIEW), None, "the picture of the table goes with it");
    let again = open_bytes_in(&dir, "again.odg", &bytes);
    for word in ["a1", "b1", "a2", "b2"] {
        assert!(has_line(&saying(&again, word)), "{word}");
    }
}

#[test]
fn a_dashed_line_stays_a_shape_of_its_own_and_no_cell_takes_it() {
    let dir = Dir::new();
    let (mut s, table) = open(&dir, &square("dash"));
    let (lines, _) = members(&s, table);
    let before = strokes(&lines[0]);
    assert_eq!(ungroup(&mut s, table), 5);
    let left = pieces(&s);
    let (cells, rest): (Vec<Shape>, Vec<Shape>) = left.into_iter().partition(|shape| !words(shape).is_empty());
    assert_eq!((cells.len(), rest.len()), (4, 1));
    assert!(cells.iter().all(|cell| number(cell, "LinePattern") == Some(0.0)), "a dashed line is drawn once");
    assert_eq!(strokes(&rest[0]), before, "the lines are as they were");
}

#[test]
fn a_line_beside_a_cell_that_does_not_take_it_stays_in_the_lines() {
    let dir = Dir::new();
    let (mut s, table) = open(&dir, &frame(&[&[("black", "a1"), ("none", "b1")]]));
    assert_eq!(ungroup(&mut s, table), 3);
    assert!(has_line(&saying(&s, "a1")));
    assert!(!has_line(&saying(&s, "b1")), "three sides of this cell have no line");
    let lines = pieces(&s).into_iter().find(|shape| words(shape).is_empty()).expect("the line between the two cells");
    let [[start, end]] = strokes(&lines)[..] else { panic!("one stroke: {:?}", strokes(&lines)) };
    assert!((start.0 - 0.5).abs() < 1e-6 && (end.0 - 0.5).abs() < 1e-6, "between the two columns: {start:?} {end:?}");
}

#[test]
fn each_cell_takes_the_line_that_covers_all_its_sides_and_the_lines_keep_what_others_need() {
    let dir = Dir::new();
    // The wider red line wins the edge between the two cells, so the left cell has three black sides and one red.
    let (mut s, table) = open(&dir, &frame(&[&[("black", "a1"), ("red", "b1")]]));
    let (before, _) = members(&s, table);
    assert_eq!(before.len(), 2, "a shape for each look");
    ungroup(&mut s, table);
    let (a1, b1) = (saying(&s, "a1"), saying(&s, "b1"));
    assert!(!has_line(&a1), "the left cell takes no line");
    assert_eq!((number(&b1, "LinePattern"), text_of(&b1, "LineColor").as_deref()), (Some(1.0), Some("#FF0000")));
    let lines: Vec<Shape> = pieces(&s).into_iter().filter(|shape| words(shape).is_empty()).collect();
    let red = lines.iter().find(|shape| text_of(shape, "LineColor").as_deref() == Some("#FF0000")).expect("the red lines");
    let [[start, end]] = strokes(red)[..] else { panic!("the edge both cells share: {:?}", strokes(red)) };
    assert!((start.0 - 0.5).abs() < 1e-6 && (end.0 - 0.5).abs() < 1e-6, "{start:?} {end:?}");
    let black = lines.iter().find(|shape| text_of(shape, "LineColor").as_deref() == Some("#000000")).expect("the black lines");
    assert_eq!(strokes(black), strokes(&before.iter().find(|m| text_of(m, "LineColor").as_deref() == Some("#000000")).expect("black").clone()));
}

#[test]
fn a_cell_merged_over_two_columns_takes_the_line_round_it() {
    let dir = Dir::new();
    let merged = frame(&[&[("black", "a1"), ("black", "b1")], &[("black", "a2"), ("black", "b2")]]).replace(
        "<table:table-cell table:style-name=\"black\"><text:p>a1</text:p></table:table-cell><table:table-cell table:style-name=\"black\"><text:p>b1</text:p></table:table-cell>",
        "<table:table-cell table:style-name=\"black\" table:number-columns-spanned=\"2\"><text:p>top</text:p></table:table-cell><table:covered-table-cell/>",
    );
    let (mut s, table) = open(&dir, &merged);
    assert_eq!(ungroup(&mut s, table), 3, "three cells and no line");
    for word in ["top", "a2", "b2"] {
        assert!(has_line(&saying(&s, word)), "{word}");
    }
}

#[test]
fn ungroup_is_one_step_that_undo_and_redo_take_back_and_each_state_saves() {
    let dir = Dir::new();
    let (mut s, table) = open(&dir, &square("black"));
    let steps = s.history().map(|h| h.undo_len());
    ungroup(&mut s, table);
    assert_eq!(s.history().map(|h| h.undo_len()), steps.map(|n| n + 1), "one step");
    save(&mut s);
    assert_eq!(tables_in(&dir.read("t.odg")), 0);
    run(&mut s, "edit.undo", json!({}));
    assert!(named(&s, "T").ext.get().and_then(|data| TableMark::of(&data.odf)).is_some(), "the table is back");
    assert!(members(&s, table).1.iter().all(|cell| !has_line(cell)), "and its cells draw no line");
    save(&mut s);
    assert_eq!(tables_in(&dir.read("t.odg")), 1);
    run(&mut s, "edit.redo", json!({}));
    assert!(has_line(&saying(&s, "a1")));
    save(&mut s);
    let bytes = dir.read("t.odg");
    assert_eq!(tables_in(&bytes), 0);
    assert!(content_of(&bytes).contains("b2"));
}

#[test]
fn the_pieces_of_a_table_group_again_as_a_group_of_shapes() {
    let dir = Dir::new();
    let (mut s, table) = open(&dir, &square("black"));
    let done = run(&mut s, "shape.ungroup", json!({ "ids": [table] }));
    run(&mut s, "shape.group", json!({ "ids": done["ids"] }));
    save(&mut s);
    let bytes = dir.read("t.odg");
    let content = content_of(&bytes);
    let groups = content.matches("<draw:g ").count() + content.matches("<draw:g>").count();
    assert_eq!((tables_in(&bytes), groups), (0, 1), "{content}");
    assert!(content.contains("a1") && content.contains("b2"), "{content}");
}

#[test]
fn a_table_in_a_group_is_taken_apart_inside_that_group() {
    let dir = Dir::new();
    let bytes = drawing(&format!("<draw:g draw:name=\"G\">{}{}</draw:g>", rect("B", (12.0, 6.0, 4.0, 2.0), "beside"), square("black"))).bytes();
    let mut s = open_bytes_in(&dir, "t.odg", &bytes);
    let table = named(&s, "T").id;
    ungroup(&mut s, table);
    assert_eq!(named(&s, "G").children.len(), 5, "the shape beside it and four cells");
    assert!(has_line(&saying(&s, "a2")));
    save(&mut s);
    assert_eq!(tables_in(&dir.read("t.odg")), 0);
}

#[test]
fn a_connector_glued_to_lines_that_go_is_left_with_a_plain_end() {
    let dir = Dir::new();
    let (mut s, table) = open(&dir, &format!("{}{}", square("black"), rect("B", (12.0, 9.0, 4.0, 2.0), "there")));
    let [from, to] = ["A", "B"].map(|name| named(&s, name).id);
    let lines = members(&s, table).0.first().expect("the lines").id;
    run(&mut s, "connector.add", json!({ "from": { "id": from }, "to": { "id": to } }));
    save_as(&mut s, &dir, "t.vsdx");
    // No command glues to a member of a table, so the row is as another program may write it.
    let part = concat!("vi", "sio", "/pages/page1.xml");
    let vsdx = dir.read("t.vsdx");
    let changed = entry_text(&vsdx, part).replace(&format!("ToSheet=\"{to}\""), &format!("ToSheet=\"{lines}\""));
    std::fs::write(dir.path("w.vsdx"), with_entry(&vsdx, part, changed.as_bytes())).expect("written");
    let mut again = crate::blank_session();
    run(&mut again, "file.open", json!({ "path": dir.path("w.vsdx") }));
    let rows = |s: &Session| s.document().expect("a drawing").pages.get(0).expect("a page").connects.clone();
    assert!(rows(&again).iter().any(|row| row.to_sheet == lines), "the glue is read");
    ungroup(&mut again, table);
    let ids: Vec<u32> = every(&again).into_iter().map(|shape| shape.id).collect();
    assert!(!ids.contains(&lines), "the lines are left with nothing");
    let left = rows(&again);
    assert!(!left.is_empty() && left.iter().all(|row| ids.contains(&row.to_sheet)), "no row names a shape that is gone: {left:?}");
}

#[test]
fn the_ids_of_an_ungroup_name_the_pieces_that_are_left() {
    let dir = Dir::new();
    let (mut s, table) = open(&dir, &square("black"));
    let done = run(&mut s, "shape.ungroup", json!({ "ids": [table] }));
    let mut listed: Vec<u64> = done["ids"].as_array().expect("ids").iter().filter_map(serde_json::Value::as_u64).collect();
    let mut left: Vec<u64> = pieces(&s).iter().map(|shape| u64::from(shape.id)).collect();
    listed.sort_unstable();
    left.sort_unstable();
    assert_eq!(listed, left, "no line that is gone is named");
}
