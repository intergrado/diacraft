//! **The vectors of a new size**: each is checked in the open drawing and in the saved file, opened again.
//!
//! Letters are Liberation Sans of 10 points, whose line is 3.94 mm, and paddings 1 mm: a cell of one line needs 5.95 mm, of three 13.83 mm, of five 21.71 mm, of six 25.65 mm. Sizes are in hundredths
//! of a millimetre.

use std::collections::BTreeMap;

use diacraft_engine::Session;
use serde_json::json;

use super::odg_tables_heights::{length_after, rows_of, stated};
use super::odg_tables_opening::{cell, cell_heights, drawing, drawing_with, frame, frame_element, frame_of_table, open, set_text, spanning};
use super::odg_tables_resized::{layout_of, resize, saved_and_opens_the_same};
use crate::run;
use crate::support::odg_build::{Dir, content_of};

const COVERED: &str = "<table:covered-table-cell/>";

/// Gives the table a width and a height, in millimetres, `None` for the one that stays.
fn sized(s: &mut Session, width: Option<f64>, height: Option<f64>) {
    let mut size = json!({});
    for (name, mm) in [("width", width), ("height", height)] {
        if let Some(mm) = mm {
            size[name] = json!(mm / 25.4);
        }
    }
    resize(s, size);
}

/// What a saved file says of the table: the height of each row, and the width and the height of its frame.
fn written(file: &[u8]) -> (Vec<i64>, i64, i64) {
    let content = content_of(file);
    let frame = frame_element(&content);
    (stated(file), length_after(frame, "svg:width=\""), length_after(frame, "svg:height=\""))
}

/// Saves, checks that the file opens with the drawing that is shown, and gives what it says.
#[track_caller]
fn saved(s: &mut Session, dir: &Dir) -> (Vec<i64>, i64, i64) {
    saved_and_opens_the_same(s, dir);
    written(&dir.read("t.odg"))
}

/// A cell of the words `words`, one paragraph.
fn worded(words: &str) -> String {
    format!("<table:table-cell table:style-name=\"cell\"><text:p>{words}</text:p></table:table-cell>")
}

/// The table: one column of 4 cm, a row of 1 cm with a sentence over a row of 2 cm with one letter.
fn sentence() -> Vec<u8> {
    drawing(&frame(1, 4, &[("r1", worded("one two three four five six seven")), ("r2", worded("d"))], 30))
}

/// The table (that of V23): one column of 4 cm, rows of 1, 1 and 2 cm with a letter each.
fn letters() -> Vec<u8> {
    drawing(&frame(1, 4, &[("r1", cell(1)), ("r1", cell(1)), ("r2", cell(1))], 40))
}

/// The table: two columns of 2 cm, three rows of 1 cm, a cell of six lines over two rows from the row `first`.
fn merged(first: usize) -> Vec<u8> {
    let cells = |row: usize| match row {
        row if row == first => format!("{}{}", spanning(6, 2), cell(1)),
        row if row == first + 1 => format!("{COVERED}{}", cell(1)),
        _ => format!("{}{}", cell(1), cell(1)),
    };
    let rows: Vec<(&str, String)> = (0..3).map(|row| ("r1", cells(row))).collect();
    drawing(&frame(2, 2, &rows, 40))
}

/// A narrower table whose words need more lines. The row that has room gives way, and the table grows when none has.
#[test]
fn v37_a_narrower_table_takes_the_lines_its_words_need() {
    let dir = Dir::new();
    let mut s = open(&dir, &sentence());
    assert_eq!(cell_heights(&s), [1000, 2000]);
    sized(&mut s, Some(20.0), None);
    assert_eq!((cell_heights(&s), frame_of_table(&s).0), (vec![1777, 1223], 3000));
    assert_eq!(saved(&mut s, &dir), (vec![1000, 2000], 2000, 3000), "more than the width was written");

    let dir = Dir::new();
    let mut s = open(&dir, &sentence());
    sized(&mut s, Some(20.0), Some(20.0));
    assert_eq!((cell_heights(&s), frame_of_table(&s).0), (vec![1777, 595], 2372));
    assert_eq!(saved(&mut s, &dir), (vec![1000, 2000], 2000, 2372));
}

