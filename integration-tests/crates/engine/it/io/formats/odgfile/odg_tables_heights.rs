//! **When a save writes the heights of the rows** (vectors): when a word of the table changed, and a row has grown by it, or the file with its new words but its old
//! heights and the old height of its frame would be laid out with other heights than the drawing shows. Otherwise no height is written.
//!
//! Letters and sizes are those of [`super::odg_tables_opening`]: a cell of one line needs 5.95 mm, of three 13.83 mm, of four 17.77 mm. Heights of the drawing are in hundredths of a millimetre.

use diacraft_engine::Session;
use serde_json::json;

use super::odg_tables_opening::{
    cell, cell_heights, column, drawing_with, frame, frame_element, frame_of_table, number, open, picture, set_text, shape_named,
};
use crate::run;
use crate::support::odg_build::{Dir, content_of, part_of};

/// The height in the quoted value after `mark` in `text`, in hundredths of a millimetre.
pub(super) fn length_after(text: &str, mark: &str) -> i64 {
    let length = quoted_after(text, mark);
    let (value, unit) = length.split_at(length.len() - 2);
    let per = match unit {
        "cm" => 1000.0,
        "mm" => 100.0,
        _ => panic!("a length in {unit}"),
    };
    #[expect(clippy::cast_possible_truncation, reason = "a table is far below 2^63 hundredths of a millimetre")]
    let hundredths = (value.parse::<f64>().expect("a number") * per).round() as i64;
    hundredths
}

fn quoted_after<'a>(text: &'a str, mark: &str) -> &'a str {
    text.split(mark).nth(1).and_then(|rest| rest.split('"').next()).expect("the value")
}

/// The height each row of the table states in the file, in hundredths of a millimetre, and the name of the style that says it.
pub(super) fn rows_of(file: &[u8]) -> Vec<(i64, String)> {
    let content = content_of(file);
    let parts = format!("{content}{}", part_of(file, "styles.xml"));
    let rows = frame_element(&content).split("<table:table-row").skip(1);
    rows.map(|row| {
        let name = quoted_after(row.split('>').next().expect("the row's tag"), "table:style-name=\"");
        let style = parts.split(&format!("style:name=\"{name}\"")).nth(1).and_then(|rest| rest.split("</style:style>").next());
        (length_after(style.expect("the style"), "style:row-height=\""), name.to_owned())
    })
    .collect()
}

/// The height of each row that the table states in the file.
pub(super) fn stated(file: &[u8]) -> Vec<i64> {
    rows_of(file).into_iter().map(|(height, _)| height).collect()
}

/// The height the frame states in the file.
fn frame_height(file: &[u8]) -> i64 {
    length_after(frame_element(&content_of(file)), "svg:height=\"")
}

/// Saves, opens the file again and asks for the picture that was drawn. Gives the saved file.
#[track_caller]
fn saved_and_the_same(s: &mut Session, dir: &Dir) -> Vec<u8> {
    let drawn = picture(s);
    run(s, "file.save", json!({}));
    let bytes = dir.read("t.odg");
    let again = Dir::new();
    assert_eq!(picture(&open(&again, &bytes)), drawn, "the file opens with another picture");
    bytes
}

/// A table higher than its frame. A corrected letter writes no height, a fourth line writes them all.
#[test]
fn a_corrected_letter_writes_no_height_and_a_grown_row_writes_them() {
    let dir = Dir::new();
    let mut s = open(&dir, &column(&[("r1", 3), ("r1", 3)], 20));
    let drawn = picture(&s);
    set_text(&mut s, 0, "x\nb\nc");
    assert_eq!(picture(&s), drawn);
    let saved = saved_and_the_same(&mut s, &dir);
    assert_eq!((stated(&saved), frame_height(&saved)), (vec![1000, 1000], 2000), "a corrected letter wrote a height");

    set_text(&mut s, 0, "x\nb\nc\nd");
    assert_eq!(cell_heights(&s), [1777, 1383]);
    let saved = saved_and_the_same(&mut s, &dir);
    assert_eq!((stated(&saved), frame_height(&saved)), (vec![1777, 1383], 3160));
}

/// The one row of a table has no other to take height from, and grows: its height is written although opening would find it without.
#[test]
fn the_only_row_of_a_table_that_grows_is_written() {
    let dir = Dir::new();
    let mut s = open(&dir, &column(&[("r1", 1)], 10));
    set_text(&mut s, 0, "a\nb\nc");
    let saved = saved_and_the_same(&mut s, &dir);
    assert_eq!((stated(&saved), frame_height(&saved)), (vec![1383], 1383));
}

