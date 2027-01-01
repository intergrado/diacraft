//! A document type that only names an external definition is read and left out: nothing is fetched and nothing is expanded. One with a
//! subset of its own is refused.

use diacraft_graphml::{ErrorKind, read};

const GRAPH: &str = r#"<graphml><graph edgedefault="directed" id="G"><node id="a"/><node id="b"/><edge source="a" target="b"/></graph></graphml>"#;

fn after(prolog: &str) -> String {
    format!(r#"<?xml version="1.0" encoding="UTF-8"?>{prolog}{GRAPH}"#)
}

#[test]
fn a_file_that_only_names_an_external_definition_is_read() {
    for doctype in [
        r#"<!DOCTYPE graphml SYSTEM "http://www.graphdrawing.org/dtds/graphml.dtd">"#,
        r#"<!DOCTYPE graphml PUBLIC "-//W3C//DTD GraphML//EN" "http://example.invalid/graphml.dtd">"#,
    ] {
        let drawing = read(after(doctype).as_bytes(), 1 << 30).unwrap_or_else(|error| panic!("{doctype}: {error}"));
        let graph = &drawing.graphs[0];
        assert_eq!((graph.nodes.len(), graph.edges.len()), (2, 1), "{doctype}");
    }
}

#[test]
fn a_file_with_a_subset_of_its_own_is_refused_and_nothing_is_expanded() {
    for doctype in [r#"<!DOCTYPE graphml SYSTEM "x.dtd" [<!ENTITY a "b">]>"#, r#"<!DOCTYPE graphml [<!ELEMENT graphml ANY>]>"#] {
        let error = read(after(doctype).as_bytes(), 1 << 30).map(|_| ()).unwrap_err();
        assert!(error.kind == ErrorKind::Damaged && error.words.contains("refused"), "{doctype}: {error}");
    }
}
