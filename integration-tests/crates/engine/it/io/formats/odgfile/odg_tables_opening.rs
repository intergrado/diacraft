//! **The rows of a table of an `.odg` as it opens**: each takes what its words need and the frame's height is shared over them (vectors), and opening is still
//! no edit.
//!
//! Letters are Liberation Sans of 10 points, whose line is 3.94 mm, and paddings 1 mm: a cell of one line needs 5.95 mm, of three 13.83 mm, of four 17.77 mm, of six 25.65 mm. Heights are in
//! hundredths of a millimetre.

use diacraft_doc::{MemberMark, Shape, Value as SheetValue};
use diacraft_engine::Session;
use diacraft_engine::draw::shape_corners;
use serde_json::json;

use crate::support::odg_build::{Dir, Drawing, content_of, open_bytes_in, rect};
use crate::{run, share_the_bundled_faces};

const STYLES: &str = "<style:default-style style:family=\"graphic\"><style:text-properties fo:font-family=\"'Liberation Sans'\" fo:font-size=\"10pt\"/></style:default-style>\
<style:style style:name=\"c2\" style:family=\"table-column\"><style:table-column-properties style:column-width=\"2cm\"/></style:style>\
<style:style style:name=\"c4\" style:family=\"table-column\"><style:table-column-properties style:column-width=\"4cm\"/></style:style>\
<style:style style:name=\"r1\" style:family=\"table-row\"><style:table-row-properties style:row-height=\"1cm\"/></style:style>\
<style:style style:name=\"r2\" style:family=\"table-row\"><style:table-row-properties style:row-height=\"2cm\"/></style:style>\
<style:style style:name=\"half\" style:family=\"table-row\"><style:table-row-properties style:row-height=\"0.5cm\"/></style:style>\
<style:style style:name=\"low\" style:family=\"table-row\"><style:table-row-properties style:row-height=\"0.2cm\"/></style:style>\
<style:style style:name=\"cell\" style:family=\"table-cell\"><style:graphic-properties draw:fill=\"none\" fo:padding-left=\"0.1cm\" fo:padding-right=\"0.1cm\" fo:padding-top=\"0.1cm\" fo:padding-bottom=\"0.1cm\"/><style:text-properties fo:font-size=\"10pt\"/></style:style>";

const COVERED: &str = "<table:covered-table-cell/>";

/// A cell of `lines` lines of words, without a paragraph for none, over `rows` rows.
pub(super) fn spanning(lines: usize, rows: u32) -> String {
    let words = (0..lines).map(|at| ["a", "b", "c", "d", "e", "f"].get(at).copied().unwrap_or("g")).collect::<Vec<_>>().join("<text:line-break/>");
    let paragraph = if lines == 0 { String::new() } else { format!("<text:p>{words}</text:p>") };
    let span = if rows > 1 { format!(" table:number-rows-spanned=\"{rows}\"") } else { String::new() };
    format!("<table:table-cell table:style-name=\"cell\"{span}>{paragraph}</table:table-cell>")
}

pub(super) fn cell(lines: usize) -> String {
    spanning(lines, 1)
}

/// A table of `columns` columns of `width` cm each, whose rows are `rows`, each a row style and the markup of its cells, in the frame `T` of `height` mm at (2, 9) cm.
pub(super) fn frame(columns: u32, width: u32, rows: &[(&str, String)], height: u32) -> String {
    let column: String = (0..columns).map(|_| format!("<table:table-column table:style-name=\"c{width}\"/>")).collect();
    let rows: String = rows.iter().map(|(style, cells)| format!("<table:table-row table:style-name=\"{style}\">{cells}</table:table-row>")).collect();
    let table = format!("<table:table xmlns:table=\"urn:oasis:names:tc:opendocument:xmlns:table:1.0\">{column}{rows}</table:table>");
    let width = width * columns;
    format!(
        "<draw:frame draw:style-name=\"gr1\" draw:layer=\"layout\" draw:name=\"T\" svg:width=\"{width}cm\" svg:height=\"{height}mm\" svg:x=\"2cm\" svg:y=\"9cm\">{table}</draw:frame>"
    )
}

/// The drawing of a page holding `shapes`, with a rectangle `A` away from the table.
pub(super) fn drawing(shapes: &str) -> Vec<u8> {
    drawing_with("", shapes)
}

