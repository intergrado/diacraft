use diacraft_doc::RawAttrs;

use super::*;

/// What a node costs its parent.
const NODE: u64 = ARC + size_of::<RawNode>() as u64;

fn element(name: &str, attrs: &[(&str, &str)], children: Vec<RawNode>) -> RawElement {
    RawElement { name: Arc::from(name), attrs: RawAttrs::from_pairs(attrs.iter().copied()), children }
}

/// An element of `count` elements with an attribute and a text each.
fn list(count: usize) -> RawElement {
    let entry = |n: usize| RawNode::Element(element("entry", &[("of", &n.to_string())], vec![RawNode::Text(Arc::from("text"))]));
    element("list", &[], (0..count).map(entry).collect())
}

/// What the names, the texts and the lists of attributes of one entry of [`list`] hold.
fn own_of_an_entry(of: &str) -> u64 {
    (ARC + 5) + (ARC + NODE_BYTES + 2 + of.len() as u64) + (ARC + 4)
}

#[test]
fn an_element_that_nothing_replaced_is_charged_every_node_name_and_text() {
    let alone = ARC + size_of::<RawElement>() as u64 + ARC + 4;
    assert_eq!(unshared_element(&list(0), None), alone);
    assert_eq!(unshared_element(&list(3), None), alone + 6 * NODE + 3 * own_of_an_entry("0"));
}

#[test]
fn an_element_that_a_changed_copy_replaced_is_charged_its_nodes_and_what_the_copy_has_let_go_of() {
    let old = list(100);
    let nodes = ARC + size_of::<RawElement>() as u64 + 200 * NODE;
    assert_eq!(unshared_element(&old, Some(&old.clone())), nodes);
    let mut new = old.clone();
    let Some(RawNode::Element(gone)) = new.children.pop() else { panic!("the last entry") };
    assert_eq!(unshared_element(&old, Some(&new)), nodes + own_of_an_entry("99"));
    drop(gone);
    let Some(RawNode::Element(first)) = new.children.first_mut() else { panic!("the first entry") };
    first.attrs = RawAttrs::from_pairs([("of", "another")]);
    assert_eq!(unshared_element(&old, Some(&new)), nodes + own_of_an_entry("99") + ARC + NODE_BYTES + 2 + 1);
}

#[test]
fn a_part_that_an_element_holds_many_times_is_charged_once() {
    let text: Arc<str> = Arc::from("a".repeat(1_000));
    let twice = RawNode::Pi { target: Arc::clone(&text), data: Arc::clone(&text) };
    let el = element("list", &[], vec![RawNode::Text(Arc::clone(&text)), RawNode::Comment(text), twice]);
    assert_eq!(unshared_element(&el, None), ARC + size_of::<RawElement>() as u64 + (ARC + 4) + 3 * NODE + ARC + 1_000);
}
