//! Unit tests of which page a shape leads to: the rules of the sub-process link, the hostile drawings, and the work a whole answer costs.

use std::sync::Arc;

use diacraft_doc::{CellAddr, CellEdit, Document, RowKey, Shape, ShapeType, SheetRef, Value, WriteOrigin};
use diacraft_testkit::fixtures::blank_document;

use super::{SubProcessLink, SubProcessLinks};
use crate::draw::links::{LinkSpec, add_links, read_links};
use crate::draw::{page_mut, require_shape};

const NONE: SubProcessLink = SubProcessLink::None;

fn put(doc: &mut Document, page: u32, shape: Shape) -> u32 {
    let id = shape.id;
    page_mut(doc, page).unwrap().shapes.push(Arc::new(shape));
    id
}

fn shape(doc: &mut Document, page: u32, id: u32) -> u32 {
    put(doc, page, Shape::new(id))
}

fn page(doc: &mut Document, name: &str) -> u32 {
    doc.add_page(Some(name)).unwrap()
}

fn cell(doc: &mut Document, page: u32, id: u32, addr: &CellAddr, value: &str) {
    let sheet = SheetRef::Shape(require_shape(doc, page, id).unwrap());
    doc.write_cell(&sheet, addr, CellEdit::Value(Value::from_text(value)), WriteOrigin::Automation).unwrap();
}

fn add(doc: &mut Document, page: u32, id: u32, spec: LinkSpec) {
    add_links(doc, page, &[id], &[spec]).unwrap();
}

/// Adds a link of this drawing to the page named `to`.
fn to_page(doc: &mut Document, on: u32, id: u32, to: &str) {
    add(doc, on, id, LinkSpec { sub_address: Some(to.to_owned()), ..LinkSpec::default() });
}

fn to_address(doc: &mut Document, on: u32, id: u32, address: &str) {
    add(doc, on, id, LinkSpec { address: Some(address.to_owned()), ..LinkSpec::default() });
}

fn state(doc: &Document, page: u32, id: u32) -> SubProcessLink {
    SubProcessLinks::new(doc).state(page, id)
}

#[test]
fn a_link_to_another_page_leads_there() {
    let mut doc = blank_document();
    let two = page(&mut doc, "Two");
    let a = shape(&mut doc, 1, 1);
    let bare = shape(&mut doc, 1, 2);
    to_page(&mut doc, 1, a, "Two");
    assert_eq!(state(&doc, 1, a), SubProcessLink::Page(two));
    assert_eq!(state(&doc, 1, bare), NONE);
    assert_eq!(state(&doc, 1, 99), NONE, "a shape the page does not hold");
    assert_eq!(state(&doc, 99, a), NONE, "a page the drawing does not hold");
}

#[test]
fn a_caller_that_asks_states_alone_gets_them_with_no_text_of_a_row_kept() {
    let mut doc = blank_document();
    let two = page(&mut doc, "Two");
    let a = shape(&mut doc, 1, 1);
    to_page(&mut doc, 1, a, "Two");
    let mut states = SubProcessLinks::states_only(&doc);
    let lead = states.lead(1, a).unwrap();
    assert_eq!((lead.link, lead.row.as_str(), lead.text.as_str()), (SubProcessLink::Page(two), "", ""));
    let kept = SubProcessLinks::new(&doc).lead(1, a).unwrap();
    assert_eq!((kept.link, kept.text.as_str()), (SubProcessLink::Page(two), "Two"), "the other caller keeps them");
}

#[test]
fn spp_v5_a_default_web_link_does_not_hide_the_page() {
    let mut doc = blank_document();
    let two = page(&mut doc, "Two");
    let b = shape(&mut doc, 1, 1);
    add(&mut doc, 1, b, LinkSpec { address: Some("https://example.com/".to_owned()), default: Some(true), ..LinkSpec::default() });
    to_page(&mut doc, 1, b, "Two");
    assert_eq!(state(&doc, 1, b), SubProcessLink::Page(two));
}