/// The same with `styles` among the drawing's common styles.
pub(super) fn drawing_with(styles: &str, shapes: &str) -> Vec<u8> {
    Drawing::new().common(&format!("{STYLES}{styles}")).page(&format!("{}{shapes}", rect("A", (12.0, 3.0, 4.0, 2.0), "hello"))).bytes()
}

/// A table of one column of 4 cm in a frame of `height` mm, its rows of the styles and numbers of lines of `rows`.
pub(super) fn column(rows: &[(&str, usize)], height: u32) -> Vec<u8> {
    let rows: Vec<(&str, String)> = rows.iter().map(|&(style, lines)| (style, cell(lines))).collect();
    drawing(&frame(1, 4, &rows, height))
}

pub(super) fn open(dir: &Dir, bytes: &[u8]) -> Session {
    share_the_bundled_faces();
    open_bytes_in(dir, "t.odg", bytes)
}

pub(super) fn number(shape: &Shape, name: &str) -> f64 {
    shape.sheet.cell(name).and_then(|cell| cell.value.as_ref()).and_then(SheetValue::number).unwrap_or(0.0)
}

#[expect(clippy::cast_possible_truncation, reason = "a table is far below 2^63 hundredths of a millimetre")]
fn hundredths(inches: f64) -> i64 {
    (inches * 2540.0).round() as i64
}

pub(super) fn shape_named(s: &Session, name: &str) -> Shape {
    let page = s.document().unwrap().pages.get(0).unwrap();
    page.shapes
        .walk()
        .map(|(shape, _)| shape)
        .find(|shape| shape.name_u.as_deref() == Some(name))
        .map(|shape| Shape::clone(shape))
        .expect("the shape")
}

pub(super) fn cell_heights(s: &Session) -> Vec<i64> {
    heights_in(s, "T")
}

/// The height of each cell of the table `name`, in the order of the table.
fn heights_in(s: &Session, name: &str) -> Vec<i64> {
    let group = shape_named(s, name);
    let cells =
        group.children.iter().filter(|member| matches!(member.ext.get().and_then(|data| MemberMark::of(&data.odf)), Some(MemberMark::Cell(_))));
    cells.map(|member| hundredths(number(member, "Height"))).collect()
}

/// The height of the table and the height of its top edge above the page's bottom.
pub(super) fn frame_of_table(s: &Session) -> (i64, i64) {
    let group = shape_named(s, "T");
    let top = number(&group, "PinY") - number(&group, "LocPinY") + number(&group, "Height");
    (hundredths(number(&group, "Height")), hundredths(top))
}

pub(super) fn picture(s: &Session) -> (Vec<i64>, (i64, i64)) {
    (cell_heights(s), frame_of_table(s))
}

/// Sets the words of the cell at `at` among those that have words.
pub(super) fn set_text(s: &mut Session, at: usize, words: &str) {
    let id = shape_named(s, "T").children.iter().filter(|member| member.text.is_some()).map(|member| member.id).nth(at).expect("a cell with words");
    run(s, "shape.set_text", json!({ "id": id, "text": words }));
}

/// The drawing that `dir` holds as `t.odg`, opened from a copy of its own, so that the session of `dir` can go on saving.
fn reopened(dir: &Dir) -> Session {
    open(&Dir::new(), &dir.read("t.odg"))
}

/// The four corners of the table on the page, in hundredths of a millimetre.
fn corners(s: &Session) -> Vec<(i64, i64)> {
    let table = shape_named(s, "T").id;
    let doc = s.document().unwrap();
    let corners = shape_corners(doc, doc.pages.get(0).unwrap().id, table).expect("the corners");
    corners.iter().map(|corner| (hundredths(corner.0), hundredths(corner.1))).collect()
}

/// The `svg:height` of the table's frame in `content`, in hundredths of a millimetre.
fn height_written(content: &str) -> i64 {
    let value = frame_element(content).split("svg:height=\"").nth(1).and_then(|rest| rest.split('"').next()).expect("a height");
    let (number, unit) = value.split_at(value.len() - 2);
    let number: f64 = number.parse().expect("a number");
    hundredths(number / if unit == "cm" { 2.54 } else { 25.4 })
}

