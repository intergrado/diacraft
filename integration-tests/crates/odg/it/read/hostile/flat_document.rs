//! Hostile forms of the element that holds, in a flat drawing, what a package keeps in DiaCraft's document file: repeated, nested, of another version, with
//! items that name nothing, with very many items, and with data past a cap of the model. The drawing opens from its markup, or is refused at a cap, and what is left out is counted.

use std::sync::Arc;

use diacraft_doc::data_sets::{Column, Key, MAX_DATA_ROWS, NewDataSet};
use diacraft_doc::{DIACRAFT_URN, Document};
use diacraft_odg::{Limits, OdgError, ReadReport, read};

use crate::package::flat::Flat;
use crate::package::flat_write::{save, text_of, three};
use crate::write::plan::write_core::open_bytes;

/// The element of the version `version` that holds `items`.
fn element(version: &str, items: &str) -> String {
    format!(r#"<diacraft:document xmlns:diacraft="{DIACRAFT_URN}" version="{version}">{items}</diacraft:document>"#)
}

/// The flat drawing whose last child is `tail`.
fn with(tail: &str) -> Flat {
    let mut flat = three();
    flat.tail = tail.to_owned();
    flat
}

/// The item of a data set called `name` of one row, as a save writes it.
fn data_set(name: &str) -> String {
    let mut o = open_bytes(three().bytes());
    let columns = vec![Column::new("ID", "_VisDM_ID")];
    let rows = vec![vec![Some(Box::from("1"))]];
    let new = NewDataSet { name: name.to_owned(), source: None, columns, rows, key: Key::RowOrder, time_refreshed: None };
    Arc::make_mut(&mut o.doc.data_sets).add(new).unwrap();
    let text = text_of(&save(&o.doc, &o.bytes, &o.index).unwrap().bytes);
    let from = text.find("<diacraft:vsdx ").unwrap();
    text[from..text.rfind("</diacraft:document>").unwrap()].to_owned()
}

fn names(doc: &Document) -> Vec<&str> {
    doc.data_sets.iter().map(|set| set.name()).collect()
}

/// How many warnings the read of the drawing without the element gives.
fn plain_warnings() -> usize {
    three().read().1.warnings.len()
}

/// The pages and shapes are those of the markup, whatever the element holds.
fn opened(flat: &Flat) -> (Document, ReadReport) {
    let (doc, report) = flat.read();
    assert_eq!((doc.pages.len(), doc.pages.get(0).unwrap().shapes.len()), (1, 3));
    (doc, report)
}

#[test]
fn of_two_elements_the_first_is_read_and_a_save_never_leaves_the_second_in_its_place() {
    let two = with(&format!("{}\n {}", element("2", &data_set("first")), element("2", &data_set("second"))));
    let (doc, report) = opened(&two);
    assert_eq!((names(&doc), report.warned("extension_repeated")), (vec!["first"], 1));
    // With the first one's data taken away, the second is not read in its stead.
    let mut o = open_bytes(two.bytes());
    o.doc.data_sets = Arc::default();
    let saved = save(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
    let (doc, _) = read(&saved.bytes, &Limits::default()).unwrap();
    assert!(doc.data_sets.is_unused());
    assert!(text_of(&saved.bytes).contains(r#"name="second""#), "a second element is not DiaCraft's to take out");
}

#[test]
fn an_element_in_an_element_or_in_the_body_is_not_read() {
    let nested = with(&element("2", &element("2", &data_set("deep"))));
    assert!(opened(&nested).0.data_sets.is_unused());
    let mut in_the_body = three();
    in_the_body.body = in_the_body.body.replacen("</office:drawing>", &format!("</office:drawing>{}", element("2", &data_set("body"))), 1);
    assert!(opened(&in_the_body).0.data_sets.is_unused());
}

#[test]
fn an_element_of_another_version_is_said_and_not_read() {
    for version in ["99", "1", "", "2 "] {
        let (doc, report) = opened(&with(&element(version, &data_set("later"))));
        assert!(doc.data_sets.is_unused(), "{version:?}");
        assert_eq!((report.warned("diacraft_version"), report.kept("flat_document"), report.carry.items), (1, 1, 0), "{version:?}");
    }
}

/// The element may have its prefix from the root of the drawing, and any prefix.
#[test]
fn the_prefix_of_the_element_may_be_bound_on_the_root() {
    let mut flat = with(&format!(r#"<x:document version="2">{}</x:document>"#, data_set("a").replace("diacraft:vsdx", "x:vsdx")));
    flat.root = flat.root.replacen("<office:document ", &format!(r#"<office:document xmlns:x="{DIACRAFT_URN}" "#), 1);
    assert_eq!(names(&opened(&flat).0), ["a"]);
}

#[test]
fn an_item_for_a_page_or_a_style_that_is_not_there_is_dropped_without_a_word() {
    let items = r#"<diacraft:vsdx of="page" name="Nowhere"><diacraft:page/></diacraft:vsdx><diacraft:vsdx of="style" name="None"><diacraft:style/></diacraft:vsdx>"#;
    let (_, report) = opened(&with(&element("2", items)));
    assert_eq!((report.carry.items, report.carry.gone, report.carry.kept), (2, 2, 0));
    assert_eq!(report.warnings.len(), plain_warnings(), "{:?}", report.warnings);
}

/// A part names an entry of a package, and a flat drawing has none: the part is left out and said, and nothing is made of it.
#[test]
fn a_part_whose_bytes_are_an_entry_of_a_package_is_left_out() {
    let parts = r#"<diacraft:vsdx of="parts"><diacraft:document xmlns:diacraft="urn:app.diacraft:extension"><diacraft:blob id="0" path="DiaCraft/blob0.bin" size="4" stamp="00"/></diacraft:document></diacraft:vsdx>"#;
    let (doc, report) = opened(&with(&element("2", parts)));
    assert!(doc.parts.is_empty());
    assert!(report.carry.left_out > 0 && report.warnings.len() > plain_warnings(), "{:?}", report.warnings);
}

/// 100,000 items are read in order of their number: each of a page that is not there is gone, those of one kind that stands once are ambiguous together, and a lower cap refuses the drawing.
#[test]
fn a_hundred_thousand_items_are_counted_or_refused_at_a_cap() {
    let many = |item: &dyn Fn(usize) -> String| with(&element("2", &(0..100_000).map(item).collect::<String>()));
    let gone = many(&|n| format!(r#"<diacraft:vsdx of="page" name="q{n}"/>"#));
    let (_, report) = opened(&gone);
    assert_eq!((report.carry.items, report.carry.gone), (100_000, 100_000));
    let twice = many(&|_| r#"<diacraft:vsdx of="data-recordsets"/>"#.to_owned());
    let (doc, report) = opened(&twice);
    assert!(doc.data_sets.is_unused());
    assert_eq!((report.carry.left_out, report.warned("diacraft_item_ambiguous")), (100_000, 1));
    let low = Limits { max_items: 50_000, ..Limits::default() };
    assert!(matches!(read(&gone.bytes(), &low), Err(OdgError::Limit { .. })));
}

/// A data set of more rows than a drawing holds is damaged as a whole: it is left out with a word and never cut short.
#[test]
fn a_data_set_past_the_cap_on_rows_is_left_out_whole() {
    let item = data_set("costs");
    let from = item.find("<diacraft:data-row").expect("a row");
    let to = from + item[from..].find("/>").expect("a row is one empty element") + "/>".len();
    let row = &item[from..to];
    let rows: String = (1..=MAX_DATA_ROWS + 1).map(|n| row.replacen("id=\"1\"", &format!("id=\"{n}\""), 1)).collect();
    let (doc, report) = opened(&with(&element("2", &item.replacen(row, &rows, 1))));
    assert!(doc.data_sets.is_unused());
    assert_eq!((report.carry.left_out, report.carry.kept), (1, 0), "{:?}", report.warnings);
    assert_eq!(report.warnings.len(), plain_warnings() + 1, "{:?}", report.warnings);
}