/// Rows that all grow by the same share are no resize: they are written like any row that grew.
#[test]
fn rows_that_all_grow_alike_are_written() {
    let dir = Dir::new();
    let mut s = open(&dir, &column(&[("r1", 1), ("r1", 1)], 20));
    set_text(&mut s, 0, "a\nb\nc");
    set_text(&mut s, 1, "a\nb\nc");
    assert_eq!(cell_heights(&s), [1383, 1383]);
    let saved = saved_and_the_same(&mut s, &dir);
    assert_eq!((stated(&saved), frame_height(&saved)), (vec![1383, 1383], 2766));
}

/// A save that wrote no height leaves the file with the heights it had: a later move writes the frame at its old height, and later words are measured against it.
#[test]
fn a_later_save_measures_against_the_heights_that_the_file_has() {
    let dir = Dir::new();
    let mut s = open(&dir, &column(&[("r1", 3), ("r1", 3)], 20));
    set_text(&mut s, 0, "x\nb\nc");
    saved_and_the_same(&mut s, &dir);

    let table = shape_named(&s, "T").id;
    run(&mut s, "shape.move", json!({ "ids": [table], "dx": 1.0, "dy": 0.0 }));
    let saved = saved_and_the_same(&mut s, &dir);
    assert_eq!((stated(&saved), frame_height(&saved)), (vec![1000, 1000], 2000), "a move wrote the height that opening gave");

    // The second row keeps its height in the open drawing, and the file with the one letter and its old heights would be lower there.
    set_text(&mut s, 1, "a");
    assert_eq!(cell_heights(&s), [1383, 1383]);
    let saved = saved_and_the_same(&mut s, &dir);
    assert_eq!((stated(&saved), frame_height(&saved)), (vec![1383, 1383], 2766));
}

/// Fewer words in a row that opening had raised. The drawing keeps the row, so the file says it.
#[test]
fn fewer_words_in_a_row_that_opening_raised_write_the_rows_as_drawn() {
    let dir = Dir::new();
    let mut s = open(&dir, &column(&[("r1", 1), ("low", 3), ("r1", 1), ("low", 0)], 50));
    set_text(&mut s, 1, "a");
    assert_eq!(cell_heights(&s), [1256, 1738, 1256, 750]);
    let saved = saved_and_the_same(&mut s, &dir);
    assert_eq!((stated(&saved), frame_height(&saved)), (vec![1256, 1738, 1256, 750], 5000));
    let rows = rows_of(&saved);
    assert_eq!(rows[0].1, rows[2].1, "two rows of one height name two styles");
}

/// The same where the row's stated height holds the fewer words: the file would be laid out with other rows.
#[test]
fn a_row_whose_words_become_one_letter_keeps_its_height_in_the_file() {
    let dir = Dir::new();
    let mut s = open(&dir, &column(&[("r1", 3), ("r1", 1)], 20));
    assert_eq!(cell_heights(&s), [1383, 617]);
    set_text(&mut s, 0, "x");
    assert_eq!(cell_heights(&s), [1383, 617]);
    let saved = saved_and_the_same(&mut s, &dir);
    assert_eq!((stated(&saved), frame_height(&saved)), (vec![1383, 617], 2000));
}

/// A table made higher by hand: the old height of its frame is the new one, so a corrected letter writes no row.
#[test]
fn a_letter_corrected_after_a_resize_writes_no_row_height() {
    let dir = Dir::new();
    let mut s = open(&dir, &column(&[("r1", 1), ("r1", 1)], 40));
    let group = shape_named(&s, "T");
    let (x, y) = (number(&group, "PinX") - number(&group, "LocPinX"), number(&group, "PinY") - number(&group, "LocPinY"));
    let (width, height) = (number(&group, "Width"), number(&group, "Height"));
    let id = group.id;
    run(&mut s, "shape.resize", json!({ "id": id, "x": x, "y": y - height / 2.0, "width": width, "height": height * 1.5 }));
    assert_eq!(cell_heights(&s), [3000, 3000]);
    let resized = frame_of_table(&s);
    set_text(&mut s, 0, "x");
    assert_eq!(frame_of_table(&s), resized);
    let saved = saved_and_the_same(&mut s, &dir);
    assert_eq!((stated(&saved), frame_height(&saved)), (vec![1000, 1000], 6000));
}

