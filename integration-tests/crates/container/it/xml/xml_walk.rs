//! The walk over an XML part: the steps it gives are the tree and the bytes of the part whatever elements are opened, what a tree refuses it refuses in the same words, and
//! what it holds is one step. The law itself is the fuzz target's (`crates/container/fuzz/src/walk.rs`), held here on written documents and on a seeded run of generated ones.

use diacraft_container::XmlLimits;
use diacraft_container::xml::{El, Node, ParseOptions, PullLimits, Step, XmlError, XmlText, parse_with, parse_with_options};
use diacraft_testkit_base::rng::SplitMix;

use super::xml::STYLES;
use super::xml_pull::DOCS;
use crate::canon::canon_fuzz::harness::walk::{CHOICES, Walked, a_step_is_held_to, check, places_join, same_as_the_tree, tree_of, utf16, walked};

/// The other documents that the tests of the tree read (`xml.rs`), and ones that write the same thing in more than one way: quotes of both kinds, references in values and in
/// text, an element of no content in both forms, every kind of line break, one byte order mark and two. The last is the page part.
const MORE: [&str; 15] = [
    STYLES,
    "<m a='1'><n/></m>",
    "<a>x\r\ny\rz\nw\r\n</a>",
    "<a><!--c\r\nd\re--><![CDATA[f\r\ng\rh]]><?p  i\r\nj\rk?></a>",
    "<a>caf\u{e9}</a>",
    "<a>p&#13;q\r\nr</a>",
    "<?xml version=\"1.0\"?><a k=\"\u{4E00}\u{1F600}v\">\u{4E01}\r\n\u{4E02}</a>",
    "\r\n<a/>\r\n",
    "<a><?pi data?><?pi?></a>",
    "\u{FEFF}<?xml version='1.0'?>\n<!-- one --><?two?>\n<a b='1&#10;2' c=\"'\"><b></b><b/>x&lt;y&#65;<!-- k --><b d='\"'>t</b ></a >\n<!-- z -->",
    "<a><![CDATA[]]><![CDATA[x]]>y<![CDATA[z]]></a>",
    "<a>&lt;b&gt;<b/>&amp;</a>",
    "<a><a><a><a/></a><a></a></a>\n</a>",
    "\u{FEFF}\u{FEFF}<a><b/>t</a>",
    "<PageContents xmlns='urn:p' xmlns:o='urn:o'><Shapes>\n<Shape ID='1'><Cell N='A'></Cell></Shape><!-- one -->\n\
        <Shape ID='2'><Cell N='B' V='x&#xA;y'/></Shape><o:note k='1'>n</o:note>\n<Shape ID='3'/></Shapes></PageContents>",
];

/// A page of a drawing as another program may write it: the shapes stand in `Shapes`, with everything that a part may hold beside them.
const PAGE: &str = "\u{FEFF}<?xml version=\"1.0\" encoding=\"UTF-8\"?>\r\n<!-- before --><PageContents xmlns='urn:p' a='it&#10;is'>\r\n\
    <Shapes><Shape ID='1'><Cell N='PinX' V='1'/></Shape><!-- between --><Shape ID=\"2\"></Shape>x &amp; y&#65;z<![CDATA[c<d]]><?note d?></Shapes>\
    <Connects/>\r\n\
    </PageContents>\r\n<!-- after -->";

/// Pieces of a generated document: every kind of node, in more than one form, and what makes a document no document.
const PIECES: [&str; 40] = [
    "<a>",
    "<a>",
    "<b x='1' y=\"2\">",
    "<c >",
    "</a>",
    "</a>",
    "</b>",
    "</c >",
    "<a/>",
    "<b x='&#10;&lt;'/>",
    "<c x=\"'\" />",
    "<b></b>",
    "<a><b><c/></b></a>",
    "<b>t<c>u</c></b>",
    "t",
    " ",
    "\r\n",
    "\r",
    "&amp;",
    "&#65;",
    "\u{4E00}",
    ">",
    "<![CDATA[c<d]]>",
    "<![CDATA[]]>",
    "<!-- k -->",
    "<!---->",
    "<?p d?>",
    "<?p?>",
    "<a b='1' c='2' d='3'>u</a>",
    "\u{FEFF}",
    "<?xml version='1.0'?>",
    "<!DOCTYPE a SYSTEM 'a.dtd'>",
    "&x;",
    "&",
    "<",
    "]]>",
    "\u{1}",
    "<b x='1' x='2'/>",
    "<!-- a -- b -->",
    "<1/>",
];