/// A table made lower than its rows say.
#[test]
fn v38_a_lower_table_writes_heights_only_where_opening_would_take_more() {
    for (height, rows, frame_high, said) in [
        (25.0, [625, 625, 1250], 2500, [1000, 1000, 2000]),
        (20.0, [595, 595, 810], 2000, [595, 595, 810]),
        (15.0, [595, 595, 595], 1785, [1000, 1000, 2000]),
    ] {
        let dir = Dir::new();
        let mut s = open(&dir, &letters());
        sized(&mut s, None, Some(height));
        assert_eq!((cell_heights(&s), frame_of_table(&s).0), (rows.to_vec(), frame_high), "height {height}");
        assert_eq!(saved(&mut s, &dir), (said.to_vec(), 4000, frame_high), "height {height}");
        if height == 20.0 {
            let styles: Vec<String> = rows_of(&dir.read("t.odg")).into_iter().map(|(_, style)| style).collect();
            assert!(styles[0] == styles[1] && styles[1] != styles[2], "{styles:?}");
        }
    }
}

/// The two ends of each line of the table `T`, joined where one line is drawn in pieces: (across or down, where, from, to).
fn lines(s: &Session) -> Vec<(bool, i64, i64, i64)> {
    let points = layout_of(s).lines;
    let mut joined: BTreeMap<(bool, i64), (i64, i64)> = BTreeMap::new();
    for piece in points.as_chunks::<4>().0 {
        let (x1, y1, x2, y2) = (piece[0], piece[1], piece[2], piece[3]);
        let down = x1 == x2;
        let (at, from, to) = if down { (x1, y1.min(y2), y1.max(y2)) } else { (y1, x1.min(x2), x1.max(x2)) };
        let ends = joined.entry((down, at)).or_insert((from, to));
        *ends = (ends.0.min(from), ends.1.max(to));
    }
    joined.into_iter().map(|((down, at), (from, to))| (down, at, from, to)).collect()
}

/// A larger table. The ends of its lines go as far past its edges as before, and are not scaled.
#[test]
fn v39_a_larger_table_keeps_how_far_its_lines_reach_past_its_edges() {
    let base = "<style:style style:name=\"base\" style:family=\"table-cell\"><style:graphic-properties fo:padding=\"0.1cm\"/><style:paragraph-properties fo:border=\"0.57pt solid #ffffff\"/></style:style>\
<style:style style:name=\"c3\" style:family=\"table-column\"><style:table-column-properties style:column-width=\"3cm\"/></style:style>";
    let based = |word: &str| format!("<table:table-cell table:style-name=\"base\"><text:p>{word}</text:p></table:table-cell>");
    let table = format!(
        "<draw:frame draw:layer=\"layout\" draw:name=\"T\" svg:width=\"7cm\" svg:height=\"3cm\" svg:x=\"2cm\" svg:y=\"9cm\">\
         <table:table xmlns:table=\"urn:oasis:names:tc:opendocument:xmlns:table:1.0\"><table:table-column table:style-name=\"c3\"/><table:table-column table:style-name=\"c4\"/>\
         <table:table-row table:style-name=\"r1\">{}{}</table:table-row><table:table-row table:style-name=\"r2\">{}<table:table-cell table:style-name=\"base\"/></table:table-row></table:table></draw:frame>",
        based("Ab"),
        based("Cd"),
        based("Ef")
    );
    let dir = Dir::new();
    let mut s = open(&dir, &drawing_with(base, &table));
    sized(&mut s, Some(140.0), Some(60.0));
    assert_eq!(cell_heights(&s), [2000, 2000, 4000, 4000]);
    let across = [(false, 0, -18, 14018), (false, 2000, -18, 14018), (false, 6000, -18, 14018)];
    let down = [(true, 0, -18, 6018), (true, 6000, -18, 6018), (true, 14000, -18, 6018)];
    let drawn = lines(&s);
    let expected: Vec<_> = across.into_iter().chain(down).collect();
    assert_eq!(drawn.len(), expected.len(), "{drawn:?}");
    let apart = drawn.iter().zip(&expected).any(|(a, b)| a.0 != b.0 || (a.1 - b.1).abs() > 1 || (a.2 - b.2).abs() > 1 || (a.3 - b.3).abs() > 1);
    assert!(!apart, "{drawn:?}");
    assert_eq!(saved(&mut s, &dir), (vec![1000, 2000], 14000, 6000), "more than the frame was written");
}

