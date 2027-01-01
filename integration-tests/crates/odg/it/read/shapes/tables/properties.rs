//! Properties that no vector states: LibreOffice's own graphic properties, words that run down a cell and the three widths of a double line.

use diacraft_doc::Value;
use diacraft_odg::table::VerticalAlign;

use super::support::*;

#[test]
fn the_graphic_properties_of_libreoffices_own_namespace_are_read_alike() {
    let style = r##"<style:style style:name="own" style:family="table-cell"><loext:graphic-properties draw:fill="solid" draw:fill-color="#123456" fo:padding-left="0.5cm" draw:textarea-vertical-align="bottom"/></style:style>"##;
    let table = r#"<table:table><table:table-column/><table:table-row><table:table-cell table:style-name="own"/></table:table-row></table:table>"#;
    let mut drawing = styled().auto(style).page(&framed("4cm", "2cm", table));
    drawing.ns.push_str(r#" xmlns:loext="urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0""#);
    let report = drawing.read().1;
    let g = only(&report);
    assert_eq!(fills(g), ["#123456"]);
    assert_eq!(g.cells.iter().map(|c| (mm(c.margins.left), c.vertical_align)).collect::<Vec<_>>(), [(5.0, VerticalAlign::Bottom)]);
}

#[test]
fn words_written_from_top_to_bottom_turn_the_text_block_of_their_cell() {
    let style = r#"<style:style style:name="down" style:family="table-cell"><style:paragraph-properties style:writing-mode="tb-rl"/></style:style>"#;
    let table = V14.replacen("<table:table-cell>", r#"<table:table-cell table:style-name="down">"#, 1);
    let report = styled().auto(style).page(&framed("4cm", "2cm", &table)).read().1;
    let turned: Vec<_> = only(&report)
        .cells
        .iter()
        .map(|c| c.words.sheet.cell("TextDirection").and_then(|cell| cell.value.as_ref()).and_then(Value::number))
        .collect();
    assert_eq!(turned, [Some(1.0), None, None, None]);
}

#[test]
fn a_double_line_takes_its_three_widths_in_the_order_inner_gap_outer() {
    let style = r##"<style:style style:name="three" style:family="table-cell"><style:paragraph-properties fo:border="none" fo:border-bottom="3pt double #000000" style:border-line-width-bottom="0.02cm 0.03cm 0.04cm"/></style:style>"##;
    let table = r#"<table:table><table:table-column/><table:table-row><table:table-cell table:style-name="three"/></table:table-row></table:table>"#;
    let report = styled().auto(style).page(&framed("4cm", "2cm", table)).read().1;
    // The cell is above its bottom edge, so the inner line is the upper one.
    let expected = sorted(&["#000000 0.35 across 1 0..1 off -0.62", "#000000 0.71 across 1 0..1 off 0.44"]);
    assert_eq!(lines(only(&report)), expected);
}