fn limits() -> PullLimits {
    PullLimits { xml: XmlLimits::default(), max_document_nodes: usize::MAX }
}

/// The elements of [`PAGE`] that hold a list.
fn lists(el: &El) -> bool {
    ["PageContents", "Shapes", "Connects"].contains(&el.name.as_str())
}

/// The words of what a tree of `bytes` and every walk over them refuse them with.
fn refusal(bytes: &[u8], limits: &XmlLimits) -> String {
    let tree = parse_with(bytes, limits).expect_err("the tree refuses it");
    let of_all = PullLimits { xml: limits.clone(), max_document_nodes: limits.max_nodes };
    for choice in 0..CHOICES {
        let walk = walked(bytes, &of_all, ParseOptions::default(), choice);
        assert_eq!(walk.as_ref(), Err(&tree), "choice {choice}: {}", String::from_utf8_lossy(bytes));
    }
    tree.to_string()
}

#[test]
fn the_steps_of_a_walk_put_together_are_the_tree_whatever_is_opened() {
    for doc in DOCS.into_iter().chain(MORE).chain([PAGE]) {
        let tree = parse_with(doc.as_bytes(), &XmlLimits::default()).unwrap();
        for choice in 0..CHOICES {
            let walk = walked(doc.as_bytes(), &limits(), ParseOptions::default(), choice).unwrap();
            assert_eq!(tree_of(&walk.steps), tree, "choice {choice}: {doc:?}");
        }
    }
    // A document with what is read only when it is asked for: the walk takes the options of a parse.
    let doctype = "<!DOCTYPE m PUBLIC '-//A//B' \"m.dtd\">\n<m><n/>&amp;</m>";
    let options = ParseOptions { allow_external_doctype: true, allow_empty_doctype: true, allow_legacy_encodings: true };
    let ascii = "<?xml version=\"1.0\" encoding=\"US-ASCII\"?><m><n/>t</m>";
    for doc in [doctype, ascii] {
        let tree = parse_with_options(doc.as_bytes(), &XmlLimits::default(), options, &mut diacraft_container::Work::default()).unwrap();
        for choice in 0..CHOICES {
            assert_eq!(tree_of(&walked(doc.as_bytes(), &limits(), options, choice).unwrap().steps), tree, "choice {choice}: {doc:?}");
            assert!(walked(doc.as_bytes(), &limits(), ParseOptions::default(), choice).is_err(), "choice {choice}: {doc:?} is refused by default");
        }
    }
}