/// Saves what `s` drew and opens it again: the table stands where it did, with the rows it had. Returns the content written.
#[track_caller]
fn saved_where_drawn(s: &mut Session, dir: &Dir) -> String {
    let (heights, drawn) = (cell_heights(s), corners(s));
    run(s, "file.save", json!({}));
    let again = reopened(dir);
    assert_eq!(cell_heights(&again), heights, "the file opens with other rows");
    let stands = corners(&again);
    assert!(
        drawn.iter().zip(&stands).all(|(was, now)| (was.0 - now.0).abs() <= 2 && (was.1 - now.1).abs() <= 2),
        "the table went from {drawn:?} to {stands:?}"
    );
    content_of(&dir.read("t.odg"))
}

/// The shape `B` and a table of two rows that opening raises, in the group `In`, and that group in the group `Out` when `nested`.
fn grouped(nested: bool) -> Vec<u8> {
    let rows = [("r1", cell(4)), ("r1", cell(3))];
    let inner = format!("<draw:g draw:name=\"In\">{}{}</draw:g>", rect("B", (2.0, 7.0, 4.0, 1.0), "b"), frame(1, 4, &rows, 20));
    drawing(&if nested { format!("<draw:g draw:name=\"Out\">{inner}</draw:g>") } else { inner })
}

/// The frame of the table as the content of a file holds it, from its tag to its end.
pub(super) fn frame_element(content: &str) -> &str {
    let start = content.find("<draw:frame").expect("the frame");
    let end = start + content[start..].find("</draw:frame>").expect("its end");
    &content[start..end]
}

/// Saves with no edit and with an edit beside the table: the file's own bytes, then the table's markup as it was, and the same picture when the file is opened again.
#[track_caller]
fn saved_beside(s: &mut Session, dir: &Dir, bytes: &[u8]) {
    let drawn = picture(s);
    run(s, "file.save", json!({}));
    assert_eq!(dir.read("t.odg"), bytes, "a save with no edit changed the file");
    let beside = shape_named(s, "A").id;
    run(s, "shape.set_text", json!({ "id": beside, "text": "moved on" }));
    run(s, "file.save", json!({}));
    let saved = content_of(&dir.read("t.odg"));
    assert_eq!(frame_element(&saved), frame_element(&content_of(bytes)), "an edit beside the table changed its markup");
    assert_eq!(picture(&reopened(dir)), drawn, "the file opens with another picture");
}

/// Changes the words of the cell at `at`, saves, and opens the file again: the same picture as before the save.
#[track_caller]
fn worded_and_reopened(s: &mut Session, dir: &Dir, at: usize, words: &str) -> Vec<i64> {
    set_text(s, at, words);
    let drawn = picture(s);
    run(s, "file.save", json!({}));
    assert_eq!(picture(&reopened(dir)), drawn, "the file opens with another picture");
    drawn.0
}

/// A frame higher than its rows, where the words of one row need more than it states.
#[test]
fn a_frame_higher_than_its_rows_gives_first_to_the_row_whose_words_need_it() {
    let dir = Dir::new();
    let bytes = column(&[("r1", 1), ("low", 3), ("r1", 1), ("low", 0)], 50);
    let mut s = open(&dir, &bytes);
    assert_eq!(cell_heights(&s), [1256, 1738, 1256, 750]);
    assert_eq!(frame_of_table(&s).0, 5000);
    saved_beside(&mut s, &dir, &bytes);
}

/// Rows without words in a frame that is higher, with no paragraph and with an empty one.
#[test]
fn an_empty_row_counts_one_line_first_and_takes_its_share_then() {
    for paragraph in ["", "<text:p/>"] {
        let dir = Dir::new();
        let empty = format!("<table:table-cell table:style-name=\"cell\">{paragraph}</table:table-cell>");
        let rows = [("low", empty.clone()), ("half", empty.clone()), ("r2", empty)];
        let bytes = drawing(&frame(1, 4, &rows, 60));
        let mut s = open(&dir, &bytes);
        assert_eq!(cell_heights(&s), [1119, 1119, 3762], "{paragraph}");
        saved_beside(&mut s, &dir, &bytes);
    }
}

