use super::*;
use diacraft_doc::{RawAttrs, count_read_here};

fn element(name: &str) -> RawNode {
    RawNode::Element(RawElement { name: Arc::from(name), attrs: RawAttrs::default(), children: Vec::new() })
}

fn at(places: &[(u32, &str)]) -> Passthrough {
    Passthrough::from_nodes(places.iter().map(|(after, name)| Placed { after: *after, node: element(name) }).collect())
}

/// What the one box of `made` holds: a count as its number, an element as its name.
fn inside(made: &Passthrough) -> Vec<String> {
    let [Placed { after: 0, node: RawNode::Element(el) }] = made.shared_list().unwrap().as_slice() else { panic!("one box: {made:?}") };
    assert_eq!(&*el.name, "draw:text-box");
    let said = |node: &RawNode| match node {
        RawNode::Element(el) => el.name.to_string(),
        other => count_read_here(other).unwrap().to_string(),
    };
    el.children.iter().map(said).collect()
}

/// A count stands ahead of each run of children, for the paragraphs since the run before it, and the box begins with one.
#[test]
fn the_box_of_a_custom_shape_says_the_places_of_what_it_holds() {
    for (among, expected) in [
        (&[(0, "a"), (0, "b")][..], &["0", "a", "b"][..]),
        (&[(1, "a"), (1, "b"), (3, "c")], &["1", "a", "b", "2", "c"]),
        (&[(0, "a"), (2, "b")], &["0", "a", "2", "b"]),
        // (A `.diacraft` file may hold places that go back: such a child stands after the one before it.)
        (&[(u32::MAX, "a"), (1, "b")], &["4294967295", "a", "b"]),
    ] {
        assert_eq!(inside(&in_one_box(&Passthrough::new(), at(among), "draw")), expected);
    }
}

#[test]
fn a_box_with_attributes_and_no_children_begins_with_a_count_too() {
    let mut text_box = RawElement { name: Arc::from("draw:text-box"), attrs: RawAttrs::default(), children: Vec::new() };
    text_box.attrs.push("fo:min-height", "2cm");
    let mut attrs = Passthrough::new();
    attrs.push(0, RawNode::Element(text_box));
    let made = in_one_box(&attrs, Passthrough::new(), "draw");
    assert_eq!(inside(&made), ["0"]);
    assert!(matches!(&made.iter().next().unwrap().node, RawNode::Element(el) if el.attrs.get("fo:min-height") == Some("2cm")));
    assert!(in_one_box(&Passthrough::new(), Passthrough::new(), "draw").is_empty(), "nothing to carry");
}
