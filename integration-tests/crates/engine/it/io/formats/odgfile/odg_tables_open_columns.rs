//! **A new width of a table with a column that states no width**: a save writes the widths the column has, so the width shown is the width the file opens with.
//!
//! Sizes are in hundredths of a millimetre of paper. Each column needs 6 mm, for paddings of 2.5 mm and 1 mm of words.

use diacraft_doc::MemberMark;
use diacraft_engine::Session;
use serde_json::{Value, json};

use super::odg_keptns::{found_in, named_in};
use super::odg_tables_opening::{drawing_with, number, open, shape_named};
use crate::io::check::save_check_misses::parse;
use crate::run;
use crate::support::odg_build::{Dir, Drawing, content_of, open_bytes_in};

/// The namespace of tables.
const TABLE: &str = "urn:oasis:names:tc:opendocument:xmlns:table:1.0";

/// A row style of 1 cm beside those of the area.
const ROW: &str = "<style:style style:name=\"r1\" style:family=\"table-row\"><style:table-row-properties style:row-height=\"1cm\"/></style:style>";

/// Column styles of 5 mm and 6.1 mm, and a cell style that needs 6 mm.
const STYLES: &str = "<style:style style:name=\"five\" style:family=\"table-column\"><style:table-column-properties style:column-width=\"0.5cm\"/></style:style>\
<style:style style:name=\"six\" style:family=\"table-column\"><style:table-column-properties style:column-width=\"0.61cm\"/></style:style>\
<style:style style:name=\"padded\" style:family=\"table-cell\"><style:graphic-properties fo:padding-left=\"0.25cm\" fo:padding-right=\"0.25cm\"/></style:style>";

/// Columns of 5 mm, without a width and of 6.1 mm, one row of empty cells, in a frame of 4 by 1 cm.
fn three() -> Vec<u8> {
    let cell = "<table:table-cell table:style-name=\"padded\"/>";
    let table = format!(
        "<draw:frame draw:style-name=\"gr1\" draw:layer=\"layout\" draw:name=\"T\" svg:width=\"4cm\" svg:height=\"1cm\" svg:x=\"2cm\" svg:y=\"9cm\">\
         <table:table xmlns:table=\"urn:oasis:names:tc:opendocument:xmlns:table:1.0\"><table:table-column table:style-name=\"five\"/><table:table-column/>\
         <table:table-column table:style-name=\"six\"/><table:table-row table:style-name=\"r1\">{cell}{cell}{cell}</table:table-row></table:table></draw:frame>"
    );
    drawing_with(STYLES, &table)
}

/// A column without a width beside columns of 9, 8 and 1 mm, one row of empty cells, in a frame of 4 by 1 cm.
fn four() -> Vec<u8> {
    let style = |name: &str, width: &str| {
        format!(
            "<style:style style:name=\"{name}\" style:family=\"table-column\"><style:table-column-properties style:column-width=\"{width}\"/></style:style>"
        )
    };
    let styles = format!("{STYLES}{}{}{}", style("nine", "0.9cm"), style("eight", "0.8cm"), style("one", "0.1cm"));
    let cell = "<table:table-cell table:style-name=\"padded\"/>";
    let table = format!(
        "<draw:frame draw:style-name=\"gr1\" draw:layer=\"layout\" draw:name=\"T\" svg:width=\"4cm\" svg:height=\"1cm\" svg:x=\"2cm\" svg:y=\"9cm\">\
         <table:table xmlns:table=\"urn:oasis:names:tc:opendocument:xmlns:table:1.0\"><table:table-column/><table:table-column table:style-name=\"nine\"/>\
         <table:table-column table:style-name=\"eight\"/><table:table-column table:style-name=\"one\"/>\
         <table:table-row table:style-name=\"r1\">{cell}{cell}{cell}{cell}</table:table-row></table:table></draw:frame>"
    );
    drawing_with(&styles, &table)
}

/// The width of each cell of the table `T`, and of the table.
fn widths(s: &Session) -> (Vec<i64>, i64) {
    let group = shape_named(s, "T");
    #[expect(clippy::cast_possible_truncation, reason = "a table is far below 2^63 hundredths of a millimetre")]
    let mm = |inches: f64| (inches * 2540.0).round() as i64;
    let cells = group
        .children
        .iter()
        .filter(|member| matches!(member.ext.get().and_then(|data| MemberMark::of(&data.odf)), Some(MemberMark::Cell(_))))
        .map(|member| mm(number(member, "Width")))
        .collect();
    (cells, mm(number(&group, "Width")))
}

fn size(s: &mut Session, mut params: Value) {
    params["ids"] = json!([shape_named(s, "T").id]);
    run(s, "shape.size", params);
}

fn wide(s: &mut Session, mm: f64) {
    size(s, json!({ "width": mm / 25.4 }));
}

