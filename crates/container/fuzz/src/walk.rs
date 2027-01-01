//! The properties of the fuzz target `xml_walk`: a walk over a document says what a tree of it says, whatever elements are opened, and gives each step the bytes it stands
//! in. The container's tests hold the walk to the same law (`integration-tests/crates/container/it/xml/xml_walk.rs`).

use std::ops::Range;

use diacraft_container::xml::{
    El, Node, ParseOptions, PullLimits, Step, XmlError, XmlText, declares_windows_1252, parse_with_options, split_document,
};
use diacraft_container::{Work, XmlLimits};

/// The choices of elements that [`opens`] makes.
pub const CHOICES: u8 = 5;

/// What a walk that read its document to the end gave.
#[derive(Debug, PartialEq)]
pub struct Walked {
    pub steps: Vec<Given>,
    /// The events the walk read.
    pub events: u64,
}

/// A step of a walk.
#[derive(Debug, PartialEq)]
pub struct Given {
    pub step: Step,
    pub span: Option<Range<usize>>,
    pub items: usize,
}

/// Whether `choice` opens the element `el` at `depth`: none, the root, two levels, all, or the root and about half of the rest, by their names and attributes.
pub fn opens(choice: u8, el: &El, depth: usize) -> bool {
    match choice % CHOICES {
        0 => false,
        1 => depth == 1,
        2 => depth <= 2,
        3 => true,
        _ => depth == 1 || (el.name.bytes().map(usize::from).sum::<usize>() + el.attrs.len()) % 2 == 1,
    }
}

/// The steps of a walk over `bytes` that opens what `choice` says, read to the end of the document.
pub fn walked(bytes: &[u8], limits: &PullLimits, options: ParseOptions, choice: u8) -> Result<Walked, XmlError> {
    let text = XmlText::new(bytes)?;
    let mut walk = text.walk(limits, options);
    let mut steps = Vec::new();
    while let Some(step) = walk.next(|el, depth| opens(choice, el, depth))? {
        steps.push(Given { step, span: walk.span(), items: walk.last_items() });
    }
    walk.finish()?;
    Ok(Walked { steps, events: walk.events() })
}

/// The tree that `steps` are the pieces of.
pub fn tree_of(steps: &[Given]) -> El {
    // The elements entered and not left yet, the innermost last, under one that takes the root.
    let mut stack = vec![El::default()];
    for given in steps {
        let done = match &given.step {
            Step::Enter(el) => {
                assert!(el.children.is_empty(), "an element is entered with no children: {el:?}");
                stack.push(el.clone());
                continue;
            }
            Step::Whole(node) => node.clone(),
            Step::Leave => Node::El(stack.pop().expect("an element is entered before it is left")),
        };
        stack.last_mut().expect("what is left was entered").children.push(done);
    }
    assert_eq!(stack.len(), 1, "every element that is entered is left");
    match stack.pop().map(|above| above.children).as_deref() {
        Some([Node::El(root)]) => root.clone(),
        other => panic!("the steps are one root: {other:?}"),
    }
}

/// Holds a walk over `bytes` that opens what `choice` says to the tree of the same bytes within the same limits: the same tree from as many events, or the same refusal.
pub fn same_as_the_tree(bytes: &[u8], limits: &XmlLimits, options: ParseOptions, choice: u8) {
    let mut work = Work::default();
    let tree = parse_with_options(bytes, limits, options, &mut work);
    let of_all = PullLimits { xml: limits.clone(), max_document_nodes: limits.max_nodes };
    match (tree, walked(bytes, &of_all, options, choice)) {
        (Ok(tree), Ok(walk)) => {
            assert_eq!(tree_of(&walk.steps), tree, "choice {choice}");
            assert_eq!(walk.events, work.xml_events, "choice {choice}");
            places_join(bytes, &walk.steps, options);
        }
        (Err(tree), Err(walk)) => assert_eq!(walk, tree, "choice {choice}"),
        (tree, walk) => panic!("choice {choice}: the tree is {tree:?}, and the walk {walk:?}"),
    }
}

/// The places of the steps, one after another, are the part from the root's start to its end, and each holds the markup of its own step. A part in UTF-16 has none.
pub fn places_join(bytes: &[u8], steps: &[Given], options: ParseOptions) {
    let Some((start, end)) = split_document(bytes).filter(|_| !(options.allow_legacy_encodings && declares_windows_1252(bytes))) else {
        assert!(steps.iter().all(|given| given.span.is_none()), "a part in UTF-16 has no places");
        return;
    };
    let mut at = start;
    for Given { step, span, .. } in steps {
        let span = span.clone().expect("a part in UTF-8 has places");
        assert_eq!(span.start, at, "a step begins where the one before it ends: {step:?}");
        at = span.end;
        let markup = bytes.get(span).expect("a place in the part");
        match step {
            Step::Enter(el) => assert!(markup.starts_with(format!("<{}", el.name).as_bytes()) && markup.ends_with(b">"), "{step:?}"),
            Step::Leave => assert!(markup.is_empty() || markup.starts_with(b"</") && markup.ends_with(b">"), "{step:?}"),
            Step::Whole(node) => {
                let alone = [b"<alone>".as_slice(), markup, b"</alone>"].concat();
                let limits = XmlLimits { max_depth: usize::MAX, ..XmlLimits::default() };
                let tree = parse_with_options(&alone, &limits, options, &mut Work::default()).expect("the markup of a step is well-formed");
                assert_eq!(tree.children, std::slice::from_ref(node), "the markup of a step says what the step says");
            }
        }
    }
    assert_eq!(at, end, "the last step ends where the root does");
}

/// With a limit of `most` items a step, a walk gives the steps before the first one past it and refuses that one, and reads the same document when none is.
pub fn a_step_is_held_to(most: usize, bytes: &[u8], limits: &XmlLimits, options: ParseOptions, choice: u8) {
    let of = |max_nodes: usize| PullLimits { xml: XmlLimits { max_nodes, ..limits.clone() }, max_document_nodes: limits.max_nodes };
    let Ok(free) = walked(bytes, &of(limits.max_nodes), options, choice) else { return };
    let held = walked(bytes, &of(most), options, choice);
    if free.steps.iter().all(|given| given.items <= most) {
        assert_eq!(held, Ok(free), "choice {choice}");
    } else {
        assert_eq!(held, Err(XmlError::TooManyNodes { limit: most }), "choice {choice}");
    }
}

/// `text` as UTF-16 with a byte order mark, little endian.
pub fn utf16(text: &str) -> Vec<u8> {
    [0xFF, 0xFE].into_iter().chain(text.encode_utf16().flat_map(u16::to_le_bytes)).collect()
}

/// The target: the first byte chooses what is opened, the second the most items of a step, the third the options and whether the document is held to few items, and the
/// rest is the document, in the bytes it is and as UTF-16.
pub fn check(data: &[u8]) {
    let [choice, most, flags, document @ ..] = data else { return };
    let options =
        ParseOptions { allow_external_doctype: flags & 1 != 0, allow_empty_doctype: flags & 32 != 0, allow_legacy_encodings: flags & (2 | 128) != 0 };
    let max_nodes = if flags & 4 != 0 { usize::from(flags >> 3) } else { 3000 };
    let limits = XmlLimits { max_depth: 24, max_nodes, max_attr_bytes: 256 };
    let hold = |bytes: &[u8]| {
        same_as_the_tree(bytes, &limits, options, *choice);
        a_step_is_held_to(usize::from(*most), bytes, &limits, options, *choice);
    };
    hold(document);
    if let Ok(text) = std::str::from_utf8(document) {
        hold(&utf16(text));
    }
}
