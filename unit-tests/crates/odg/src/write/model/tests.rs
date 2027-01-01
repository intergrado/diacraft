use std::sync::Arc;

use super::*;

fn el(name: &str, children: Vec<RawNode>) -> RawNode {
    RawNode::Element(RawElement { name: Arc::from(name), attrs: RawAttrs::new(), children })
}

fn nested(depth: usize) -> RawNode {
    let mut node = RawNode::Text(Arc::from("x"));
    for _ in 0..depth {
        node = el("a", vec![node]);
    }
    node
}

/// The estimate counts a name twice, each attribute with its quotes, a text, a comment and an instruction, and at least a byte for any node.
#[test]
fn a_node_costs_what_writing_it_takes_and_at_least_a_byte() {
    let mut stack = Vec::new();
    let text = RawNode::Text(Arc::from(""));
    assert_eq!(node_cost(&text, 1, &mut stack), 1, "an empty text still costs a byte");
    let (abc, comment, pi) =
        (RawNode::Text(Arc::from("abc")), RawNode::Comment(Arc::from("ab")), RawNode::Pi { target: Arc::from("t"), data: Arc::from("dd") });
    assert_eq!(node_cost(&abc, 1, &mut stack), 3);
    assert_eq!(node_cost(&comment, 1, &mut stack), 9);
    assert_eq!(node_cost(&pi, 1, &mut stack), 8);
    let with_attr = RawNode::Element(RawElement {
        name: Arc::from("ab"),
        attrs: RawAttrs::from_pairs([("k", "vv")]),
        children: vec![RawNode::Text(Arc::from("t"))],
    });
    // The name twice (4), the punctuation (5), the attribute's name and value and its quotes and space (1 + 2 + 4), and the child waiting at the next depth.
    assert_eq!(node_cost(&with_attr, 3, &mut stack), 4 + 5 + 7);
    assert!(stack.iter().any(|(n, d)| matches!(n, RawNode::Text(t) if &**t == "t") && *d == 4));
}

/// A tree is within a cap by the sum of its nodes, the largest sum that fits and the one byte past it, and a list of more nodes than the cap is refused before it is walked.
#[test]
fn the_bound_is_the_sum_of_the_nodes_to_the_byte() {
    let nodes = [el("a", vec![RawNode::Text(Arc::from("12345"))]), RawNode::Text(Arc::from("xyz"))];
    let total = 2 + 5 + 5 + 3;
    assert!(bounded(nodes.iter(), total));
    assert!(!bounded(nodes.iter(), total - 1));
    let many: Vec<RawNode> = (0..10).map(|_| RawNode::Text(Arc::from(""))).collect();
    assert!(bounded(many.iter(), 10) && !bounded(many.iter(), 9), "ten nodes of a byte each");
    assert!(!bounded(many.iter(), 0));
    // The element form counts the element, then what is in it.
    let RawNode::Element(root) = &nodes[0] else { panic!() };
    assert!(bounded_element(root, 2 + 5 + 5) && !bounded_element(root, 2 + 5 + 4));
    assert!(!bounded_element(root, 3), "a cap under the element's own cost");
}

/// A node's total is what the bound counts for it, the same sum [`bounded`] takes it in, and `None` one byte under it; an element's own head is counted as the element's.
#[test]
fn a_node_s_total_is_the_sum_the_bound_takes_and_none_past_the_cap() {
    let node = el("a", vec![RawNode::Text(Arc::from("12345"))]);
    let total = 2 + 5 + 5;
    assert_eq!(node_total(&node, 1 << 20), Some(total));
    assert_eq!(node_total(&node, total), Some(total));
    assert_eq!(node_total(&node, total - 1), None);
    assert_eq!(bounded(std::iter::once(&node), total), node_total(&node, total).is_some());
    assert_eq!(node_total(&RawNode::Text(Arc::from("")), 1), Some(1), "an empty text still costs a byte");
    assert_eq!(node_total(&nested(MAX_DEPTH), 1 << 20), None, "one level past the depth");
    let RawNode::Element(e) = &node else { panic!() };
    assert_eq!(head_total(&e.name, e.attrs.iter(), 1 << 20), Some(element_cost(e)));
    assert_eq!(head_total("ab", [("k", "vv")].into_iter(), 1 << 20), Some(4 + 5 + 7));
    assert_eq!(head_total("ab", [("k", "vv")].into_iter(), 15), None);
}

/// The depth of what is made of kept markup is the reader's: a tree one level past it is refused, however small, and one at it is not. The walk makes no recursion of its own.
#[test]
fn the_depth_is_the_depth_a_native_part_is_read_at() {
    let deepest = nested(MAX_DEPTH - 1);
    assert!(bounded(std::iter::once(&deepest), 1 << 20), "the root and {} below it, then a text", MAX_DEPTH - 1);
    let past = nested(MAX_DEPTH);
    assert!(!bounded(std::iter::once(&past), 1 << 20));
    let RawNode::Element(root) = &past else { panic!() };
    assert!(!bounded_element(root, 1 << 20), "the element form counts the element's own level");
}

