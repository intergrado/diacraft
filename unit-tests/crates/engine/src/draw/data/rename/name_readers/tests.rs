//! The sheets listed for a name are those whose formulas may read a shape by it: among the peers of a shape, or through `Pages[..]`.

use diacraft_doc::{Document, RowKey};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder, StyleBuilder};
use std::sync::Arc;

use super::{Name, NameReaders};
use crate::draw::change_ids::Reader;

fn reading(id: u32, formulas: &[&str]) -> ShapeBuilder {
    let mut shape = ShapeBuilder::new(id);
    for (n, formula) in formulas.iter().enumerate() {
        shape = shape.row_formula("User", None, RowKey::name(&format!("f{n}")), "Value", formula, "0");
    }
    shape
}

/// Page 1: a shape that reads `Door` three times over, a group whose member reads `Door`, a shape that reads `Door.7` and one that reads it through `Pages[Page-1]`. Page 2: one shape
/// that reads it through `Pages[Page-1]`, and one that reads it as a peer. The style reads `Door` both ways.
fn drawing() -> Document {
    let group = ShapeBuilder::new(2).group().child(reading(3, &["Door!Width"]));
    let first = PageBuilder::new()
        .shape(reading(1, &["Door!Width+Door!Height", "Door!PinX"]))
        .shape(group)
        .shape(reading(4, &["'Door.7'!Width"]))
        .shape(reading(5, &["Pages[Page-1]!Door!Width"]));
    let second = PageBuilder::new().shape(reading(1, &["Pages[Page-1]!Door!Width"])).shape(reading(2, &["Door!Width"]));
    let style = StyleBuilder::new().row_formula("User", None, RowKey::name("s"), "Value", "Door!Width+Pages[Page-1]!Door!Width", "0");
    DocBuilder::new().style(9, style).page(1, first).page(2, second).build()
}

/// Each listed sheet as a word: `document`, `style <its place among the styles>`, `page <n>` or `<page>:<path>`. The root style is at place 0, the style of this drawing at place 1.
fn listed(found: &[&Reader]) -> Vec<String> {
    found
        .iter()
        .map(|reader| match reader {
            Reader::Document => "document".to_owned(),
            Reader::Style(at) => format!("style {at}"),
            Reader::Page(page) => format!("page {page}"),
            Reader::Shape(page, path) => format!("{page}:{}", path.iter().map(u32::to_string).collect::<Vec<_>>().join(".")),
        })
        .collect()
}

#[test]
fn a_name_of_the_top_level_lists_the_peers_and_the_sheets_that_name_it_through_its_page() {
    let readers = NameReaders::of(&drawing()).unwrap();
    let whole = [Name::Whole(Arc::from("Door"))];
    // The group's member is no peer of the top level; the style, which no shape holds, names a shape through `Pages[..]` only.
    assert_eq!(listed(&readers.of_names(1, &[], &whole)), ["1:0", "1:3", "2:0", "style 1"]);
    assert_eq!(listed(&readers.of_names(2, &[], &whole)), ["1:3", "2:0", "2:1", "style 1"]);
}

/// A call names a shape as a reference to a cell does, so a sheet that names one only by a call is listed for a rename to follow.
#[test]
fn a_sheet_that_names_a_shape_only_by_a_call_is_listed_too() {
    let page = PageBuilder::new()
        .shape(reading(1, &["LEN(Door!SHAPETEXT(TheText))"]))
        .shape(reading(2, &["DEPENDSON(1,Pages[Page-1]!'Back Door'!SheetRef())"]))
        .shape(reading(3, &["SheetRef()"]));
    let readers = NameReaders::of(&DocBuilder::new().page(1, page).build()).unwrap();
    assert_eq!(listed(&readers.of_names(1, &[], &[Name::Whole(Arc::from("Door"))])), ["1:0"]);
    assert_eq!(listed(&readers.of_names(1, &[], &[Name::Whole(Arc::from("Back Door"))])), ["1:1"]);
}

#[test]
fn a_name_of_a_group_lists_the_members_that_read_it_and_no_sheet_through_a_page() {
    let readers = NameReaders::of(&drawing()).unwrap();
    assert_eq!(listed(&readers.of_names(1, &[1], &[Name::Whole(Arc::from("Door"))])), ["1:1.0"]);
}

#[test]
fn a_whole_name_that_splits_is_listed_both_ways_and_each_sheet_once() {
    let readers = NameReaders::of(&drawing()).unwrap();
    assert_eq!(listed(&readers.of_names(1, &[], &[Name::Whole(Arc::from("Door.7"))])), ["1:2"]);
    assert_eq!(listed(&readers.of_names(1, &[], &[Name::Numbered(Arc::from("Door"), 7)])), ["1:2"]);
    let both = [Name::Whole(Arc::from("Door")), Name::Numbered(Arc::from("Door"), 7)];
    assert_eq!(listed(&readers.of_names(1, &[], &both)), ["1:0", "1:2", "1:3", "2:0", "style 1"]);
}