/// Saves, checks that the file opens with the widths that are shown, and that a second save writes the same bytes. The widths.
#[track_caller]
fn saved(s: &mut Session, dir: &Dir) -> (Vec<i64>, i64) {
    let shown = widths(s);
    run(s, "file.save", json!({}));
    let bytes = dir.read("t.odg");
    assert_eq!(widths(&open(&Dir::new(), &bytes)), shown, "the file opens with other widths");
    run(s, "file.save", json!({}));
    assert_eq!(dir.read("t.odg"), bytes, "a second save wrote other bytes");
    shown
}

/// Whether the file says `width` of a column.
#[track_caller]
fn states(dir: &Dir, width: &str) {
    let content = content_of(&dir.read("t.odg"));
    assert!(content.contains(&format!("style:column-width=\"{width}\"")), "the file states no column of {width}: {content}");
}

#[test]
fn a_narrower_table_with_a_column_of_no_width_opens_as_wide_as_it_was_shown() {
    let dir = Dir::new();
    let mut s = open(&dir, &three());
    // The columns as they stand in the frame: each a share of it, in proportion to what the rule of the widths gives them.
    assert_eq!(widths(&s), (vec![615, 2769, 615], 4000));
    wide(&mut s, 20.0);
    let (_, width) = saved(&mut s, &dir);
    assert!(width < 2200, "a width near the 20 mm asked for, not {width}");
    states(&dir, "0.890cm");
}

#[test]
fn a_wider_table_with_a_column_of_no_width_opens_as_wide_as_it_was_shown() {
    let dir = Dir::new();
    let mut s = open(&dir, &three());
    wide(&mut s, 90.0);
    assert_eq!(saved(&mut s, &dir), (vec![600, 7798, 602], 9000));
    states(&dir, "7.890cm");
}

/// Each new size starts from the widths that the file holds after the save before it.
#[test]
fn new_sizes_after_saves_of_such_a_table_open_as_they_were_shown() {
    let dir = Dir::new();
    let mut s = open(&dir, &three());
    for width in [20.0, 90.0, 20.0, 40.0] {
        wide(&mut s, width);
        saved(&mut s, &dir);
    }
}

#[test]
fn a_new_height_alone_leaves_the_columns_of_such_a_table() {
    let dir = Dir::new();
    let mut s = open(&dir, &three());
    wide(&mut s, 20.0);
    let shown = widths(&s);
    size(&mut s, json!({ "height": 30.0 / 25.4 }));
    assert_eq!(widths(&s), shown);
    saved(&mut s, &dir);
}

#[test]
fn a_copy_of_such_a_table_opens_as_wide_as_it_was_shown() {
    let dir = Dir::new();
    let mut s = open(&dir, &three());
    wide(&mut s, 20.0);
    let shown = widths(&s);
    let table = shape_named(&s, "T").id;
    run(&mut s, "shape.duplicate", json!({ "ids": [table] }));
    run(&mut s, "shape.delete", json!({ "ids": [table] }));
    run(&mut s, "file.save", json!({}));
    // The copy is the one table of the file, under the name of the first.
    let again = open(&Dir::new(), &dir.read("t.odg"));
    assert_eq!(widths(&again), shown, "the file opens with other widths");
}

/// The columns that state a width take more than the width asked for, so the first column gets no share. A file says no column of no width, and the table still opens as it was shown.
#[test]
fn a_column_that_gets_no_share_of_a_narrow_table_opens_as_it_was_shown() {
    let dir = Dir::new();
    let mut s = open(&dir, &four());
    wide(&mut s, 8.0);
    assert_eq!(saved(&mut s, &dir), (vec![600, 674, 600, 600], 2473));
}

/// The frame `T` of a table of one row of two empty cells, of which one column element stands: `open_element` is the table's start tag, `prefix` names its elements (`""` for none), and `row` is the attributes written on the row's start tag.
fn one_column(open_element: &str, prefix: &str, row: &str) -> String {
    format!(
        "<draw:frame draw:style-name=\"gr1\" draw:layer=\"layout\" draw:name=\"T\" svg:width=\"4cm\" svg:height=\"1cm\" svg:x=\"2cm\" svg:y=\"9cm\">{open_element}\
         <{prefix}table-column/><{prefix}table-row{row}><{prefix}table-cell/><{prefix}table-cell/></{prefix}table-row></{prefix}table></draw:frame>"
    )
}