#[test]
fn spp_v6_a_link_back_to_the_overview_is_a_way_back() {
    let mut doc = blank_document();
    let below = page(&mut doc, "B");
    let b = shape(&mut doc, 1, 1);
    let x = shape(&mut doc, below, 1);
    to_page(&mut doc, 1, b, "B");
    to_page(&mut doc, below, x, "Page-1");
    assert_eq!(state(&doc, 1, b), SubProcessLink::Page(below));
    assert_eq!(state(&doc, below, x), NONE);
}

#[test]
fn spp_r8_a_link_back_from_a_page_that_stands_before_is_no_way_back_when_nothing_links_down() {
    let mut doc = blank_document();
    let two = page(&mut doc, "Two");
    let x = shape(&mut doc, two, 1);
    shape(&mut doc, 1, 1);
    to_page(&mut doc, two, x, "Page-1");
    assert_eq!(state(&doc, two, x), SubProcessLink::Page(1));
}

#[test]
fn spp_r8_any_shape_of_the_earlier_page_makes_the_way_back() {
    // The link down to the later page may be a connector's: the rule asks for a shape of the earlier page, not for one that has a sub-process page itself.
    let mut doc = blank_document();
    let two = page(&mut doc, "Two");
    let line = shape(&mut doc, 1, 1);
    for name in ["BeginX", "BeginY", "EndX", "EndY"] {
        cell(&mut doc, 1, line, &CellAddr::direct(name), "1");
    }
    let x = shape(&mut doc, two, 1);
    to_page(&mut doc, 1, line, "Two");
    to_page(&mut doc, two, x, "Page-1");
    assert_eq!(state(&doc, two, x), NONE);
}

#[test]
fn spp_r8_the_first_page_link_in_menu_order_wins() {
    let mut doc = blank_document();
    page(&mut doc, "Two");
    let three = page(&mut doc, "Three");
    let a = shape(&mut doc, 1, 1);
    to_page(&mut doc, 1, a, "Two");
    to_page(&mut doc, 1, a, "Three");
    let names: Vec<String> = read_links(&doc, 1, a).unwrap().into_iter().map(|l| l.name).collect();
    for (name, key) in names.iter().zip(["2", "1"]) {
        cell(&mut doc, 1, a, &CellAddr::in_row("Hyperlink", None, RowKey::name(name), "SortKey"), key);
    }
    assert_eq!(state(&doc, 1, a), SubProcessLink::Page(three));
}

#[test]
fn spp_r8_invisible_rows_the_own_page_and_a_shape_of_a_page_do_not_count() {
    let mut doc = blank_document();
    page(&mut doc, "Two");
    let other = shape(&mut doc, 1, 4);
    let hidden = shape(&mut doc, 1, 1);
    let own = shape(&mut doc, 1, 2);
    let at_shape = shape(&mut doc, 1, 3);
    add(&mut doc, 1, hidden, LinkSpec { sub_address: Some("Two".to_owned()), invisible: Some(true), ..LinkSpec::default() });
    to_page(&mut doc, 1, own, "Page-1");
    to_page(&mut doc, 1, at_shape, &format!("Two/Sheet.{other}"));
    for id in [hidden, own, at_shape] {
        assert_eq!(state(&doc, 1, id), NONE, "shape {id}");
    }
}

#[test]
fn spp_r9_only_a_two_dimensional_shape_on_the_page_has_one() {
    let mut doc = blank_document();
    let two = page(&mut doc, "Two");
    let line = shape(&mut doc, 1, 1);
    for name in ["BeginX", "BeginY", "EndX", "EndY"] {
        cell(&mut doc, 1, line, &CellAddr::direct(name), "1");
    }
    let mut guide = Shape::new(2);
    guide.kind = ShapeType::Guide;
    let guide = put(&mut doc, 1, guide);
    let mut group = Shape::new(3);
    group.kind = ShapeType::Group;
    group.children.push(Arc::new(Shape::new(4)));
    let group = put(&mut doc, 1, group);
    for id in [line, guide, group, 4] {
        to_page(&mut doc, 1, id, "Two");
    }
    assert_eq!(state(&doc, 1, group), SubProcessLink::Page(two));
    for id in [line, guide, 4] {
        assert_eq!(state(&doc, 1, id), NONE, "shape {id}");
    }
}