// Second saves: of a table that stands higher than its frame, and of a grown one.

/// Saves, then saves again with no edit, which writes the same content. → the first bytes.
#[track_caller]
fn saved_twice_over(s: &mut Session, dir: &Dir) -> Vec<u8> {
    run(s, "file.save", json!({}));
    let first = dir.read("t.odg");
    run(s, "file.save", json!({}));
    assert_eq!(content_of(&dir.read("t.odg")), content_of(&first), "a save with no edit changed the file");
    first
}

#[test]
fn a_word_changed_and_changed_back_leaves_the_files_own_bytes_after_both_saves() {
    // Two lines of words in a frame too low for them. One line each, so that the words typed back are the file's own paragraph.
    let (dir, bytes) = (Dir::new(), column(&[("r1", 1), ("r1", 1)], 10));
    let mut s = open(&dir, &bytes);
    assert_eq!(cell_heights(&s), [595, 595]);
    set_text(&mut s, 0, "x");
    set_text(&mut s, 0, "a");
    run(&mut s, "file.save", json!({}));
    assert_eq!(dir.read("t.odg"), bytes, "the first save");
    run(&mut s, "file.save", json!({}));
    assert_eq!(dir.read("t.odg"), bytes, "the second save");
}

#[test]
fn a_second_save_of_a_corrected_letter_keeps_the_height_of_the_frame() {
    let dir = Dir::new();
    let mut s = open(&dir, &column(&[("r1", 3), ("r1", 3)], 20));
    set_text(&mut s, 0, "x\nb\nc");
    saved_twice_over(&mut s, &dir);
    let saved = dir.read("t.odg");
    assert_eq!((stated(&saved), frame_height(&saved)), (vec![1000, 1000], 2000));
}

/// The frame of a grown table is written once: the saves after it have the same, and a letter changed then is all that they change.
#[test]
fn a_letter_after_a_grown_row_changes_that_word_alone() {
    let dir = Dir::new();
    let mut s = open(&dir, &column(&[("r1", 1), ("r1", 1)], 20));
    set_text(&mut s, 0, "a\nb\nc\nd");
    let grown = saved_twice_over(&mut s, &dir);
    set_text(&mut s, 1, "x");
    let saved = saved_twice_over(&mut s, &dir);
    // The grown cell has a line `a` too, before the one of the other cell.
    let grown = content_of(&grown);
    let (before, after) = grown.rsplit_once("<text:p>a</text:p>").expect("the words of the second row");
    assert_eq!(content_of(&saved), format!("{before}<text:p>x</text:p>{after}"));
}

/// Between two paragraphs of a cell stands the larger of the two margins, and none stands above the first or below the last. The words are drawn that high too, so a row that typed lines grew
/// holds the last of them.
#[test]
fn a_row_holds_typed_paragraphs_that_stand_apart() {
    let words = "<table:table-cell table:style-name=\"cell\"><text:p text:style-name=\"apart\">a</text:p></table:table-cell>".to_owned();
    let apart = "<style:style style:name=\"apart\" style:family=\"paragraph\"><style:paragraph-properties fo:margin-top=\"0.1cm\" fo:margin-bottom=\"0.2cm\"/></style:style>";
    let table = frame(1, 4, &[("r1", words), ("r1", cell(1))], 20);
    let dir = Dir::new();
    let mut s = open(&dir, &drawing_with(apart, &table));
    set_text(&mut s, 0, "a\nb\nc\nd\ne");
    // Five lines of 3.94 mm, four spaces of 2 mm and the paddings.
    assert_eq!(cell_heights(&s), [2971, 1000]);
    saved_and_the_same(&mut s, &dir);

    let id = shape_named(&s, "T").children.iter().find(|member| member.text.is_some()).expect("the cell with the words").id;
    let page = s.document().expect("a drawing").pages.get(0).expect("its page").id;
    let answer = run(&mut s, "sheet.evaluate", json!({ "page": page, "id": id, "formula": "TEXTHEIGHT(TheText,TxtWidth)" }));
    let drawn = answer["value"].as_f64().expect("a number") * 25.4;
    // `TEXTHEIGHT` counts the paddings of the cell too. A line is a hair higher than the row reckons it, in whole hundredths of a millimetre.
    assert!((drawn - 29.71).abs() < 0.1, "the words and their paddings are {drawn} mm high in a row of 29.71 mm");
}
