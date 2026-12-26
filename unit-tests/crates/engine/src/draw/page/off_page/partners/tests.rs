use std::sync::Arc;

use diacraft_doc::{Document, Owner, RowKey};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::Partners;
use crate::draw::worked::Worked;
use crate::tally::draw as tally;

/// The call that asks for the other text to follow.
const CALL: &str = r#"RUNADDONWARGS("OPC","/CMD=3")"#;

/// A shape with a row `User.DiaCraftTwin` that holds `twin`.
fn twin(id: u32, twin: &str) -> ShapeBuilder {
    ShapeBuilder::new(id).row_cell("User", None, RowKey::name("DiaCraftTwin"), "Value", twin)
}

/// A shape with the three rows of the other form, and the call in its `TheText` cell.
fn reference(id: u32, own: &str, page: &str, other: &str) -> ShapeBuilder {
    let row = |shape: ShapeBuilder, name: &str, value: &str| shape.row_cell("User", None, RowKey::name(name), "Value", value);
    let shape = ShapeBuilder::new(id).formula("TheText", CALL, "0");
    row(row(row(shape, "OPCShapeID", own), "OPCDPageID", page), "OPCDShapeID", other)
}

/// A drawing whose pages 1, 2, ... hold one shape each.
fn drawing(shapes: Vec<ShapeBuilder>) -> Document {
    let mut doc = DocBuilder::new();
    for (page, shape) in (1..).zip(shapes) {
        doc = doc.page(page, PageBuilder::new().shape(shape));
    }
    doc.build()
}

/// Gives the page `page` the unique id `page_id` and its only shape `shape_id`.
fn name(doc: &mut Document, page: u32, page_id: &str, shape_id: &str) {
    crate::draw::shape_mut(doc, page, &[0]).unwrap().raw.push("UniqueID", shape_id);
    let at = doc.pages.iter().position(|held| held.id == page).unwrap();
    let page = Arc::make_mut(doc.pages.get_mut(at).unwrap());
    Arc::make_mut(&mut page.sheet).raw.push("UniqueID", page_id);
}

/// Two shapes on two pages that are a pair by unique ids.
fn reference_pair() -> Document {
    let mut doc = drawing(vec![reference(1, "{A}", "{P2}", "{B}"), reference(1, "{B}", "{P1}", "{A}")]);
    name(&mut doc, 1, "{P1}", "{A}");
    name(&mut doc, 2, "{P2}", "{B}");
    doc
}

/// The other shape of the pair of `id` on page `page`, once its text was edited.
fn partner(doc: &Document, page: u32, id: u32) -> Option<(u32, u32)> {
    let worked = Worked::new(doc);
    let at = doc.find_shape(Owner::Page(page), id).unwrap();
    Partners::new(&worked).of_edited(page, &at).map(|other| other.key())
}

/// [`partner`] of the shape 1 of each page.
fn partners(doc: &Document) -> Vec<Option<(u32, u32)>> {
    doc.pages.iter().map(|page| partner(doc, page.id, 1)).collect()
}

#[test]
fn two_rows_that_name_each_other_make_a_pair_with_no_index() {
    tally::reset();
    let doc = drawing(vec![twin(1, "2/1"), twin(1, "1/1")]);
    assert_eq!(partners(&doc), [Some((2, 1)), Some((1, 1))]);
    assert_eq!((tally::twins_looked_up(), tally::twin_indexes_made()), (2, 0));
}

#[test]
fn a_row_that_names_no_shape_that_names_it_back_makes_no_pair() {
    let long = "9".repeat(1 << 20);
    for named in ["1/1", "2/1", "2/7", "99/7", "x", "", long.as_str()] {
        let doc = drawing(vec![twin(1, named), ShapeBuilder::new(1)]);
        assert_eq!(partners(&doc), [None, None], "{}", &named[..named.len().min(20)]);
    }
    let ring = drawing(vec![twin(1, "2/1"), twin(1, "3/1"), twin(1, "1/1")]);
    assert_eq!(partners(&ring), [None, None, None]);
    let formula = ShapeBuilder::new(1).row_formula("User", None, RowKey::name("DiaCraftTwin"), "Value", "\"2/1\"", "2/1");
    assert_eq!(partners(&drawing(vec![formula, twin(1, "1/1")])), [None, None]);
}

