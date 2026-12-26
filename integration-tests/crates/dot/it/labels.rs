//! The text of the labels of a whole file.

use diacraft_dot::look::{EdgeLook, NodeLook};
use diacraft_dot::{Graph, Notes, read};

fn graph(text: &str) -> Graph {
    read(text.as_bytes(), 1 << 24).unwrap()
}

fn node_texts(graph: &Graph, at: usize) -> Vec<String> {
    let look = NodeLook::read(graph, &graph.nodes[at], false, &mut Notes::default());
    look.label.paragraphs.into_iter().map(|paragraph| paragraph.text).collect()
}

fn edge_texts(graph: &Graph, at: usize) -> Vec<String> {
    let ports = vec![Vec::new(); graph.nodes.len()];
    let look = EdgeLook::read(graph, &graph.edges[at], &ports, false, &mut Notes::default());
    look.label.paragraphs.into_iter().map(|paragraph| paragraph.text).collect()
}

/// In every label, a name of HTML 4.01's list is its character, and any other `&` is text.
#[test]
fn every_kind_of_label_reads_the_names_of_html_401() {
    let graph = graph(concat!(
        "digraph {",
        "  plain [label=\"&beta; &copy; &rarr; &unknown; &Copy; &copy\"];",
        "  \"&hearts; name\";",
        "  record [shape=record, label=\"&alpha; | &Omega;\"];",
        "  html [shape=plaintext, label=<<B>&trade;</B> &euro;<BR/>&deg;<BR/>&unknown;>];",
        "  a -> b [label=\"&le; &ge;\"];",
        "}",
    ));
    assert_eq!(node_texts(&graph, 0), ["\u{3b2} \u{a9} \u{2192} &unknown; &Copy; &copy"]);
    assert_eq!(node_texts(&graph, 1), ["\u{2665} name"], "the name shown as a label");
    assert_eq!(node_texts(&graph, 2), ["\u{3b1}", "\u{3a9}"], "a record's fields");
    assert_eq!(node_texts(&graph, 3), ["\u{2122} \u{20ac}", "\u{b0}", "&unknown;"], "an HTML-like label");
    assert_eq!(edge_texts(&graph, 0), ["\u{2264} \u{2265}"], "an edge's label");
}
