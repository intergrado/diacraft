//! A part that is written node after node is the part that is written from its tree.

use diacraft_opc::xml::{self, El, Node, XmlWriteError};

use super::PartOut;
use crate::write::WriteError;

const PART: &str = "/a/part.xml";

fn el(name: &str, attrs: &[(&str, &str)], children: Vec<Node>) -> El {
    El { name: name.to_owned(), attrs: attrs.iter().map(|(name, value)| ((*name).to_owned(), (*value).to_owned())).collect(), children }
}

fn pi(target: &str, data: &str) -> Node {
    Node::Pi { target: target.to_owned(), data: data.to_owned() }
}

/// Writes the children of the element that is open: an element of `open_to` levels more is opened and closed, and any other node is written whole.
fn write_children(out: &mut PartOut, children: &[Node], open_to: usize) {
    for child in children {
        match child {
            Node::El(inner) if open_to > 0 => {
                out.open(inner).unwrap();
                write_children(out, &inner.children, open_to - 1);
                out.close();
            }
            other => out.put(other).unwrap(),
        }
    }
}

/// The part of the tree `root`, written node after node, its elements opened down to `open_to` levels.
fn written(root: &El, prolog: &[u8], open_to: usize) -> Vec<u8> {
    let mut out = PartOut::begin(PART, root, prolog).unwrap();
    write_children(&mut out, &root.children, open_to);
    out.finish()
}

/// The bytes that the part of the tree `root` is measured to be.
fn measured(root: &El, open_to: usize) -> u64 {
    let mut out = PartOut::measure(root).unwrap();
    write_children(&mut out, &root.children, open_to);
    out.end();
    out.written()
}

/// Trees with every kind of node, elements with nothing in them and with only a text among them.
fn trees() -> Vec<El> {
    let leaf = || Node::El(el("Leaf", &[("a", "1 < 2 & \"3\"\n"), ("b", "")], Vec::new()));
    let text = |text: &str| Node::Text(text.to_owned());
    let list = |children| Node::El(el("List", &[("n", "1")], children));
    vec![
        el("Root", &[], Vec::new()),
        el("Root", &[("xmlns", "urn:a"), ("xmlns:r", "urn:r")], Vec::new()),
        el("Root", &[], vec![list(Vec::new())]),
        el("Root", &[], vec![text("")]),
        el("Root", &[], vec![list(vec![text("a ]]> b & <c>\r\n")]), text(" "), list(vec![leaf()])]),
        el(
            "Root",
            &[("é", "ü")],
            vec![Node::Comment(" kept ".to_owned()), list(vec![leaf(), Node::Comment("between".to_owned()), leaf(), pi("keep", "me")])],
        ),
        el(
            "Root",
            &[],
            vec![Node::CData("a ]]> b".to_owned()), Node::CData("a\rb".to_owned()), pi("alone", ""), list(vec![list(vec![leaf(), text("x")])])],
        ),
    ]
}

#[test]
fn a_part_written_node_after_node_is_byte_for_byte_that_of_its_tree() {
    for root in trees() {
        for prolog in [&b""[..], b"\xEF\xBB\xBF<?xml version=\"1.0\"?>\n<!-- before -->"] {
            let of_the_tree = xml::to_bytes(&root, prolog, &[], true).unwrap();
            for open_to in 0..4 {
                let made = written(&root, prolog, open_to);
                assert_eq!(String::from_utf8_lossy(&made), String::from_utf8_lossy(&of_the_tree), "elements opened down to {open_to} levels");
            }
        }
    }
}

#[test]
fn a_part_that_is_only_measured_is_as_long_as_the_part_that_is_written() {
    for root in trees() {
        let of_the_tree = xml::to_bytes(&root, &[], &[], true).unwrap().len() as u64;
        for open_to in 0..4 {
            assert_eq!(measured(&root, open_to), of_the_tree, "{root:?}");
        }
    }
}

#[test]
fn an_element_that_is_left_open_ends_with_the_part_and_the_root_is_not_closed_before_it() {
    let mut out = PartOut::begin(PART, &el("Root", &[], Vec::new()), b"<!---->").unwrap();
    out.open(&el("List", &[], Vec::new())).unwrap();
    out.close();
    out.close();
    out.open(&el("List", &[], Vec::new())).unwrap();
    out.put(&Node::Text("x".to_owned())).unwrap();
    assert_eq!(String::from_utf8(out.finish()).unwrap(), "<!----><Root><List/><List>x</List></Root>");
}

#[test]
fn a_node_that_cannot_be_written_is_refused_with_the_name_of_the_part_and_none_of_it_is_in_the_text() {
    let root = el("Root", &[], Vec::new());
    let bad = [
        (Node::Comment("a--b".to_owned()), "a comment"),
        (Node::El(el("Shape", &[], vec![Node::El(el("Cell", &[], Vec::new())), Node::Text("\u{1}".to_owned())])), "a text"),
        (Node::El(el("Shape", &[("a", "1"), ("a", "2")], Vec::new())), "an attribute twice"),
        (pi("xml", "version"), "an instruction"),
    ];
    for (node, what) in bad {
        let whole = xml::to_bytes(&el("Root", &[], vec![node.clone()]), &[], &[], true).unwrap_err();
        let mut out = PartOut::begin(PART, &root, b"").unwrap();
        let before = out.written();
        let refused = out.put(&node).unwrap_err();
        assert!(matches!(&refused, WriteError::Xml { part, error } if part == PART && *error == whole), "{what}: {refused}");
        assert_eq!(out.written(), before + 1, "{what}: only the start tag of the root has ended");
        // A part that is only measured counts nothing of it and goes on.
        let mut out = PartOut::measure(&root).unwrap();
        out.put(&node).unwrap();
        out.put(&Node::Text("x".to_owned())).unwrap();
        out.end();
        assert_eq!(out.written(), xml::to_bytes(&el("Root", &[], vec![Node::Text("x".to_owned())]), &[], &[], true).unwrap().len() as u64, "{what}");
    }
}

#[test]
fn an_element_that_cannot_be_opened_is_refused_with_the_name_of_the_part() {
    let bad = el("not a name", &[], Vec::new());
    let named = |refused: &WriteError| matches!(refused, WriteError::Xml { part, error: XmlWriteError::BadName(name) } if part == PART && name == "not a name");
    let Err(refused) = PartOut::begin(PART, &bad, b"") else { panic!("a root of no name") };
    assert!(named(&refused), "{refused}");
    let refused = PartOut::begin(PART, &el("Root", &[], Vec::new()), b"").unwrap().open(&bad).unwrap_err();
    assert!(named(&refused), "{refused}");
}