#[test]
fn a_walk_asks_at_each_child_of_an_open_element_and_gives_everything_that_stands_in_it() {
    let text = XmlText::new(PAGE.as_bytes()).unwrap();
    let mut walk = text.walk(&limits(), ParseOptions::default());
    let mut asked: Vec<(String, usize, usize)> = Vec::new();
    let mut given: Vec<(&str, &str, usize)> = Vec::new();
    while let Some(step) = walk
        .next(|el, depth| {
            asked.push((el.name.clone(), el.attrs.len(), depth));
            lists(el)
        })
        .unwrap()
    {
        let kind = match step {
            Step::Enter(el) => {
                assert!(el.children.is_empty());
                "enter"
            }
            Step::Whole(Node::El(_)) => "element",
            Step::Whole(Node::Text(_)) => "text",
            Step::Whole(Node::CData(_)) => "cdata",
            Step::Whole(Node::Comment(_)) => "comment",
            Step::Whole(Node::Pi { .. }) => "instruction",
            Step::Leave => "leave",
        };
        let span = walk.span().unwrap();
        assert_eq!(span.end, walk.position() + 3, "the place counts the mark, and the position is in the text after it");
        given.push((kind, &PAGE[span], walk.last_items()));
    }
    let want = [
        ("enter", "<PageContents xmlns='urn:p' a='it&#10;is'>", 3),
        ("text", "\r\n", 1),
        ("enter", "<Shapes>", 1),
        ("element", "<Shape ID='1'><Cell N='PinX' V='1'/></Shape>", 5),
        ("comment", "<!-- between -->", 1),
        ("element", "<Shape ID=\"2\"></Shape>", 2),
        ("text", "x &amp; y&#65;z", 1),
        ("cdata", "<![CDATA[c<d]]>", 1),
        ("instruction", "<?note d?>", 1),
        ("leave", "</Shapes>", 0),
        ("enter", "<Connects/>", 1),
        ("leave", "", 0),
        ("text", "\r\n", 1),
        ("leave", "</PageContents>", 0),
    ];
    assert_eq!(given, want);
    // The root, what stands in it and what stands in `Shapes`, each once, with its attributes; never the cell inside a shape that is not opened.
    let names: Vec<(&str, usize, usize)> = asked.iter().map(|(name, attrs, depth)| (name.as_str(), *attrs, *depth)).collect();
    assert_eq!(names, [("PageContents", 2, 1), ("Shapes", 0, 2), ("Shape", 1, 3), ("Shape", 1, 3), ("Connects", 0, 2)]);
}

#[test]
fn the_places_of_the_steps_one_after_another_are_the_part_from_the_roots_start_to_its_end() {
    for doc in DOCS.into_iter().chain(MORE).chain([PAGE]) {
        for choice in 0..CHOICES {
            let walk = walked(doc.as_bytes(), &limits(), ParseOptions::default(), choice).unwrap();
            assert!(!walk.steps.is_empty(), "{doc:?}");
            places_join(doc.as_bytes(), &walk.steps, ParseOptions::default());
        }
    }
    // Before a step is given the place is empty, and a second mark, which the reader drops, is no part of the root's tag.
    let marks = "\u{FEFF}\u{FEFF}<a><b/>t</a>";
    let text = XmlText::new(marks.as_bytes()).unwrap();
    let mut walk = text.walk(&limits(), ParseOptions::default());
    assert_eq!(walk.span(), Some(6..6));
    walk.next(|_, _| true).unwrap();
    assert_eq!(walk.span().map(|span| &marks[span]), Some("<a>"));
}