/// A cell over two rows. Its last row is as high as the cell lacks once the rows before it have given way.
#[test]
fn v40_a_merged_cell_keeps_its_words_as_the_rows_before_its_last_one_shrink() {
    for (first, height, cells, rows_said, frame_high) in [
        (1, 30.0, vec![595, 595, 2565, 595, 1970], vec![595, 595, 1970], 3160),
        (1, 60.0, vec![1683, 1683, 4317, 1683, 2634], vec![1000, 1000, 1000], 6000),
        (0, 30.0, vec![2565, 595, 1970, 595, 595], vec![595, 1970, 595], 3160),
        (0, 60.0, vec![4316, 1683, 2633, 1684, 1684], vec![1000, 1000, 1000], 6000),
    ] {
        let dir = Dir::new();
        let mut s = open(&dir, &merged(first));
        sized(&mut s, None, Some(height));
        assert_eq!(cell_heights(&s), cells, "the cell from row {first}, height {height}");
        assert_eq!(saved(&mut s, &dir), (rows_said, 4000, frame_high), "the cell from row {first}, height {height}");
    }
}

/// Two sizes one after the other.
#[test]
fn v41_two_sizes_start_from_the_rows_a_save_between_would_leave() {
    let dir = Dir::new();
    let mut s = open(&dir, &letters());
    sized(&mut s, None, Some(25.0));
    sized(&mut s, None, Some(40.0));
    assert_eq!(cell_heights(&s), [1000, 1000, 2000]);
    assert_eq!(saved(&mut s, &dir), (vec![1000, 1000, 2000], 4000, 4000));

    for save_between in [false, true] {
        let dir = Dir::new();
        let mut s = open(&dir, &letters());
        sized(&mut s, None, Some(20.0));
        if save_between {
            run(&mut s, "file.save", json!({}));
            s = open(&Dir::new(), &dir.read("t.odg"));
        }
        sized(&mut s, None, Some(40.0));
        assert_eq!(cell_heights(&s), [1190, 1190, 1620], "saved between: {save_between}");
        if !save_between {
            assert_eq!(saved(&mut s, &dir), (vec![1190, 1190, 1620], 4000, 4000));
        }
    }
}

/// Words changed before and after a new size.
#[test]
fn v42_words_before_and_after_a_new_size_write_the_rows_that_grew() {
    let dir = Dir::new();
    let mut s = open(&dir, &letters());
    set_text(&mut s, 0, "a\nb\nc");
    assert_eq!(cell_heights(&s), [1383, 1000, 2000]);
    sized(&mut s, None, Some(60.0));
    assert_eq!(cell_heights(&s), [1893, 1368, 2739]);
    assert_eq!(saved(&mut s, &dir), (vec![1893, 1368, 2739], 4000, 6000));
    set_text(&mut s, 0, "a");
    assert_eq!(cell_heights(&s), [1893, 1368, 2739], "fewer words made a row lower than the new size made it");
    assert_eq!(saved(&mut s, &dir), (vec![1893, 1368, 2739], 4000, 6000));

    let dir = Dir::new();
    let mut s = open(&dir, &letters());
    sized(&mut s, None, Some(60.0));
    set_text(&mut s, 0, "a\nb\nc");
    assert_eq!(cell_heights(&s), [1500, 1500, 3000]);
    assert_eq!(saved(&mut s, &dir), (vec![1500, 1500, 3000], 4000, 6000));
    set_text(&mut s, 0, "a\nb\nc\nd\ne");
    assert_eq!(cell_heights(&s), [2171, 1500, 3000]);
    assert_eq!(saved(&mut s, &dir), (vec![2171, 1500, 3000], 4000, 6671));
}

/// The narrowest table is the smallest one in which no column gets less than its paddings and 1 mm.
#[test]
fn v43_a_table_gets_no_narrower_than_its_columns_allow() {
    let table = "<draw:frame draw:layer=\"layout\" draw:name=\"T\" svg:width=\"6cm\" svg:height=\"1cm\" svg:x=\"2cm\" svg:y=\"9cm\">\
<table:table xmlns:table=\"urn:oasis:names:tc:opendocument:xmlns:table:1.0\"><table:table-column table:style-name=\"c2\"/><table:table-column table:style-name=\"c4\"/>\
<table:table-row table:style-name=\"r1\"><table:table-cell table:style-name=\"cell\"/><table:table-cell table:style-name=\"cell\"/></table:table-row></table:table></draw:frame>";
    let dir = Dir::new();
    let mut s = open(&dir, &drawing(table));
    sized(&mut s, Some(8.0), None);
    let layout = layout_of(&s);
    assert_eq!((layout.cells[2], layout.cells[6], layout.frame[8]), (300, 598, 898));
    assert_eq!(saved(&mut s, &dir), (vec![1000], 898, 1000));
}