#[test]
fn a_frame_as_high_as_its_rows_takes_from_the_others_down_to_their_least_height() {
    let dir = Dir::new();
    let bytes = column(&[("r1", 3), ("r1", 1)], 20);
    let mut s = open(&dir, &bytes);
    assert_eq!(cell_heights(&s), [1383, 617]);
    assert_eq!(frame_of_table(&s).0, 2000);
    saved_beside(&mut s, &dir, &bytes);
    // A word in the row that the words made high: the row keeps the height it opened with.
    assert_eq!(worded_and_reopened(&mut s, &dir, 1, "x"), [1383, 617]);
}

/// Three lines in a row of 2 mm above a row of 1 cm.
#[test]
fn three_lines_in_a_low_row_take_from_the_row_below() {
    let dir = Dir::new();
    let bytes = column(&[("low", 3), ("r1", 1)], 20);
    let mut s = open(&dir, &bytes);
    assert_eq!(cell_heights(&s), [1383, 617]);
    saved_beside(&mut s, &dir, &bytes);
}

#[test]
fn a_row_that_opened_high_keeps_its_height_when_its_words_get_shorter() {
    let dir = Dir::new();
    let mut s = open(&dir, &column(&[("r1", 3), ("r1", 1)], 20));
    set_text(&mut s, 0, "x");
    assert_eq!(cell_heights(&s), [1383, 617]);
}

#[test]
fn a_changed_word_grows_its_row_from_the_height_of_opening_and_back() {
    let dir = Dir::new();
    let mut s = open(&dir, &column(&[("r1", 3), ("r1", 1)], 20));
    assert_eq!(worded_and_reopened(&mut s, &dir, 0, "a\nb\nc\nd"), [1777, 617]);
    assert_eq!(worded_and_reopened(&mut s, &dir, 0, "a\nb\nc"), [1383, 617]);
}

/// Words that need more than the frame.
#[test]
fn words_that_need_more_than_the_frame_grow_the_table_from_its_top_edge() {
    let dir = Dir::new();
    let bytes = column(&[("r1", 3), ("r1", 3)], 20);
    let mut s = open(&dir, &bytes);
    assert_eq!(cell_heights(&s), [1383, 1383]);
    // The frame's top edge is 9 cm below the top of the page of 29.7 cm.
    assert_eq!(frame_of_table(&s), (2766, 20_700));
    saved_beside(&mut s, &dir, &bytes);
    set_text(&mut s, 1, "x");
    assert_eq!(cell_heights(&s), [1383, 1383]);
}

#[test]
fn a_table_in_a_group_of_a_group_grows_and_what_surrounds_it_fits() {
    let dir = Dir::new();
    let rows = [("r1", cell(4)), ("r1", cell(3))];
    let grouped = format!(
        "<draw:g draw:name=\"Out\"><draw:g draw:name=\"In\">{}{}</draw:g></draw:g>",
        rect("B", (2.0, 7.0, 4.0, 1.0), "b"),
        frame(1, 4, &rows, 20)
    );
    let bytes = drawing(&grouped);
    let mut s = open(&dir, &bytes);
    assert_eq!(cell_heights(&s), [1777, 1383]);
    // From the top of the rectangle, 7 cm below the page's top, to the bottom of the table, 9 cm and 3.16 cm below it.
    for name in ["Out", "In"] {
        assert_eq!(hundredths(number(&shape_named(&s, name), "Height")), 5160, "{name}");
    }
    saved_beside(&mut s, &dir, &bytes);
}

#[test]
fn an_edit_inside_the_group_of_a_table_leaves_the_table_as_the_file_has_it() {
    for nested in [false, true] {
        let dir = Dir::new();
        let bytes = grouped(nested);
        let mut s = open(&dir, &bytes);
        let beside = shape_named(&s, "B").id;
        run(&mut s, "shape.move", json!({ "ids": [beside], "dx": -0.5, "dy": 0.5 }));
        let saved = saved_where_drawn(&mut s, &dir);
        assert_eq!(
            frame_element(&saved),
            frame_element(&content_of(&bytes)),
            "a shape moved in the table's group changed its markup, nested {nested}"
        );
    }
}

/// Saves and gives the content of the file, for a drawing with no table.
fn saved_content(s: &mut Session, dir: &Dir) -> String {
    run(s, "file.save", json!({}));
    content_of(&dir.read("t.odg"))
}