/// Saves, checks that each name of the part is bound and that the file opens with the widths shown, and that a second save writes the same bytes. Gives the content of the file.
#[track_caller]
fn saved_bound(s: &mut Session, dir: &Dir, what: &str) -> String {
    let shown = widths(s);
    run(s, "file.save", json!({}));
    let bytes = dir.read("t.odg");
    let content = content_of(&bytes);
    let found = found_in(&parse(&content));
    assert!(found.iter().all(|element| element.attrs.iter().all(|(ns, ..)| !ns.starts_with('?'))), "{what}: a prefix that nothing binds: {content}");
    assert_eq!(widths(&open(&Dir::new(), &bytes)), shown, "{what}: the file opens with other widths");
    run(s, "file.save", json!({}));
    assert_eq!(dir.read("t.odg"), bytes, "{what}: a second save wrote other bytes");
    content
}

#[test]
fn a_column_added_to_a_table_in_the_default_namespace_declares_a_prefix_and_opens_with_its_width() {
    let dir = Dir::new();
    let table = one_column(&format!("<table xmlns=\"{TABLE}\">"), "", "");
    let mut s = open(&dir, &drawing_with("", &table));
    wide(&mut s, 90.0);
    let content = saved_bound(&mut s, &dir, "the default namespace");
    let found = found_in(&parse(&content));
    let columns = named_in(&found, TABLE, "table-column");
    assert_eq!(columns.len(), 2, "{content}");
    assert!(
        columns.iter().all(|column| column.attrs.iter().any(|(ns, local, _)| ns == TABLE && local == "style-name")),
        "a column without its style name in the namespace of tables: {content}"
    );
}

#[test]
fn a_column_added_to_a_table_that_binds_its_namespace_to_t_uses_t() {
    let cases = [
        ("the elements under t", format!("<t:table xmlns:t=\"{TABLE}\">"), "t:", " t:style-name=\"r1\""),
        ("the elements in the default namespace", format!("<table xmlns=\"{TABLE}\" xmlns:t=\"{TABLE}\">"), "", " t:style-name=\"r1\""),
    ];
    for (what, open_element, prefix, row) in cases {
        let dir = Dir::new();
        let table = one_column(&open_element, prefix, row);
        let mut s = open(&dir, &drawing_with(ROW, &table));
        wide(&mut s, 90.0);
        let content = saved_bound(&mut s, &dir, what);
        let found = found_in(&parse(&content));
        let columns = named_in(&found, TABLE, "table-column");
        assert_eq!(columns.len(), 2, "{what}: {content}");
        assert!(
            columns.iter().all(|column| column.attrs.iter().any(|(ns, local, _)| ns == TABLE && local == "style-name")),
            "{what}: a column without its style name in the namespace of tables: {content}"
        );
        // (The two columns are as wide as each other and name one style, the added one as the file's.)
        assert_eq!(content.matches(&format!("<{prefix}table-column t:style-name=\"co1\"/>")).count(), 2, "{what}: {content}");
    }
}

#[test]
fn a_column_added_to_a_table_with_the_usual_prefix_is_written_as_before() {
    let dir = Dir::new();
    let table = one_column(&format!("<table:table xmlns:table=\"{TABLE}\">"), "table:", " table:style-name=\"r1\"");
    let mut s = open(&dir, &drawing_with(ROW, &table));
    wide(&mut s, 90.0);
    let content = saved_bound(&mut s, &dir, "the usual prefix");
    assert!(
        content.contains("<table:table-column table:style-name=\"co1\"/><table:table-column table:style-name=\"co1\"/>"),
        "the column elements are not those written before: {content}"
    );
    assert!(!content.contains("xmlns:table1") && !content.contains("table1:"), "a declaration was added: {content}");
}

#[test]
fn a_column_added_to_a_flat_table_in_the_default_namespace_declares_its_prefix() {
    crate::share_the_bundled_faces();
    let dir = Dir::new();
    let table = one_column(&format!("<table xmlns=\"{TABLE}\">"), "", "");
    let drawing = Drawing::new().common(ROW).page(&table);
    let mut s = open_bytes_in(&dir, "t.fodg", &drawing.flat_bytes());
    wide(&mut s, 90.0);
    let shown = widths(&s);
    run(&mut s, "file.save", json!({}));
    let bytes = dir.read("t.fodg");
    let content = String::from_utf8(bytes.clone()).expect("the flat file");
    let found = found_in(&parse(&content));
    assert!(found.iter().all(|element| element.attrs.iter().all(|(ns, ..)| !ns.starts_with('?'))), "a prefix that nothing binds: {content}");
    let columns = named_in(&found, TABLE, "table-column");
    assert_eq!(columns.len(), 2, "{content}");
    assert!(
        columns.iter().all(|column| column.attrs.iter().any(|(ns, local, _)| ns == TABLE && local == "style-name")),
        "a column without its style name in the namespace of tables: {content}"
    );
    assert_eq!(widths(&open_bytes_in(&Dir::new(), "t.fodg", &bytes)), shown, "the flat file opens with other widths");
    run(&mut s, "file.save", json!({}));
    assert_eq!(dir.read("t.fodg"), bytes, "a second save wrote other bytes");
}