#[test]
fn what_a_tree_refuses_a_walk_refuses_in_the_same_words_and_at_the_same_place() {
    let cases: [(&str, &str); 14] = [
        ("<a><b/><c>", "XML is not well-formed at byte 10: the element <c> is never closed"),
        ("<a><b/>text", "XML is not well-formed at byte 11: the element <a> is never closed"),
        ("<a><b/><c></a>", "XML is not well-formed at byte 10: ill-formed document: expected `</c>`, but `</a>` was found"),
        ("<!DOCTYPE a [<!ENTITY x \"y\">]><a/>", "XML at byte 0 has a DTD, which is refused"),
        ("<a><b>t&x;</b></a>", "XML at byte 7 has a reference to the entity &x;, which is refused"),
        ("<a><b/></a><a/>", "XML is not well-formed at byte 11: more than one root element"),
        ("<a/><a/>", "XML is not well-formed at byte 4: more than one root element"),
        ("<a><b/></a>text", "XML is not well-formed at byte 11: text outside the root element"),
        ("<a><b/></a><![CDATA[c]]>", "XML is not well-formed at byte 11: CDATA outside the root element"),
        ("<a><b/>\u{1}</a>", "XML is not well-formed at byte 7: the character U+0001 is not allowed in XML"),
        ("<a><b/>x]]>y</a>", "XML is not well-formed at byte 7: `]]>` in character data"),
        ("<a><b c=\"1\"d=\"2\"/></a>", "XML is not well-formed at byte 3: attributes that are not separated by white space"),
        ("  <!-- none -->  ", "XML is not well-formed at byte 17: no root element"),
        ("\u{FEFF}<a><b/></a>text", "XML is not well-formed at byte 14: text outside the root element"),
    ];
    for (doc, words) in cases {
        assert_eq!(refusal(doc.as_bytes(), &XmlLimits::default()), words, "{doc:?}");
    }
    // The depth is that of the part, whatever is opened above it.
    let nested = |levels: usize| "<a>".repeat(levels) + &"</a>".repeat(levels);
    assert_eq!(refusal(nested(201).as_bytes(), &XmlLimits::default()), "XML is nested deeper than 200 elements");
    for choice in 0..CHOICES {
        assert!(walked(nested(200).as_bytes(), &limits(), ParseOptions::default(), choice).is_ok(), "choice {choice}");
    }
    // A name or a value past the limit of an attribute, on an element that is opened and on one that is not.
    let short = XmlLimits { max_attr_bytes: 3, ..XmlLimits::default() };
    assert_eq!(refusal(b"<a><b c=\"1234\"/></a>", &short), "an XML attribute is longer than 3 bytes");
}

#[test]
fn the_limit_of_the_document_counts_what_is_opened_and_what_is_given_whole() {
    // The root and its attribute, a run of text with a reference in it, a comment, an element of two attributes with an element in it, and an instruction.
    let doc = "<a x=\"1\">t&amp;u<!--c--><b y=\"1\" z=\"2\"><c/></b><?p d?></a>";
    let items = 2 + 1 + 1 + 4 + 1;
    for choice in 0..CHOICES {
        let exact = PullLimits { max_document_nodes: items, ..limits() };
        let walk = walked(doc.as_bytes(), &exact, ParseOptions::default(), choice).unwrap();
        assert_eq!(walk.steps.iter().map(|given| given.items).sum::<usize>(), items, "choice {choice}: the steps have the document's items");
    }
    let one_less = XmlLimits { max_nodes: items - 1, ..XmlLimits::default() };
    assert_eq!(refusal(doc.as_bytes(), &one_less), "XML has more than 8 items");
}

#[test]
fn the_steps_before_the_damage_are_given() {
    let text = XmlText::new(b"<a><b>1</b>two<c>3</d></a>").unwrap();
    let mut walk = text.walk(&limits(), ParseOptions::default());
    let mut given = Vec::new();
    let error = loop {
        match walk.next(|_, depth| depth == 1) {
            Ok(Some(_)) => given.push(walk.span().unwrap()),
            Ok(None) => panic!("the document is damaged"),
            Err(error) => break error,
        }
    };
    assert_eq!(given, [0..3, 3..11, 11..14]);
    assert_eq!(error.to_string(), "XML is not well-formed at byte 18: ill-formed document: expected `</c>`, but `</d>` was found");
}

#[test]
fn a_child_past_its_limit_is_refused_at_the_item_that_passes_it_and_not_after_its_tree_is_made() {
    // A child of a million items, itself among them, in an element of an element.
    let doc = format!("<a><l><b/><b>{}</b></l></a>", "<d/>".repeat(999_999));
    let text = XmlText::new(doc.as_bytes()).unwrap();
    let small = PullLimits { xml: XmlLimits { max_nodes: 1_000, ..XmlLimits::default() }, max_document_nodes: usize::MAX };
    let mut walk = text.walk(&small, ParseOptions::default());
    for _ in 0..3 {
        assert!(walk.next(|_, depth| depth <= 2).unwrap().is_some());
    }
    let before = walk.events();
    assert_eq!(walk.next(|_, depth| depth <= 2), Err(XmlError::TooManyNodes { limit: 1_000 }));
    assert_eq!(walk.events() - before, 1_001, "each element is one event: the child's tag and the thousand that follow it");
    // Opened, the same child is read within that limit: its items are steps of their own.
    let mut walk = text.walk(&small, ParseOptions::default());
    let mut items = 0;
    while walk.next(|_, _| true).unwrap().is_some() {
        items += walk.last_items();
    }
    assert_eq!(items, 1_000_003);
}

