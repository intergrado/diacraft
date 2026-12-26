//! A page part that is written shape by shape: its text is that of its tree, and its size is that of its text.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Connect, ForeignData, Kept, Page, Passthrough, Placed, RawAttrs, RawElement, RawNode, Shape, ShapeType, Value};
use diacraft_opc::xml::{self, El, Node};

use super::ContentPart;
use crate::test_support::caps::with_part_items;
use crate::work::from_trees;
use crate::write::WriteError;

const PART: &str = "/a/page1.xml";

/// The items of `el` and everything in it, as a read of a part counts them.
fn items(el: &El) -> u64 {
    let within = |node: &Node| if let Node::El(inner) = node { items(inner) } else { 1 };
    1 + el.attrs.len() as u64 + el.children.iter().map(within).sum::<u64>()
}

/// Kept content of an element: attributes, and a comment, an element and an instruction at the start, between the first two typed children and past the last.
fn kept(attrs: &[(&str, &str)]) -> Kept {
    let element = RawElement {
        name: Arc::from("Note"),
        attrs: RawAttrs::from_pairs([("a", "1 < 2")]),
        children: vec![RawNode::Text(Arc::from("kept & held"))],
    };
    let nodes = vec![
        Placed { after: 0, node: RawNode::Comment(Arc::from("first")) },
        Placed { after: 1, node: RawNode::Element(element) },
        Placed { after: 90, node: RawNode::Pi { target: Arc::from("last"), data: Arc::from("of all") } },
    ];
    Kept { raw: RawAttrs::from_pairs(attrs.iter().copied()), kept: Passthrough::from_nodes(nodes) }
}

/// A group with a member, a picture that names a relationship, and a shape with a comment of its own.
fn shapes() -> Vec<Arc<Shape>> {
    let mut member = Shape::new(2);
    Arc::make_mut(&mut member.sheet).cells.insert(CellName::new("PinX"), Cell::constant(Value::from_text("1.5")).with_unit("IN"));
    let group = Shape {
        kind: ShapeType::Group,
        name: Some(Arc::from("A \"group\" & more")),
        children: std::iter::once(Arc::new(member)).collect(),
        ..Shape::new(1)
    };
    let foreign = ForeignData { attrs: RawAttrs::from_pairs([("ForeignType", "Bitmap")]), rel_id: Some(Arc::from("rId1")), ..ForeignData::default() };
    let picture = Shape { kind: ShapeType::Foreign, foreign: Some(Arc::new(foreign)), ..Shape::new(3) };
    [group, picture, with_a_comment(4, "a note")].into_iter().map(Arc::new).collect()
}

fn with_a_comment(id: u32, comment: &str) -> Shape {
    let passthrough = Passthrough::from_nodes(vec![Placed { after: 0, node: RawNode::Comment(Arc::from(comment)) }]);
    Shape { passthrough, ..Shape::new(id) }
}

/// The pages with and without shapes, connects, and what the root and the two lists keep.
fn pages() -> Vec<Page> {
    (0..32u32)
        .map(|says| {
            let is = |bit: u32| says & (1 << bit) != 0;
            let mut page = Page::new(1, "Page");
            if is(0) {
                page.shapes = shapes().into_iter().collect();
            }
            if is(1) {
                page.connects = [1, 3].into_iter().map(|from_sheet| Connect { from_sheet, to_sheet: 4, ..Connect::default() }).collect();
            }
            let slot = &mut page.ext.make_mut().vsdx.0;
            if is(2) {
                // A root that takes the prefix `r` for something else: a `Rel` in it says what its own `r` is.
                slot.push((Arc::from("PageContents"), kept(&[("xmlns:x", "urn:x"), ("xmlns:r", "urn:other"), ("x:a", "1")])));
            }
            if is(3) {
                slot.push((Arc::from("Shapes"), kept(&[("b", "2")])));
            }
            if is(4) {
                slot.push((Arc::from("Connects"), kept(&[("c", "3")])));
            }
            page
        })
        .collect()
}

#[test]
fn the_text_is_that_of_the_tree_whatever_the_part_holds_and_keeps() {
    for (says, page) in pages().iter().enumerate() {
        for fresh in [false, true] {
            let content = ContentPart::of_page(page, fresh);
            let made = content.bytes(PART).unwrap();
            let of_the_tree = from_trees(|| content.bytes(PART)).unwrap();
            assert_eq!(String::from_utf8_lossy(&made), String::from_utf8_lossy(&of_the_tree), "page {says:05b}");
        }
    }
}

#[test]
fn the_size_is_that_of_the_text_to_the_item_and_to_the_byte() {
    for (says, page) in pages().iter().enumerate() {
        let content = ContentPart::of_page(page, true);
        let made = content.bytes(PART).unwrap();
        let size = content.size().unwrap();
        assert_eq!(
            (size.items, size.bytes),
            (items(&xml::parse(&made).unwrap()), made.len() as u64),
            "page {says:05b}: {}",
            String::from_utf8_lossy(&made)
        );
    }
}

#[test]
fn a_part_of_as_many_items_as_a_read_takes_is_made_and_one_item_more_is_refused_both_by_the_save_and_by_the_question() {
    for (says, page) in pages().iter().enumerate() {
        let content = ContentPart::of_page(page, true);
        let items = content.size().unwrap().items;
        let most = usize::try_from(items).unwrap();
        assert!(with_part_items(most, || content.bytes(PART)).is_ok(), "page {says:05b}");
        assert_eq!(with_part_items(most, || content.size()).unwrap().items, items, "page {says:05b}");
        for refused in [with_part_items(most - 1, || content.bytes(PART)).map(|_| ()), with_part_items(most - 1, || content.size()).map(|_| ())] {
            assert!(
                matches!(refused, Err(WriteError::Limit(what)) if what.contains("items in one page or master part")),
                "page {says:05b}: {refused:?}"
            );
        }
    }
}

#[test]
fn a_shape_that_cannot_be_written_ends_the_save_and_counts_its_items_alone() {
    let page = |middle: Vec<Shape>| {
        let mut page = Page::new(1, "Page");
        page.shapes = std::iter::once(Shape::new(1)).chain(middle).chain([Shape::new(3)]).map(Arc::new).collect();
        page
    };
    let bad = page(vec![with_a_comment(2, "a--b")]);
    let content = ContentPart::of_page(&bad, true);
    let refused = content.bytes(PART).unwrap_err();
    assert!(matches!(&refused, WriteError::Xml { part, .. } if part == PART), "{refused}");
    assert_eq!(refused.to_string(), from_trees(|| content.bytes(PART)).unwrap_err().to_string());
    let of_good = ContentPart::of_page(&page(vec![with_a_comment(2, "a b")]), true).size().unwrap();
    let without = ContentPart::of_page(&page(Vec::new()), true).size().unwrap();
    let size = content.size().unwrap();
    assert_eq!((size.items, size.bytes), (of_good.items, without.bytes));
}
