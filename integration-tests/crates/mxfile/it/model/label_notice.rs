//! The notice of cut labels (`drawio_label_too_long`) counts a shape once, however many passes of the read cut its text: the read of the label, the tooltip, and what a page's
//! fields show once the last page is read.

use diacraft_mxfile::{Limits, Read};

use crate::model::mapping_vectors::shapes_model::warning;
use crate::model::text_vectors::object;

/// A wrapper `id` of the label `label`, with placeholders on and the attributes `more`.
fn cell(id: &str, label: &str, more: &str) -> String {
    object(id, &format!("label=\"{label}\" placeholders=\"1\" {more}"), "", "1", 0.0, 0.0, 100.0, 40.0)
}

/// A file whose page "Back" holds `cells` and is the background of the page "Frontispiece", read with labels of at most `cap` bytes. A field that shows the page's name shows
/// "Frontispiece", which is longer than "Back".
fn read_behind(cells: &str, cap: usize) -> Read {
    let page = |name: &str, settings: &str, cells: &str| {
        format!(
            "<diagram id=\"{name}\" name=\"{name}\"><mxGraphModel {settings}><root><mxCell id=\"0\"/><mxCell id=\"1\" parent=\"0\"/>{cells}</root></mxGraphModel></diagram>"
        )
    };
    let over = "backgroundImage=\"{&quot;src&quot;:&quot;data:page/id,Back&quot;}\"";
    let xml = format!("<mxfile>{}{}</mxfile>", page("Back", "", cells), page("Frontispiece", over, ""));
    let limits = Limits { max_label_bytes: cap, ..Limits::default() };
    diacraft_mxfile::read(xml.as_bytes(), &limits).unwrap_or_else(|e| panic!("refused: {e:?}"))
}

fn counted(read: &Read) -> u64 {
    warning(read, "drawio_label_too_long").0
}

#[test]
fn a_label_cut_when_read_and_again_for_a_page_field_is_one_shape() {
    let one = read_behind(&cell("t", "%page%aaaaaaaaaa", ""), 10);
    assert_eq!(counted(&one), 1, "{:?}", warning(&one, "drawio_label_too_long").1);
    let two = read_behind(&format!("{}{}", cell("t", "%page%aaaaaaaaaa", ""), cell("u", "%page%bbbbbbbbbb", "")), 10);
    assert_eq!(counted(&two), 2, "two shapes are two");
}

#[test]
fn a_label_that_its_placeholders_overfill_and_a_page_field_cuts_again_is_one_shape() {
    let read = read_behind(&cell("t", "%page%%p%", "p=\"xxxxxxxxxxxxxxxx\""), 12);
    assert_eq!(counted(&read), 1, "{:?}", warning(&read, "drawio_label_too_long").1);
}

#[test]
fn a_shape_whose_tooltip_and_label_are_both_cut_is_one_shape() {
    let read = read_behind(&cell("t", "aaaaaaaaaaaaaaaaaaaa", "tooltip=\"%p%%p%\" p=\"xxxxxxxxxx\""), 12);
    assert_eq!(counted(&read), 1, "{:?}", warning(&read, "drawio_label_too_long").1);
}
