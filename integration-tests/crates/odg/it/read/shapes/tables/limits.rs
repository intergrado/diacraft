//! The limits of a table, what is not drawn in a cell, and the places a table can stand.

use diacraft_doc::Shape;
use diacraft_odg::{Limits, read};

use super::support::*;
use crate::package::flat::Flat;
use crate::write::package::write_picture::save;
use crate::write::plan::write_core::part;

/// A table of `rows` rows of one cell each, and `columns` columns, that repeats one row.
fn repeated(columns: usize, rows: u64) -> String {
    let columns = r#"<table:table-column table:style-name="c2"/>"#.repeat(columns);
    format!(r#"<table:table>{columns}<table:table-row table:number-rows-repeated="{rows}"><table:table-cell/></table:table-row></table:table>"#)
}

/// The drawing of one page with a frame for each table.
fn drawn_with(tables: &[String], limits: &Limits) -> (diacraft_doc::Document, diacraft_odg::ReadReport) {
    let frames: String = tables.iter().map(|table| framed("4cm", "2cm", table)).collect();
    match read(&styled().page(&frames).bytes(), limits) {
        Ok(done) => done,
        Err(e) => panic!("the drawing did not read: {} ({e})", e.class()),
    }
}

/// A frame of 4 cm by 2 cm that holds `table` and no picture.
fn unpictured(table: &str) -> String {
    format!(r#"<draw:frame draw:layer="layout" svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="2cm">{table}</draw:frame>"#)
}

/// `shape` and every shape of the groups in it.
fn all<'a>(shape: &'a Shape, out: &mut Vec<&'a Shape>) {
    out.push(shape);
    for child in shape.children.iter() {
        all(child, out);
    }
}

#[test]
fn v27_a_table_past_the_limit_or_with_no_place_stays_the_object_of_its_frame() {
    let too_large = [
        repeated(1, 2_147_483_647),
        r#"<table:table><table:table-column table:number-columns-repeated="100000"/><table:table-row><table:table-cell/></table:table-row></table:table>"#.to_owned(),
        r#"<table:table><table:table-column/><table:table-row><table:table-cell table:number-columns-repeated="2147483647"/></table:table-row></table:table>"#.to_owned(),
        repeated(1, 5_001),
    ];
    for table in too_large {
        let (doc, report) = styled().page(&unpictured(&table)).read();
        assert!(report.tables.is_empty(), "{table}");
        assert_eq!((report.warned("table_too_large"), report.object_placeholders), (1, 1), "{table}");
        assert_eq!(doc.pages.get(0).map(|p| p.shapes.len()), Some(1), "{table}");
    }
    let no_row = "<table:table><table:table-column/></table:table>".to_owned();
    let (_, report) = styled().page(&unpictured(&no_row)).read();
    assert_eq!((report.tables.len(), report.warned("table_too_large")), (0, 0));
}

#[test]
fn a_table_of_as_many_places_as_the_limit_is_drawn() {
    let (_, report) = drawn_with(&[repeated(1, 5_000)], &Limits::default());
    let grid = only(&report);
    assert_eq!((grid.rows.shown.len(), grid.cells.len()), (5_000, 5_000));
}

#[test]
fn v27_a_span_past_the_edge_of_a_table_of_two_columns_counts_as_one() {
    let table = r#"<table:table><table:table-column/><table:table-column/><table:table-row><table:table-cell table:number-columns-spanned="2147483647"/></table:table-row></table:table>"#;
    let g = grid("4cm", "2cm", table);
    assert_eq!(places(&g), [(0, 0, 1, 1), (0, 1, 1, 1)]);
}

#[test]
fn the_tables_of_a_drawing_stop_at_the_drawings_limit_and_a_smaller_one_still_fits() {
    let limits = Limits { max_drawing_table_cells: 5, ..Limits::default() };
    let (_, report) = drawn_with(&[repeated(1, 3), repeated(1, 3), repeated(1, 2)], &limits);
    assert_eq!(report.tables.iter().map(|t| t.grid.cells.len()).collect::<Vec<_>>(), [3, 2]);
    assert_eq!(report.warned("table_past_drawing_limit"), 1);
}

#[test]
fn the_limit_of_one_table_counts_places_not_cells() {
    let limits = Limits { max_table_cells: 3, ..Limits::default() };
    let merged = r#"<table:table><table:table-column/><table:table-column/><table:table-row><table:table-cell table:number-columns-spanned="2" table:number-rows-spanned="2"/><table:covered-table-cell/></table:table-row><table:table-row><table:covered-table-cell/><table:covered-table-cell/></table:table-row></table:table>"#;
    let (_, report) = drawn_with(&[merged.to_owned()], &limits);
    assert_eq!((report.tables.len(), report.warned("table_too_large")), (0, 1));
}

#[test]
fn a_table_inside_a_cell_is_not_drawn_and_is_told() {
    let inner =
        "<table:table><table:table-column/><table:table-row><table:table-cell><text:p>in</text:p></table:table-cell></table:table-row></table:table>";
    let outer = format!(
        "<table:table><table:table-column/><table:table-row><table:table-cell><text:p>out</text:p>{inner}</table:table-cell></table:table-row></table:table>"
    );
    let report = report_of("4cm", "2cm", &outer);
    let g = only(&report);
    assert_eq!((all_words(g), g.left_out.tables_in_cells), (vec!["out".to_owned()], 1));
    assert_eq!(report.warned("table_in_cell"), 1);
}

#[test]
fn a_drawing_element_inside_a_cell_is_not_drawn_and_is_told() {
    let table = r#"<table:table><table:table-column/><table:table-row><table:table-cell><text:p>a</text:p><draw:rect svg:x="0cm" svg:y="0cm" svg:width="1cm" svg:height="1cm"/></table:table-cell></table:table-row></table:table>"#;
    let report = report_of("4cm", "2cm", table);
    let g = only(&report);
    assert_eq!((all_words(g), g.left_out.shapes_in_cells), (vec!["a".to_owned()], 1));
    assert_eq!(report.warned("shape_in_cell"), 1);
}

#[test]
fn a_table_is_drawn_from_its_cells_only_when_it_is_the_first_child_of_its_frame() {
    let picture_first = framed("7cm", "3cm", "").replace("</draw:frame>", &format!("{V1}</draw:frame>"));
    let report = styled().page(&picture_first).read().1;
    assert!(report.tables.is_empty());
}

#[test]
fn a_table_in_a_group_names_its_object_shape() {
    let group = format!(r#"<draw:g>{}<draw:rect svg:x="9cm" svg:y="1cm" svg:width="1cm" svg:height="1cm"/></draw:g>"#, framed("7cm", "3cm", V1));
    let (doc, report) = styled().page(&group).read();
    let [table] = report.tables.as_slice() else { panic!("one table: {}", report.tables.len()) };
    let Some(page) = doc.pages.iter().find(|p| p.id == table.page) else { panic!("no page {}", table.page) };
    let mut shapes = Vec::new();
    for shape in page.shapes.iter() {
        all(shape, &mut shapes);
    }
    assert!(shapes.iter().any(|s| s.id == table.shape), "no shape {}", table.shape);
}

#[test]
fn a_table_on_a_master_page_names_the_background_page() {
    let mut drawing = styled().page("");
    drawing.masters = drawing
        .masters
        .replace(r#"style:page-layout-name="PM1"/>"#, &format!(r#"style:page-layout-name="PM1">{}</style:master-page>"#, framed("7cm", "3cm", V1)));
    let (doc, report) = drawing.read();
    let [table] = report.tables.as_slice() else { panic!("one table: {}", report.tables.len()) };
    assert!(doc.pages.iter().any(|p| p.id == table.page && p.background), "the table stands on the background page");
}

#[test]
fn a_table_in_a_flat_drawing_is_read_alike() {
    let drawing = styled().page(&framed("7cm", "3cm", V1));
    let (_, report) = match read(&Flat::of(&drawing).bytes(), &Limits::default()) {
        Ok(done) => done,
        Err(e) => panic!("the flat drawing did not read: {e}"),
    };
    assert_eq!(all_words(only(&report)), ["Ab", "Cd", "Ef", ""]);
}

#[test]
fn opening_a_drawing_with_a_table_changes_nothing_in_the_file() {
    let bytes = styled().page(&framed("7cm", "3cm", V1)).bytes();
    let (doc, report) = match read(&bytes, &Limits::default()) {
        Ok(done) => done,
        Err(e) => panic!("the drawing did not read: {e}"),
    };
    assert_eq!(report.tables.len(), 1);
    let written = save(&doc, &bytes, &report.index).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(part(&written.bytes, "content.xml"), part(&bytes, "content.xml"));
}

/// Attributes that nothing reads, to make an element weigh what a hostile file makes it weigh.
fn padding(count: usize) -> String {
    (0..count).map(|i| format!(r#" table:pad{i}="1""#)).collect()
}

fn items(table: &str) -> u64 {
    report_of("20cm", "5cm", table).work.items
}

#[test]
fn a_covered_cell_that_a_repeat_puts_under_many_places_is_charged_each_time_it_is_read() {
    let row = |words: &str| {
        format!(
            r#"<table:table><table:table-column table:number-columns-repeated="101"/><table:table-row><table:table-cell table:number-columns-spanned="101"/><table:covered-table-cell table:number-columns-repeated="100"{}>{words}</table:covered-table-cell></table:table-row></table:table>"#,
            padding(1000)
        )
    };
    let read = items(&row("<text:p>x</text:p>"));
    assert!(read >= 100 * 1000, "{read}");
    let looked_through_once = items(&row("<text:p/>"));
    assert!(looked_through_once < 100 * 1000, "{looked_through_once}");
}

#[test]
fn a_cell_that_repeats_the_words_of_another_is_charged_for_holding_them_again() {
    let row = |count: usize| {
        format!(
            r#"<table:table><table:table-column table:number-columns-repeated="{count}"/><table:table-row><table:table-cell table:number-columns-repeated="{count}">{}</table:table-cell></table:table-row></table:table>"#,
            "<text:p/>".repeat(100)
        )
    };
    let (once, often) = (items(&row(1)), items(&row(101)));
    assert!(often - once >= 100 * 100, "{once} {often}");
}
