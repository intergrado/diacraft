//! Where the tab stops of a file stand: ODF counts a place from the paragraph's indent, unless the default paragraph style says from the margin, and a row of `Tabs`
//! holds it from the edge of the text. Both ways of reading give the same rows.

use std::ops::ControlFlow;
use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, RowKey, Shape};
use diacraft_odg::{Limits, read_frame, read_parts};

use crate::support::drawing::{Drawing, cell_at, close, cm, num, only, row_cell};

fn style(name: &str, family: &str, parent: &str, properties: &str) -> String {
    let parent = if parent.is_empty() { String::new() } else { format!(r#" style:parent-style-name="{parent}""#) };
    format!(r#"<style:style style:name="{name}" style:family="{family}"{parent}>{properties}</style:style>"#)
}

fn properties(margin: &str, stops: &[&str]) -> String {
    let margin = if margin.is_empty() { String::new() } else { format!(r#" fo:margin-left="{margin}""#) };
    let stops: String = stops.iter().map(|at| format!(r#"<style:tab-stop style:position="{at}"/>"#)).collect();
    let stops = if stops.is_empty() { stops } else { format!("<style:tab-stops>{stops}</style:tab-stops>") };
    format!("<style:paragraph-properties{margin}>{stops}</style:paragraph-properties>")
}

/// A rectangle that names `P` for its text and holds one paragraph of the style `P`, as LibreOffice writes one.
fn named_box() -> &'static str {
    r#"<draw:rect draw:text-style-name="P" svg:width="4cm" svg:height="2cm" svg:x="1cm" svg:y="1cm"><text:p text:style-name="P">a<text:tab/>b</text:p></draw:rect>"#
}

/// The place of the first stop of the shape, read whole and read in parts, which must agree.
#[track_caller]
fn place(drawing: &Drawing) -> f64 {
    let of = |shape: &Shape| num(row_cell(shape, "Tabs", None, 0, "Position0"));
    let whole = of(only(&drawing.read().0));
    let bytes = drawing.bytes();
    let (frame, _) = read_frame(&bytes, &Limits::default()).unwrap();
    let mut shapes: Vec<Arc<Shape>> = Vec::new();
    read_parts(&bytes, &Limits::default(), &frame, 1 << 20, &mut |part| {
        shapes.extend(part.shapes.iter().cloned());
        ControlFlow::Continue(())
    })
    .unwrap();
    close(of(&shapes[0]), whole);
    whole
}

#[test]
fn odg_tab_places_a_stop_of_an_indented_paragraph_stands_as_far_past_the_indent() {
    let indented = Drawing::a4().auto(&style("P", "paragraph", "", &properties("1cm", &["2cm"]))).page(named_box());
    close(place(&indented), cm(3.0));
    let flush = Drawing::a4().auto(&style("P", "paragraph", "", &properties("", &["2cm"]))).page(named_box());
    close(place(&flush), cm(2.0));
}

#[test]
fn odg_tab_places_an_indent_from_a_parent_style_counts_too() {
    let drawing = Drawing::a4()
        .common(&style("Base", "paragraph", "", &properties("1cm", &[])))
        .auto(&style("P", "paragraph", "Base", &properties("", &["2cm"])))
        .page(named_box());
    close(place(&drawing), cm(3.0));
}

#[test]
fn odg_tab_places_a_stop_left_of_the_indent_has_a_negative_place() {
    let drawing = Drawing::a4().auto(&style("P", "paragraph", "", &properties("1cm", &["-0.5cm"]))).page(named_box());
    close(place(&drawing), cm(0.5));
}

#[test]
fn odg_tab_places_the_stops_of_the_graphic_style_and_of_a_style_sheet_count_from_their_indent() {
    let drawing = Drawing::a4()
        .common(&style("Boxes", "graphic", "", &properties("1cm", &["2cm"])))
        .auto(&style("gr1", "graphic", "Boxes", &properties("", &["3cm"])))
        .page(r#"<draw:rect draw:style-name="gr1" svg:width="4cm" svg:height="2cm" svg:x="1cm" svg:y="1cm"><text:p>a</text:p></draw:rect>"#);
    close(place(&drawing), cm(4.0));
    let doc: Document = drawing.read().0;
    let boxes = doc.styles.iter().find(|s| s.name_u.as_deref() == Some("Boxes")).unwrap();
    close(num(cell_at(&boxes.sheet, &CellAddr::in_row("Tabs", None, RowKey::Ix(0), "Position0"))), cm(3.0));
}

#[test]
fn odg_tab_places_count_from_the_margin_where_the_default_paragraph_style_says_so() {
    let from_margin = r#"<style:default-style style:family="paragraph"><style:paragraph-properties text:relative-tab-stop-position="false"/></style:default-style>"#;
    let drawing = Drawing::a4().common(from_margin).auto(&style("P", "paragraph", "", &properties("1cm", &["2cm"]))).page(named_box());
    close(place(&drawing), cm(2.0));
}
