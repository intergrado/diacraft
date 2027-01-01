use super::*;
use crate::xml::{ParseOptions, PullLimits, XmlLimits, XmlText};

/// The items that the parser of `walk` holds between two steps: the elements of its stack and its root, with their attributes and everything in them.
fn held(walk: &Walk<'_>) -> usize {
    let mut left: Vec<&El> = walk.parser.stack.iter().chain(walk.parser.root.as_ref()).collect();
    let mut items = 0usize;
    while let Some(el) = left.pop() {
        items += 1 + el.attrs.len();
        for child in &el.children {
            match child {
                Node::El(child) => left.push(child),
                _ => items += 1,
            }
        }
    }
    items
}

/// What a walk over `doc` that opens what `open` says holds and gives: the most items its parser holds between two steps, the most places its lists of children have, the
/// items of the largest step, and those of all steps.
fn measured(doc: &str, open: impl Fn(&El, usize) -> bool) -> (usize, usize, usize, usize) {
    let text = XmlText::new(doc.as_bytes()).unwrap();
    let limits = PullLimits { xml: XmlLimits::default(), max_document_nodes: usize::MAX };
    let mut walk = text.walk(&limits, ParseOptions::default());
    let (mut most, mut places, mut largest, mut all) = (0usize, 0usize, 0usize, 0usize);
    while walk.next(&open).unwrap().is_some() {
        most = most.max(held(&walk));
        places = places.max(walk.parser.stack.iter().map(|el| el.children.capacity()).max().unwrap_or(0));
        largest = largest.max(walk.last_items());
        all += walk.last_items();
    }
    (most, places, largest, all)
}

#[test]
fn a_walk_over_a_hundred_thousand_children_holds_one_of_them_at_a_time() {
    // Each child is an element with an attribute, and nineteen in it of the same: forty items. They stand in a list in the root, which has two attributes.
    let child = format!("<s n=\"1\">{}</s>", "<c n=\"1\"/>".repeat(19));
    let doc = format!("<r k=\"1\" l=\"2\"><l>{}</l></r>", child.repeat(100_000));
    let (most, places, largest, all) = measured(&doc, |_, depth| depth <= 2);
    assert_eq!((largest, all), (40, 4_000_004), "a step is a child, and the steps are the document");
    // Between two steps: the names of the two open elements, no attribute of theirs and no child, in a list that never grew.
    assert_eq!(most, 2);
    assert!(places <= 4, "{places} places");
}

#[test]
fn an_element_that_was_opened_and_left_is_let_go_as_a_child_given_whole_is() {
    let doc = format!("<r><l>{}</l></r>", "<s n=\"1\"><c/>t<c></c></s>".repeat(5_000));
    let (most, places, largest, all) = measured(&doc, |_, _| true);
    assert_eq!((largest, all), (2, 25_002));
    // The names on the way from the root to a `c` that is open.
    assert_eq!(most, 4);
    assert!(places <= 4, "{places} places");
}

#[test]
fn a_run_of_text_goes_on_over_references_and_ends_at_markup() {
    let text = XmlText::new(b"<a>x&amp;y&#65;&lt;<b/>z&gt;</a>").unwrap();
    let limits = PullLimits { xml: XmlLimits { max_nodes: 1, ..XmlLimits::default() }, max_document_nodes: usize::MAX };
    let mut walk = text.walk(&limits, ParseOptions::default());
    let mut runs = Vec::new();
    while let Some(step) = walk.next(|_, _| true).unwrap() {
        if let Step::Whole(Node::Text(run)) = step {
            runs.push((run, walk.last_items()));
        }
    }
    assert_eq!(runs, [("x&yA<".to_owned(), 1), ("z>".to_owned(), 1)]);
}