#[test]
fn the_limit_of_the_next_step_is_set_between_steps_and_the_items_of_the_last_one_are_told() {
    // Shapes of 10, 60 and 200 items, with text between them, in a limit that is made larger and smaller as they are read.
    let shape = |items: usize| format!("<b>{}</b>", "<d/>".repeat(items - 1));
    let doc = format!("<a><l>{} {} {}</l></a>", shape(10), shape(60), shape(200));
    let text = XmlText::new(doc.as_bytes()).unwrap();
    let begun = PullLimits { xml: XmlLimits { max_nodes: 50, ..XmlLimits::default() }, max_document_nodes: usize::MAX };
    let opened = |_: &El, depth: usize| depth <= 2;
    let mut walk = text.walk(&begun, ParseOptions::default());
    assert_eq!(walk.last_items(), 0, "none given yet");
    let mut items = Vec::new();
    // The root, the list and the shape of 10; then, in a limit that this shape is past, the text after it; then the shape of 60 in a limit of its size, and its text.
    for limit in [50, 50, 50, 9, 60, 1] {
        walk.set_child_items(limit);
        walk.next(opened).unwrap();
        items.push(walk.last_items());
    }
    assert_eq!(items, [1, 1, 10, 1, 60, 1]);
    walk.set_child_items(199);
    assert_eq!(walk.next(opened), Err(XmlError::TooManyNodes { limit: 199 }));
    // Lowered between two shapes, it refuses the second.
    let mut walk = text.walk(&begun, ParseOptions::default());
    for _ in 0..4 {
        walk.next(opened).unwrap();
    }
    walk.set_child_items(10);
    assert_eq!(walk.next(opened), Err(XmlError::TooManyNodes { limit: 10 }));
}

/// The steps of a walk and their items, without their places.
fn without_places(walk: Walked) -> Vec<(Step, usize)> {
    walk.steps.into_iter().map(|given| (given.step, given.items)).collect()
}

#[test]
fn a_part_in_utf16_gives_the_same_steps_and_no_places() {
    for doc in DOCS.into_iter().chain(MORE).chain([PAGE]) {
        // Its declaration would say UTF-8, which these bytes are not.
        let doc = doc.replace(" encoding=\"UTF-8\"", "");
        let doc = doc.trim_start_matches('\u{FEFF}');
        for choice in 0..CHOICES {
            let bytes = walked(doc.as_bytes(), &limits(), ParseOptions::default(), choice).unwrap();
            let units = walked(&utf16(doc), &limits(), ParseOptions::default(), choice).unwrap();
            assert!(!units.steps.is_empty() && units.steps.iter().all(|given| given.span.is_none()), "choice {choice}: {doc:?}");
            assert!(bytes.steps.iter().all(|given| given.span.is_some()), "choice {choice}: {doc:?}");
            assert_eq!(units.events, bytes.events, "choice {choice}: {doc:?}");
            assert_eq!(without_places(units), without_places(bytes), "choice {choice}: {doc:?}");
        }
    }
    // The place is missing before the first step too, and the position is in the decoded text.
    let doc = "<a><b/>\u{4E00}</a>\n";
    let bytes = utf16(doc);
    let text = XmlText::new(&bytes).unwrap();
    let mut walk = text.walk(&limits(), ParseOptions::default());
    assert_eq!(walk.span(), None);
    walk.finish().unwrap();
    assert_eq!((walk.span(), walk.position()), (None, doc.len()));
}