/// The shapes `B` and `C`, one above the other, in the group `In`.
fn two_in_a_group() -> Vec<u8> {
    let (moved, other) = (rect("B", (2.0, 7.0, 4.0, 1.0), "b"), rect("C", (2.0, 9.0, 4.0, 1.0), "c"));
    drawing(&format!("<draw:g draw:name=\"In\">{moved}{other}</draw:g>"))
}

#[test]
fn a_shape_moved_in_a_group_leaves_the_shape_beside_it_as_the_file_has_it() {
    let dir = Dir::new();
    let bytes = two_in_a_group();
    let mut s = open(&dir, &bytes);
    let moved = shape_named(&s, "B").id;
    run(&mut s, "shape.move", json!({ "ids": [moved], "dx": -0.5, "dy": 0.5 }));
    let saved = saved_content(&mut s, &dir);
    assert_eq!(element_named(&saved, "C"), element_named(&content_of(&bytes), "C"), "a shape moved in the group changed the other shape's markup");
}

/// The step is four tenths of a millionth of an inch: less than a group's frame may be off its members, and more than what measuring them again leaves of rounding.
#[test]
fn a_place_typed_in_a_group_that_was_fitted_again_is_saved_however_small_the_step() {
    let dir = Dir::new();
    let mut s = open(&dir, &two_in_a_group());
    let moved = shape_named(&s, "B").id;
    run(&mut s, "shape.move", json!({ "ids": [moved], "dx": -0.5, "dy": 0.5 }));
    let other = shape_named(&s, "C");
    let pin = other.sheet.cell("PinX").and_then(|cell| cell.value.as_ref()?.number()).expect("its PinX");
    let page = s.document().expect("a drawing").pages.get(0).expect("its page").id;
    run(&mut s, "sheet.set_cell", json!({ "id": other.id, "page": page, "cell": "PinX", "formula": format!("{:.9} in", pin + 4e-7) }));
    let saved = saved_content(&mut s, &dir);
    let element = element_named(&saved, "C");
    assert!(element.contains("svg:x=\"2.000001"), "the typed place was lost: {element}");
}

/// The shape of `content` that [`rect`] made under `name`, from its tag to its end.
fn element_named<'a>(content: &'a str, name: &str) -> &'a str {
    let at = content.find(&format!("draw:name=\"{name}\"")).expect("the shape");
    let start = content[..at].rfind("<draw:custom-shape").expect("its tag");
    let end = start + content[start..].find("</draw:custom-shape>").expect("its end");
    &content[start..end]
}

/// A frame that is higher is written into the element it has: what the file said of its place keeps its units, and no style is made to note that they are gone.
#[test]
fn a_row_that_typed_words_grow_leaves_the_frame_with_the_style_the_file_gave_it() {
    for bytes in [column(&[("r1", 3), ("r1", 1)], 20), grouped(false)] {
        let dir = Dir::new();
        let mut s = open(&dir, &bytes);
        set_text(&mut s, 1, "a\nb\nc\nd\ne\nf");
        run(&mut s, "file.save", json!({}));
        let saved = content_of(&dir.read("t.odg"));
        assert!(height_written(&saved) > 2000, "no row grew");
        assert!(frame_element(&saved).contains("draw:style-name=\"gr1\""), "the frame has another style: {}", frame_element(&saved));
    }
}

#[test]
fn a_table_moved_in_its_group_keeps_the_height_its_frame_has_in_the_file() {
    for nested in [false, true] {
        let dir = Dir::new();
        let mut s = open(&dir, &grouped(nested));
        let table = shape_named(&s, "T").id;
        run(&mut s, "shape.move", json!({ "ids": [table], "dx": 1.0, "dy": -0.25 }));
        let saved = saved_where_drawn(&mut s, &dir);
        assert_eq!(height_written(&saved), 2000, "a move wrote the height that opening gave, nested {nested}");
    }
}

#[test]
fn a_table_in_a_turned_group_keeps_the_height_its_frame_has_in_the_file() {
    for nested in [false, true] {
        let dir = Dir::new();
        let mut s = open(&dir, &grouped(nested));
        let group = shape_named(&s, if nested { "Out" } else { "In" }).id;
        run(&mut s, "shape.rotate", json!({ "ids": [group], "by": 30.0 }));
        let saved = saved_where_drawn(&mut s, &dir);
        assert_eq!(height_written(&saved), 2000, "a turn of the group wrote the height that opening gave, nested {nested}");
    }
}

