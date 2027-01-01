//! The fill, paddings, vertical place and letters of a cell: the styles of the cell, of its row or column, and of the template.

use diacraft_odg::table::{Grid, GridCell, VerticalAlign};

use super::support::*;

/// `left, top, right, bottom` in millimetres.
fn margins(cell: &GridCell) -> [f64; 4] {
    [mm(cell.margins.left), mm(cell.margins.top), mm(cell.margins.right), mm(cell.margins.bottom)]
}

/// The values of the `name` cell of every `Character` row of a cell's words: numbers to four places, text in lower case.
fn character(cell: &GridCell, name: &str) -> Vec<String> {
    cell.words
        .sheet
        .sections
        .iter()
        .filter(|section| section.name.as_str() == "Character")
        .flat_map(|section| section.rows.iter())
        .filter_map(|row| row.cells.get(name).and_then(|c| c.value.as_ref()))
        .map(|value| value.number().map_or_else(|| value.text().to_lowercase(), |n| format!("{n:.4}")))
        .collect()
}

/// The fills of a grid of `columns` columns, row by row.
fn in_rows(grid: &Grid, columns: usize) -> Vec<Vec<String>> {
    fills(grid).chunks(columns).map(<[String]>::to_vec).collect()
}

#[test]
fn v5_the_parts_of_a_template_in_the_order_first_row_last_row_columns_bands_body() {
    let g = grid("8cm", "4cm", V5);
    let expected = [
        ["#a00000", "#a00000", "#a00000", "#a00000"],
        ["#00a000", "#c0c0ff", "#c0c0ff", "#00b000"],
        ["#00a000", "#8080ff", "#8080ff", "#00b000"],
        ["#b00000", "#b00000", "#b00000", "#b00000"],
    ];
    assert_eq!(in_rows(&g, 4), expected);
}

#[test]
fn a_part_that_is_not_switched_on_leaves_the_body_style() {
    let switched_off = V5.replace("-styles=\"true\"", "-styles=\"false\"");
    assert_eq!(fills(&grid("8cm", "4cm", &switched_off)), ["#dddddd"; 16]);
}

#[test]
fn v6_the_cells_own_style_wins_over_the_rows_default_and_that_over_the_columns() {
    let g = grid("6cm", "2cm", V6);
    assert_eq!(in_rows(&g, 3), [["#ff0000", "#00ff00", "#00ff00"], ["#ff0000", "#0000ff", "#0000ff"]]);
}

#[test]
fn a_common_style_that_a_cell_names_is_taken() {
    let table = V14.replacen("<table:table-cell>", r#"<table:table-cell table:style-name="head">"#, 1);
    assert_eq!(fills(&grid("4cm", "2cm", &table)).first().map(String::as_str), Some("#a00000"));
}

#[test]
fn a_template_named_as_older_files_name_it_is_found() {
    let older = r#"<table:table-template text:style-name="older"><table:body text:style-name="red"/></table:table-template>"#;
    let table = V1.replace(r#"table:template-name="plain""#, r#"table:template-name="older""#);
    let report = styled().common(older).page(&framed("7cm", "3cm", &table)).read().1;
    assert_eq!(fills(only(&report)), ["#ff0000"; 4]);
}

#[test]
fn v11_paddings_of_the_cell_and_the_vertical_place_of_the_words() {
    let g = grid("9cm", "2cm", V11);
    let got: Vec<_> = g.cells.iter().map(|c| (margins(c), c.vertical_align)).collect();
    assert_eq!(
        got,
        [([1.0, 1.0, 1.0, 1.0], VerticalAlign::Middle), ([1.0, 1.0, 5.0, 3.0], VerticalAlign::Bottom), ([4.0, 6.0, 1.0, 1.0], VerticalAlign::Top),]
    );
}

#[test]
fn v12_paragraphs_and_spans_over_the_letters_of_the_cells_style() {
    let g = grid("8cm", "2cm", V12);
    assert_eq!(all_words(&g), ["one\ntwo", "one two"]);
    let Some(second) = g.cells.get(1) else { panic!("two cells") };
    assert!(character(second, "Size").contains(&"0.2222".to_owned()), "16 pt from the cell's style: {:?}", character(second, "Size"));
    assert!(character(second, "Color").contains(&"#ff0000".to_owned()), "red from the span: {:?}", character(second, "Color"));
}

#[test]
fn v13_a_cell_style_that_says_all_in_its_table_cell_properties() {
    let g = grid("6cm", "2cm", V13);
    assert_eq!(fills(&g), ["#ffcc99", "#ffcc99"]);
    assert!(g.cells.iter().all(|c| margins(c) == [3.0, 3.0, 3.0, 3.0] && c.vertical_align == VerticalAlign::Middle));
    let expected = sorted(&[
        "#99ccff 2.80 across 0 0..2",
        "#99ccff 2.80 across 1 0..2",
        "#99ccff 2.80 down 0 0..1",
        "#99ccff 2.80 down 1 0..1",
        "#99ccff 2.80 down 2 0..1",
    ]);
    assert_eq!(lines(&g), expected);
}

#[test]
fn v14_a_table_without_a_template_or_a_style_has_the_defaults() {
    let g = grid("4cm", "2cm", V14);
    assert_eq!(fills(&g), ["#729fcf"; 4]);
    assert!(g.cells.iter().all(|c| margins(c) == [2.5, 1.25, 2.5, 1.25]));
    assert!(g.pens.is_empty());
    let Some(first) = g.cells.first() else { panic!("four cells") };
    assert!(character(first, "Size").contains(&"0.2500".to_owned()), "18 pt: {:?}", character(first, "Size"));
}

#[test]
fn the_template_name_default_stands_for_black_lines_and_no_fill() {
    let table = V14.replace("<table:table>", r#"<table:table table:template-name="default">"#);
    let g = grid("4cm", "2cm", &table);
    assert_eq!(fills(&g), ["-"; 4]);
    assert!(g.cells.iter().all(|c| margins(c) == [1.0, 1.0, 1.0, 1.0]));
    assert_eq!(g.pens.iter().map(|p| (p.colour.to_lowercase(), mm(p.width))).collect::<Vec<_>>(), [("#000000".to_owned(), 0.26)]);
}

#[test]
fn v16_the_words_of_a_cell_are_one_paragraph_whatever_its_width() {
    assert_eq!(all_words(&grid("4cm", "1cm", V16)), ["one two three four five six seven"]);
}

#[test]
fn v18_an_opacity_and_a_background_colour() {
    assert_eq!(fills(&grid("4cm", "1cm", V18)), ["#ff0000@0.60", "#ffcc99"]);
}

#[test]
fn a_cell_with_a_gradient_is_solid_in_its_fill_colour_and_the_report_counts_the_cells() {
    let gradient = r##"<style:style style:name="grad" style:family="table-cell"><style:graphic-properties draw:fill="gradient" draw:fill-gradient-name="g" draw:fill-color="#112233"/></style:style>"##;
    let table = V1.replace("<table:table-cell>", r#"<table:table-cell table:style-name="grad">"#);
    let report = styled().auto(gradient).page(&framed("7cm", "3cm", &table)).read().1;
    assert_eq!(fills(only(&report)), ["#112233", "#112233", "#112233", "#dddddd"]);
    assert_eq!(report.warned("table_fill"), 3);
}