#[test]
fn a_walk_that_is_finished_early_reads_the_rest_and_refuses_what_is_wrong_in_it() {
    let begin = |doc: &'static str| {
        let text = XmlText::new(doc.as_bytes()).unwrap();
        let small = PullLimits { xml: XmlLimits { max_nodes: 3, ..XmlLimits::default() }, max_document_nodes: 12 };
        let mut walk = text.walk(&small, ParseOptions::default());
        walk.next(|_, _| true).unwrap();
        let finished = walk.finish();
        (finished, walk.position(), walk.next(|_, _| true))
    };
    // The list that is left has more items than a step may have: nobody is given it, and only the document's limit holds it.
    let doc = "<a><l><b/><b/><b/><b/></l>t</a> <!-- after --> ";
    assert_eq!(begin(doc), (Ok(()), doc.len(), Ok(None)));
    let (finished, ..) = begin("<a><l><b/><b/><b/><b/><b/><b/><b/><b/><b/><b/><b/></l></a>");
    assert_eq!(finished, Err(XmlError::TooManyNodes { limit: 12 }));
    for (doc, words) in [
        ("<a><b/></a><b/>", "XML is not well-formed at byte 11: more than one root element"),
        ("<a><b/></a>t", "XML is not well-formed at byte 11: text outside the root element"),
        ("<a><b>", "XML is not well-formed at byte 6: the element <b> is never closed"),
    ] {
        assert_eq!(begin(doc).0.map_err(|e| e.to_string()), Err(words.to_owned()), "{doc:?}");
    }
    // The steps end with the root, and what follows it is read when the walk is finished.
    let text = XmlText::new(b"<a/>text").unwrap();
    let mut walk = text.walk(&limits(), ParseOptions::default());
    assert_eq!(walk.next(|_, _| false), Ok(Some(Step::Whole(Node::El(El { name: "a".to_owned(), ..El::default() })))));
    assert_eq!((walk.next(|_, _| true), walk.next(|_, _| true)), (Ok(None), Ok(None)));
    assert_eq!(walk.position(), 4);
    assert!(walk.finish().is_err());
}

/// 6,000 documents: two in three are a root around pieces that are well-formed on their own or nearly, the others any pieces at all.
#[test]
fn the_law_of_the_fuzz_target_holds_on_generated_documents() {
    let mut random = SplitMix(0x5EED_0A1C);
    let mut read = 0usize;
    for _ in 0..6_000 {
        let whole = random.below(3) > 0;
        let (first, last) = if whole { ("<r>", "</r>") } else { ("", "") };
        let mut data: Vec<u8> = vec![random.below(256) as u8, random.below(24) as u8, random.below(256) as u8];
        if random.below(4) > 0 {
            data[2] &= !4;
        }
        data.extend(first.bytes());
        for _ in 0..random.below(12) {
            // The first eight are tags with no partner, and those from the thirtieth on are mostly faults.
            let piece = if whole && random.below(8) > 0 { 8 + random.below(21) } else { random.below(PIECES.len()) };
            data.extend(PIECES[piece].bytes());
        }
        data.extend(last.bytes());
        check(&data);
        read += usize::from(parse_with(&data[3..], &XmlLimits::default()).is_ok());
    }
    assert!(read > 1_500, "the run is on documents that are read as well as on those that are refused: {read}");
}

#[test]
fn the_law_of_the_fuzz_target_holds_on_the_written_documents() {
    let options = ParseOptions { allow_external_doctype: true, allow_empty_doctype: true, allow_legacy_encodings: true };
    for doc in DOCS.into_iter().chain(MORE).chain([PAGE]) {
        for choice in 0..CHOICES {
            for max_nodes in [0, 1, 2, 5, 8, 1_000] {
                let limits = XmlLimits { max_nodes, ..XmlLimits::default() };
                same_as_the_tree(doc.as_bytes(), &limits, options, choice);
                a_step_is_held_to(max_nodes, doc.as_bytes(), &XmlLimits::default(), options, choice);
            }
        }
    }
}