#[test]
fn spp_r10_another_document_and_a_missing_page() {
    let mut doc = blank_document();
    page(&mut doc, "Two");
    let file = shape(&mut doc, 1, 1);
    let odd = shape(&mut doc, 1, 2);
    let gone = shape(&mut doc, 1, 3);
    let web = shape(&mut doc, 1, 4);
    let mail = shape(&mut doc, 1, 5);
    to_address(&mut doc, 1, file, "plans/other.vsdx");
    to_address(&mut doc, 1, odd, "onenote:page");
    to_page(&mut doc, 1, gone, "Nowhere");
    to_address(&mut doc, 1, web, "https://example.com/");
    to_address(&mut doc, 1, mail, "mailto:a@example.com");
    let rows = [(file, SubProcessLink::Document), (odd, SubProcessLink::Document), (gone, SubProcessLink::Missing), (web, NONE), (mail, NONE)];
    for (id, expected) in rows {
        assert_eq!(state(&doc, 1, id), expected, "shape {id}");
    }
}

#[test]
fn spp_r55_pages_that_link_in_a_ring_or_to_themselves_are_ordinary() {
    let mut doc = blank_document();
    let two = page(&mut doc, "Two");
    let three = page(&mut doc, "Three");
    let first = shape(&mut doc, 1, 1);
    let itself = shape(&mut doc, 1, 2);
    let second = shape(&mut doc, two, 1);
    let third = shape(&mut doc, three, 1);
    to_page(&mut doc, 1, first, "Two");
    to_page(&mut doc, 1, itself, "Page-1");
    to_page(&mut doc, two, second, "Three");
    to_page(&mut doc, three, third, "Page-1");
    let mut links = SubProcessLinks::new(&doc);
    assert_eq!(links.state(1, first), SubProcessLink::Page(two));
    assert_eq!(links.state(1, itself), NONE);
    assert_eq!(links.state(two, second), SubProcessLink::Page(three));
    assert_eq!(links.state(three, third), SubProcessLink::Page(1), "Page-1 holds no link down to Three");
}

#[test]
fn spp_r55_a_shape_with_too_many_rows_has_no_link_and_the_rest_answers() {
    let mut doc = blank_document();
    let two = page(&mut doc, "Two");
    let many = shape(&mut doc, 1, 1);
    let ok = shape(&mut doc, 1, 2);
    for row in 0..5_000 {
        let addr = CellAddr::in_row("Hyperlink", None, RowKey::name(&format!("Row_{row}")), "SubAddress");
        cell(&mut doc, 1, many, &addr, "Two");
    }
    to_page(&mut doc, 1, ok, "Two");
    let mut links = SubProcessLinks::new(&doc);
    assert_eq!(links.state(1, many), NONE);
    assert_eq!(links.state(1, ok), SubProcessLink::Page(two));
}

#[test]
fn spp_r55_2000_linked_shapes_are_each_read_once() {
    let mut doc = blank_document();
    let below = page(&mut doc, "Below");
    for id in 1..=2_000 {
        shape(&mut doc, 1, id);
    }
    for id in 1..=10 {
        shape(&mut doc, below, id);
        to_page(&mut doc, below, id, "Page-1");
    }
    let spec = LinkSpec { sub_address: Some("Below".to_owned()), ..LinkSpec::default() };
    let ids: Vec<u32> = (1..=2_000).collect();
    add_links(&mut doc, 1, &ids, &[spec]).unwrap();

    crate::tally::draw::reset();
    let mut links = SubProcessLinks::new(&doc);
    for id in &ids {
        assert_eq!(links.state(1, *id), SubProcessLink::Page(below));
    }
    for id in 1..=10 {
        assert_eq!(links.state(below, id), NONE);
    }
    assert_eq!(crate::tally::draw::link_shapes_read(), 2_010);
}