/// A table of one row of 1 cm whose columns have the widths `columns`, in mm, and no words, in a frame of `width` mm; its cells have paddings of `padding` mm at the left and the right.
fn narrow(columns: &[u32], width: u32, padding: f64) -> Vec<u8> {
    let styles: String = columns
        .iter()
        .enumerate()
        .map(|(at, mm)| format!("<style:style style:name=\"n{at}\" style:family=\"table-column\"><style:table-column-properties style:column-width=\"{mm}mm\"/></style:style>"))
        .collect();
    let cells: String = columns.iter().map(|_| "<table:table-cell table:style-name=\"pad\"/>").collect();
    let tracks: String = (0..columns.len()).map(|at| format!("<table:table-column table:style-name=\"n{at}\"/>")).collect();
    let pad = format!(
        "<style:style style:name=\"pad\" style:family=\"table-cell\"><style:graphic-properties fo:padding-left=\"{padding}mm\" fo:padding-right=\"{padding}mm\" fo:padding-top=\"1mm\" fo:padding-bottom=\"1mm\"/></style:style>"
    );
    let table = format!(
        "<draw:frame draw:layer=\"layout\" draw:name=\"T\" svg:width=\"{width}mm\" svg:height=\"10mm\" svg:x=\"2cm\" svg:y=\"9cm\">\
         <table:table xmlns:table=\"urn:oasis:names:tc:opendocument:xmlns:table:1.0\">{tracks}<table:table-row table:style-name=\"r1\">{cells}</table:table-row></table:table></draw:frame>"
    );
    drawing_with(&format!("{styles}{pad}"), &table)
}

/// The width of each cell and of the table, in hundredths of a millimetre.
fn widths(s: &Session) -> (Vec<i64>, i64) {
    let layout = layout_of(s);
    (layout.cells.as_chunks::<4>().0.iter().map(|cell| cell[2]).collect(), layout.frame[8])
}

/// Columns that all stand at their least width have nothing to give, so no width below their sum fits. Two more such cases follow it.
#[test]
fn v44_columns_that_have_nothing_to_give_make_no_narrower_table() {
    let dir = Dir::new();
    let mut s = open(&dir, &narrow(&[5, 5], 20, 2.5));
    assert_eq!(widths(&s), (vec![1000, 1000], 2000));
    sized(&mut s, Some(8.0), None);
    assert_eq!(widths(&s), (vec![600, 600], 1200));
    assert_eq!(saved(&mut s, &dir), (vec![1000], 1200, 1000));

    for (columns, width, asked, cells, wide) in [(&[2][..], 2, 1.0, vec![300], 300), (&[3, 40][..], 43, 5.0, vec![300, 300], 600)] {
        let dir = Dir::new();
        let mut s = open(&dir, &narrow(columns, width, 1.0));
        sized(&mut s, Some(asked), None);
        assert_eq!(widths(&s), (cells, wide), "{columns:?} asked for {asked} mm");
        assert_eq!(saved(&mut s, &dir), (vec![1000], wide, 1000), "{columns:?} asked for {asked} mm");
    }
}

/// The shares are cut towards 0 and the last column, at its least, takes nothing of what is left: the table still has the width asked, and opens as it is drawn.
#[test]
fn a_last_column_at_its_least_leaves_the_table_the_width_asked() {
    let dir = Dir::new();
    let mut s = open(&dir, &narrow(&[20, 20, 20, 3], 63, 1.0));
    sized(&mut s, Some(50.0), None);
    let (cells, wide) = widths(&s);
    assert_eq!(wide, 5000);
    assert!(cells.iter().all(|cell| *cell >= 297), "{cells:?}");
    assert_eq!(saved(&mut s, &dir), (vec![1000], 5000, 1000));
}