#[test]
fn a_moved_table_keeps_the_height_its_frame_has_in_the_file() {
    let dir = Dir::new();
    let bytes = column(&[("r1", 3), ("r1", 3)], 20);
    let mut s = open(&dir, &bytes);
    let table = shape_named(&s, "T").id;
    run(&mut s, "shape.move", json!({ "ids": [table], "dx": 1.0, "dy": 0.0 }));
    let drawn = picture(&s);
    run(&mut s, "file.save", json!({}));
    let saved = content_of(&dir.read("t.odg"));
    let height = |content: &str| frame_element(content).split("svg:height=\"").nth(1).and_then(|rest| rest.split('"').next()).map(str::to_owned);
    assert_eq!(height(&saved), height(&content_of(&bytes)), "a move wrote the height that opening gave");
    assert_eq!(picture(&reopened(&dir)), drawn, "the file opens with another picture");
}

#[test]
fn two_moved_tables_are_each_saved_as_their_own() {
    let dir = Dir::new();
    let first = frame(1, 4, &[("r1", cell(3)), ("r1", cell(3))], 20);
    let second =
        frame(1, 4, &[("r1", cell(4)), ("r1", cell(1))], 20).replace("draw:name=\"T\"", "draw:name=\"U\"").replace("svg:x=\"2cm\"", "svg:x=\"8cm\"");
    let mut s = open(&dir, &drawing(&format!("{first}{second}")));
    let ids = [shape_named(&s, "T").id, shape_named(&s, "U").id];
    run(&mut s, "shape.move", json!({ "ids": ids, "dx": 1.0, "dy": 0.0 }));
    let drawn = (heights_in(&s, "T"), heights_in(&s, "U"));
    assert_eq!(drawn, (vec![1383, 1383], vec![1777, 595]));
    run(&mut s, "file.save", json!({}));
    let again = reopened(&dir);
    assert_eq!((heights_in(&again, "T"), heights_in(&again, "U")), drawn, "a table was saved as another");
}

/// A cell of six lines over two rows, from the second row.
#[test]
fn a_cell_over_two_later_rows_gives_its_last_row_what_they_lack() {
    let dir = Dir::new();
    let rows = [("r1", format!("{}{}", cell(1), cell(1))), ("r1", format!("{}{}", spanning(6, 2), cell(1))), ("r1", format!("{COVERED}{}", cell(1)))];
    let bytes = drawing(&frame(2, 2, &rows, 40));
    let mut s = open(&dir, &bytes);
    // The cells in the order of the table: two of the first row, the merged one and its neighbour, and the last.
    assert_eq!(cell_heights(&s), [1122, 1122, 2878, 1122, 1756]);
    saved_beside(&mut s, &dir, &bytes);
    assert_eq!(worded_and_reopened(&mut s, &dir, 1, "x"), [1122, 1122, 2878, 1122, 1756]);
}

/// The same from the first row, where the last row of the span takes only what is lacking.
#[test]
fn a_cell_over_two_rows_from_the_first_gives_its_last_row_only_what_they_lack() {
    let dir = Dir::new();
    let rows = [("r1", format!("{}{}", spanning(6, 2), cell(1))), ("r1", format!("{COVERED}{}", cell(1))), ("r1", format!("{}{}", cell(1), cell(1)))];
    let bytes = drawing(&frame(2, 2, &rows, 40));
    let mut s = open(&dir, &bytes);
    assert_eq!(cell_heights(&s), [2877, 1122, 1755, 1123, 1123]);
    saved_beside(&mut s, &dir, &bytes);
}

#[test]
fn the_read_without_a_session_lays_the_rows_alike() {
    share_the_bundled_faces();
    let bytes = column(&[("r1", 3), ("r1", 1)], 20);
    let (doc, _) = diacraft_engine::odgfile::read_odg(&bytes, &diacraft_odg::Limits::default()).unwrap();
    let group = doc.pages.get(0).unwrap().shapes.iter().find(|shape| shape.name_u.as_deref() == Some("T")).expect("the table");
    let heights: Vec<i64> = group.children.iter().filter(|member| member.text.is_some()).map(|member| hundredths(number(member, "Height"))).collect();
    assert_eq!(heights, [1383, 617]);
}