#[test]
fn the_unique_ids_make_a_pair_through_one_index() {
    let doc = reference_pair();
    assert_eq!(partners(&doc), [Some((2, 1)), Some((1, 1))]);
    tally::reset();
    let worked = Worked::new(&doc);
    let mut asked = Partners::new(&worked);
    for _ in 0..10 {
        for page in [1, 2] {
            assert!(asked.of_edited(page, &doc.find_shape(Owner::Page(page), 1).unwrap()).is_some());
        }
    }
    assert_eq!((tally::twins_looked_up(), tally::twin_indexes_made()), (20, 1));
}

#[test]
fn an_id_is_compared_without_letter_case() {
    let mut doc = drawing(vec![reference(1, "{a}", "{p2}", "{b}"), reference(1, "{B}", "{P1}", "{A}")]);
    name(&mut doc, 1, "{P1}", "{A}");
    name(&mut doc, 2, "{P2}", "{B}");
    assert_eq!(partners(&doc), [Some((2, 1)), Some((1, 1))]);
}

#[test]
fn an_id_that_leads_elsewhere_makes_no_pair() {
    let cases = [
        ("a third shape", ["{A}", "{P2}", "{C}"]),
        ("another page", ["{A}", "{P1}", "{B}"]),
        ("not its own id", ["{B}", "{P2}", "{B}"]),
        ("itself", ["{A}", "{P1}", "{A}"]),
    ];
    for (what, [own, page, other]) in cases {
        let mut doc = drawing(vec![reference(1, own, page, other), reference(1, "{B}", "{P1}", "{A}"), ShapeBuilder::new(1)]);
        name(&mut doc, 1, "{P1}", "{A}");
        name(&mut doc, 2, "{P2}", "{B}");
        name(&mut doc, 3, "{P3}", "{C}");
        assert_eq!(partners(&doc), [None, None, None], "{what}");
    }
}

#[test]
fn of_two_shapes_with_one_unique_id_the_first_counts() {
    let mut doc = drawing(vec![reference(1, "{A}", "{P2}", "{B}"), reference(1, "{B}", "{P1}", "{A}"), reference(1, "{B}", "{P1}", "{A}")]);
    name(&mut doc, 1, "{P1}", "{A}");
    name(&mut doc, 2, "{P2}", "{B}");
    name(&mut doc, 3, "{P2}", "{B}");
    assert_eq!(partners(&doc), [Some((2, 1)), Some((1, 1)), None]);
}

#[test]
fn only_an_edit_of_a_shape_that_asks_for_it_is_followed_and_a_move_of_either_is() {
    let mut doc = reference_pair();
    let own = crate::draw::shape_mut(&mut doc, 1, &[0]).unwrap();
    Arc::make_mut(&mut own.sheet).cells.insert("TheText".into(), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("0")));
    assert_eq!(partners(&doc), [None, Some((1, 1))]);
    let worked = Worked::new(&doc);
    let mut asked = Partners::new(&worked);
    for page in [1, 2] {
        assert!(asked.of_moved(page, &doc.find_shape(Owner::Page(page), 1).unwrap()).is_some(), "page {page}");
    }
}

#[test]
fn a_pair_by_diacrafts_rows_counts_before_one_by_unique_ids() {
    let row = |shape: ShapeBuilder, twin: &str| shape.row_cell("User", None, RowKey::name("DiaCraftTwin"), "Value", twin);
    let mut doc = drawing(vec![row(reference(1, "{A}", "{P2}", "{B}"), "3/1"), reference(1, "{B}", "{P1}", "{A}"), twin(1, "1/1")]);
    name(&mut doc, 1, "{P1}", "{A}");
    name(&mut doc, 2, "{P2}", "{B}");
    assert_eq!(partners(&doc), [Some((3, 1)), None, Some((1, 1))]);
}