/// The last column takes what the cut shares of the others leave, so near the narrowest width some hundredths fit and their neighbours do not.
#[test]
fn v45_a_width_just_above_one_that_fits_is_made_one_that_fits() {
    for (asked, cells, wide) in [(66.0, [3000, 3000, 600], 6600), (66.01, [3005, 3005, 600], 6610), (66.09, [3005, 3005, 600], 6610)] {
        let dir = Dir::new();
        let mut s = open(&dir, &narrow(&[60, 60, 12], 132, 2.5));
        sized(&mut s, Some(asked), None);
        assert_eq!(widths(&s), (cells.to_vec(), wide), "asked for {asked} mm");
        assert_eq!(saved(&mut s, &dir), (vec![1000], wide, 1000), "asked for {asked} mm");
    }
}

/// A row that states no height takes what the others leave of the frame at opening. After a new size the file states every row, so it opens as it is drawn; and there and back gives the first rows.
#[test]
fn a_table_with_a_row_that_states_no_height_opens_as_it_is_drawn_after_a_new_size() {
    let rows = [("r1", cell(1)), ("none", cell(1))];
    let dir = Dir::new();
    let mut s = open(&dir, &drawing(&frame(1, 4, &rows, 30)));
    assert_eq!(cell_heights(&s), [1000, 2000]);
    for (height, rows) in [(20.0, [667, 1333]), (40.0, [1333, 2667]), (30.0, [1000, 2000])] {
        sized(&mut s, None, Some(height));
        assert_eq!(cell_heights(&s), rows, "height {height}");
        #[expect(clippy::cast_possible_truncation, reason = "a table is far below 2^63 hundredths of a millimetre")]
        let high = (height * 100.0_f64).round() as i64;
        assert_eq!(saved(&mut s, &dir), (rows.to_vec(), 4000, high), "height {height}");
    }
}

/// A column that states no width takes what the others leave of the frame's width, at opening and after each new size.
#[test]
fn a_table_with_a_column_that_states_no_width_opens_as_it_is_drawn_after_a_new_size() {
    let table = "<draw:frame draw:layer=\"layout\" draw:name=\"T\" svg:width=\"6cm\" svg:height=\"1cm\" svg:x=\"2cm\" svg:y=\"9cm\">\
<table:table xmlns:table=\"urn:oasis:names:tc:opendocument:xmlns:table:1.0\"><table:table-column table:style-name=\"c2\"/><table:table-column/>\
<table:table-row table:style-name=\"r1\"><table:table-cell table:style-name=\"cell\"/><table:table-cell table:style-name=\"cell\"/></table:table-row></table:table></draw:frame>";
    let dir = Dir::new();
    let mut s = open(&dir, &drawing(table));
    for (width, cells) in [(90.0, [2000, 7000]), (45.0, [2000, 2500]), (60.0, [2000, 4000])] {
        sized(&mut s, Some(width), None);
        let layout = layout_of(&s);
        assert_eq!([layout.cells[2], layout.cells[6]], cells, "width {width}");
        #[expect(clippy::cast_possible_truncation, reason = "a table is far below 2^63 hundredths of a millimetre")]
        let wide = (width * 100.0_f64).round() as i64;
        assert_eq!(saved(&mut s, &dir), (vec![1000], wide, 1000), "width {width}");
    }
}

/// Another drawing scale gives the table another size on paper, at which it is laid out. Back at the first scale it starts from the rows that a save just before would have left.
#[test]
fn v48_another_drawing_scale_lays_the_table_out_at_its_size_on_paper() {
    let scale = |s: &mut Session, drawing: f64| run(s, "page.scale", json!({ "paper": 1.0, "drawing": drawing }));
    let dir = Dir::new();
    let mut s = open(&dir, &letters());
    assert_eq!(cell_heights(&s), [1000, 1000, 2000]);
    scale(&mut s, 2.0);
    // Cells on paper: left, top, width and height of each.
    assert_eq!(layout_of(&s).cells, [0, 0, 2000, 595, 0, 595, 2000, 595, 0, 1190, 2000, 810]);
    assert_eq!((cell_heights(&s), frame_of_table(&s).0), (vec![1190, 1190, 1620], 4000));
    saved_and_opens_the_same(&mut s, &dir);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(cell_heights(&s), [1000, 1000, 2000]);

    let dir = Dir::new();
    let mut s = open(&dir, &letters());
    scale(&mut s, 2.0);
    scale(&mut s, 1.0);
    assert_eq!((cell_heights(&s), frame_of_table(&s).0), (vec![1190, 1190, 1620], 4000));
    assert_eq!(saved(&mut s, &dir), (vec![1190, 1190, 1620], 4000, 4000));
}