/// A root that does not bind a prefix gets it, in front; one that binds it to what it must is let be; one that binds it to another namespace is refused in words.
#[test]
fn a_root_is_given_the_declarations_its_names_need_and_never_changed_to_have_them() {
    let mut attrs = vec![("office:version".to_owned(), "1.3".to_owned())];
    let declared = require_declarations(&mut attrs, &[("office", "urn:o"), ("meta", "urn:m")]).unwrap();
    assert_eq!(attrs[0].0, "xmlns:office");
    assert_eq!(attrs[1].0, "xmlns:meta");
    assert_eq!(declared.bound("urn:o"), ["office"]);
    let before = attrs.clone();
    require_declarations(&mut attrs, &[("office", "urn:o")]).unwrap();
    assert_eq!(attrs, before, "a declaration that is there is let be");
    let refused = require_declarations(&mut attrs, &[("office", "urn:other")]).unwrap_err();
    assert_eq!(refused, WriteError::Unsupported(WORDS_PREFIX));
    assert_eq!(attrs, before, "nothing is changed for a root that is refused");
    // Not even when a prefix before the one that conflicts was missing (it is put in only when no prefix conflicts).
    let refused = require_declarations(&mut attrs, &[("new", "urn:n"), ("office", "urn:other")]).unwrap_err();
    assert_eq!(refused, WriteError::Unsupported(WORDS_PREFIX));
    assert_eq!(attrs, before, "a prefix that was missing is not put in by a root that is refused");
    // The declarations that are missing come in front in the order they were asked, and the root's own come after them.
    let mut bare: Vec<(String, String)> = vec![("a".to_owned(), "1".to_owned())];
    require_declarations(&mut bare, &[("p", "urn:p"), ("q", "urn:q")]).unwrap();
    assert_eq!(bare.iter().map(|(k, _)| k.as_str()).collect::<Vec<_>>(), ["xmlns:p", "xmlns:q", "a"]);
}

/// The version a part says is set where it is (by whatever prefix the root binds to the namespace) and put last where it is not.
#[test]
fn the_version_is_set_where_it_stands_and_added_where_it_does_not() {
    let mut attrs = vec![("xmlns:o".to_owned(), "urn:o".to_owned()), ("o:version".to_owned(), "1.2".to_owned())];
    let declared = require_declarations(&mut attrs, &[]).unwrap();
    set_version(&mut attrs, &declared, "urn:o", "1.4");
    assert_eq!(attrs[1], ("o:version".to_owned(), "1.4".to_owned()));
    let mut bare = vec![("xmlns:p".to_owned(), "urn:o".to_owned())];
    let declared = require_declarations(&mut bare, &[]).unwrap();
    set_version(&mut bare, &declared, "urn:o", "1.4");
    assert_eq!(bare.last(), Some(&("p:version".to_owned(), "1.4".to_owned())));
    // A root that binds the namespace to no prefix is let be.
    let mut none = vec![("a".to_owned(), "b".to_owned())];
    let declared = require_declarations(&mut none, &[]).unwrap();
    set_version(&mut none, &declared, "urn:o", "1.4");
    assert_eq!(none.len(), 1);
}

/// A namespace the root binds keeps its prefix, the wanted one among several; one it binds to none gets the wanted prefix, or the wanted one with a number where the root
/// binds that to something else; the root keeps what it bound. A prefix too long to write names with is left to the root.
#[test]
fn a_prefix_the_root_binds_elsewhere_is_left_and_the_namespace_gets_another() {
    let own = |pairs: &[(&str, &str)]| pairs.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect::<Vec<_>>();
    let mut attrs = own(&[("xmlns:dia", "urn:other"), ("xmlns:dia1", "urn:third"), ("xmlns:m", "urn:m")]);
    let declared = ensure_declarations(&mut attrs, &[("meta", "urn:m"), ("dia", "urn:d")]);
    assert_eq!((declared.prefix("urn:m", "meta"), declared.prefix("urn:d", "dia")), ("m", "dia2"));
    assert_eq!(attrs[0], ("xmlns:dia2".to_owned(), "urn:d".to_owned()));
    assert_eq!(attrs.len(), 4, "the root's own declarations stay: {attrs:?}");
    let mut both = own(&[("xmlns:x", "urn:m"), ("xmlns:meta", "urn:m")]);
    let declared = ensure_declarations(&mut both, &[("meta", "urn:m")]);
    assert_eq!((declared.prefix("urn:m", "meta"), both.len()), ("meta", 2));
    let long = "p".repeat(MOST_PREFIX + 1);
    let mut attrs = own(&[(&format!("xmlns:{long}"), "urn:m")]);
    let declared = ensure_declarations(&mut attrs, &[("meta", "urn:m")]);
    assert_eq!((declared.prefix("urn:m", "meta"), attrs.len()), ("meta", 2));
    // Two namespaces that want one prefix are given two.
    let mut bare = Vec::new();
    let declared = ensure_declarations(&mut bare, &[("p", "urn:a"), ("p", "urn:b")]);
    assert_eq!((declared.prefix("urn:a", "p"), declared.prefix("urn:b", "p")), ("p", "p1"));
}

/// The names the writer makes itself are reserved, and names are told alike exactly (an entry name is compared as it is: `Object 1/x` and `object 1/x` differ).
#[test]
fn reserved_and_repeated_names() {
    for name in ["mimetype", "content.xml", "styles.xml", "META-INF/manifest.xml", "DiaCraft/document.xml"] {
        assert!(reserved(name), "{name}");
    }
    for name in ["meta.xml", "settings.xml", "Basic/", "content.XML", "DiaCraft/other.xml"] {
        assert!(!reserved(name), "{name}");
    }
    assert!(repeated(["a", "b", "a"].into_iter()) && !repeated(["a", "b", "A"].into_iter()) && !repeated(std::iter::empty()));
}
