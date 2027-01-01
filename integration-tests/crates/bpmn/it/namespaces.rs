//! How many namespaces one element of a file may declare.

use diacraft_bpmn::{ErrorKind, read};

/// More than any file of these tests may take.
const ROOM: usize = 1 << 30;

/// A file of one task whose root declares `count` namespaces: that of BPMN and `count - 1` more.
fn declaring(count: usize) -> String {
    let more: String = (1..count).map(|at| format!(" xmlns:n{at}=\"http://example.org/n{at}\"")).collect();
    format!(
        r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL"{more} targetNamespace="http://example.org/x"><process id="p1"><task id="t1" name="One"/></process></definitions>"#
    )
}

/// A file that another program wrote with a namespace for each of its own vocabularies, 93 on the root.
#[test]
fn a_file_that_declares_more_than_sixty_four_namespaces_opens() {
    let drawing = read(include_bytes!("namespaces/namespaces-90.bpmn"), ROOM).unwrap();
    let nodes: Vec<&str> = drawing.pages.iter().flat_map(|page| &page.nodes).map(|node| node.label.id.as_ref()).collect();
    assert_eq!(nodes, ["t1"]);
}

#[test]
fn an_element_declares_at_most_two_hundred_and_fifty_six_namespaces() {
    assert!(read(declaring(256).as_bytes(), ROOM).is_ok());
    let error = read(declaring(257).as_bytes(), ROOM).map(drop).unwrap_err();
    assert!(error.kind == ErrorKind::TooLarge && error.words.contains("256 namespaces"), "{error}");
}
