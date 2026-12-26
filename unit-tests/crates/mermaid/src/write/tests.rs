//! A page in plain values written as a flowchart: the whole texts of the test vectors as far as they are the writer's, the limits and the refusals.

use diacraft_testkit_base::rng::SplitMix;

use super::{Dress, Form, Item, Join, Page, Tint, kept_form, write};
use crate::arrow::{Mark, Stroke};
use crate::header::Direction;
use crate::outline::Outline;
use crate::{ErrorKind, Flowchart, MAX_LABEL_CHARS, MAX_LINKS, MAX_NODES, read};

fn item(id: &str, label: &str, form: Form) -> Item {
    Item { id: id.to_owned(), label: label.to_owned(), parent: None, form, style: Dress::default() }
}

fn node(id: &str, label: &str) -> Item {
    item(id, label, Form::Outline(Outline::Process))
}

fn subgraph(id: &str, title: &str, parent: Option<usize>) -> Item {
    Item { parent, ..item(id, title, Form::Subgraph) }
}

/// A link as `-->` draws one.
fn link(from: usize, to: usize) -> Join {
    Join { from, to, stroke: Stroke::Normal, begin: None, end: Some(Mark::Point), label: String::new(), style: Dress::default() }
}

fn page(direction: Direction, items: Vec<Item>, links: Vec<Join>) -> Page {
    Page { direction, items, links, ..Page::default() }
}

fn text(page: &Page) -> String {
    write(page).unwrap_or_else(|error| panic!("{error}: {page:?}"))
}

fn back(page: &Page) -> Flowchart {
    read(text(page).as_bytes()).unwrap()
}

/// The words of the refusal of `page`, and its kind.
fn refused(page: &Page) -> (ErrorKind, String) {
    let error = write(page).expect_err("a refusal");
    (error.kind, error.words)
}

/// What a text that is opened again gives for `text`: without the blanks at the ends of its lines and the empty lines round it.
fn kept_of(text: &str) -> String {
    let lines: Vec<&str> = text.split('\n').map(|line| line.trim_matches([' ', '\t'])).collect();
    lines.join("\n").trim_matches('\n').to_owned()
}

#[test]
fn a_flowchart_has_its_header_its_nodes_and_then_its_links() {
    let items = vec![node("A", "Start"), item("B", "Is it?", Form::Outline(Outline::Decision)), item("C", "End", Form::Outline(Outline::Terminator))];
    let links = vec![link(0, 1), Join { label: "Yes".to_owned(), ..link(1, 2) }];
    let wanted = "flowchart LR\n    A[\"Start\"]\n    B{\"Is it?\"}\n    C([\"End\"])\n    A --> B\n    B -->|\"Yes\"| C\n";
    assert_eq!(text(&page(Direction::LeftToRight, items, links)), wanted);
}

#[test]
fn each_direction_has_its_word() {
    for (direction, word) in
        [(Direction::TopToBottom, "TB"), (Direction::BottomToTop, "BT"), (Direction::LeftToRight, "LR"), (Direction::RightToLeft, "RL")]
    {
        let page = page(direction, vec![node("A", "a")], vec![]);
        assert_eq!(text(&page), format!("flowchart {word}\n    A[\"a\"]\n"));
        assert_eq!(back(&page).direction, direction);
    }
}

/// As values: a shape with no text is written with a blank one, and opens with none.
#[test]
fn a_node_with_no_text_is_written_with_one_blank() {
    let items = vec![node("n1", "Pay"), item("n2", "OK?", Form::Outline(Outline::Decision)), item("n3", "", Form::Outline(Outline::Document))];
    let page = page(Direction::TopToBottom, items, vec![link(0, 1), link(1, 2)]);
    let wanted = "flowchart TB\n    n1[\"Pay\"]\n    n2{\"OK?\"}\n    n3@{ shape: doc, label: \" \" }\n    n1 --> n2\n    n2 --> n3\n";
    assert_eq!(text(&page), wanted);
    let labels: Vec<String> = back(&page).nodes.into_iter().map(|node| node.label).collect();
    assert_eq!(labels, ["Pay", "OK?", ""]);
    let empty = page_of_one(node("A", ""));
    assert_eq!(text(&empty), "flowchart TB\n    A[\" \"]\n");
    assert_eq!(back(&empty).nodes[0].label, "");
}

fn page_of_one(item: Item) -> Page {
    page(Direction::TopToBottom, vec![item], vec![])
}

#[test]
fn a_shape_with_a_name_of_its_own_is_written_by_it() {
    let page = page_of_one(item("A", "x", Form::Named("bolt")));
    assert_eq!(text(&page), "flowchart TB\n    A@{ shape: bolt, label: \"x\" }\n");
    assert_eq!(back(&page).nodes[0].kept.as_deref(), Some("bolt"));
    assert_eq!(refused(&page_of_one(item("A", "x", Form::Named("no such shape")))).0, ErrorKind::Unwritable);
}

#[test]
fn what_a_flowchart_would_take_out_of_a_text_is_written_as_codes() {
    for (given, written) in [
        ("He said \"no\"", "He said #34;no#34;"),
        ("a & b <c>", "a #38; b #60;c#62;"),
        ("C# and #5; x", "C# and #35;5; x"),
        ("C:\\new\nline 2", "C:#92;new<br>line 2"),
        ("50%% off", "50#37;% off"),
        ("`code`", "#96;code#96;"),
        ("Set direction TB here", "Set #100;irection TB here"),
        ("my style is:\"x\"", "my #115;tyle is:#34;x#34;"),
        ("Choose a style", "Choose a style"),
        ("classDef a: direction TB", "#99;lassDef a: #100;irection TB"),
        ("[x] {y} (z) |w| end", "[x] {y} (z) |w| end"),
    ] {
        let page = page_of_one(node("A", given));
        assert_eq!(text(&page), format!("flowchart TB\n    A[\"{written}\"]\n"), "{given}");
        assert_eq!(back(&page).nodes[0].label, given, "{given}");
    }
}

#[test]
fn a_hostile_text_stays_in_its_quotes_on_one_line() {
    let hostile = "\"]\nclick n1 call x()\n%%{init: {}}%%";
    let page = page_of_one(node("n1", hostile));
    let written = text(&page);
    assert_eq!(written.lines().count(), 2, "{written}");
    assert!(!written.contains("%%{"), "{written}");
    let chart = back(&page);
    assert_eq!((chart.nodes.len(), chart.nodes[0].label.as_str()), (1, hostile));
    assert_eq!(chart.notes.iter().count(), 0);
}

/// The texts are made of the characters and words that mean something to a reader of a flowchart.
#[test]
fn twenty_thousand_texts_come_back_as_they_were() {
    const PIECES: [&str; 24] = [
        "\"",
        "#",
        "&",
        ";",
        "%",
        "$",
        "<",
        ">",
        "\\",
        "`",
        "\n",
        "style",
        "classDef",
        "direction TB",
        " ",
        "a",
        "Z",
        "7",
        "_",
        "br",
        "}",
        "|",
        "]",
        "é",
    ];
    let mut stream = SplitMix(0x6D65_726D_6169_6401);
    for round in 0..20_000 {
        let given: String = (0..stream.below(24)).map(|_| PIECES[stream.below(PIECES.len())]).collect();
        let found = back(&page_of_one(node("A", &given)));
        assert_eq!((found.nodes.len(), found.nodes[0].label.as_str()), (1, kept_of(&given).as_str()), "round {round}: {given:?}");
    }
}

/// As values.
#[test]
fn the_nine_links_of_every_stroke_and_mark_are_written_one_a_line() {
    let items: Vec<Item> = "ABCDEFGHIJ".chars().map(|c| node(&c.to_string(), &c.to_string())).collect();
    let marked = |from: usize, stroke, begin, end| Join { stroke, begin, end, ..link(0, from) };
    let links = vec![
        marked(1, Stroke::Normal, None, None),
        marked(2, Stroke::Thick, None, Some(Mark::Point)),
        marked(3, Stroke::Dotted, None, Some(Mark::Point)),
        marked(4, Stroke::Invisible, None, None),
        marked(5, Stroke::Normal, None, Some(Mark::Circle)),
        marked(6, Stroke::Normal, None, Some(Mark::Cross)),
        marked(7, Stroke::Normal, Some(Mark::Point), Some(Mark::Point)),
        marked(8, Stroke::Normal, Some(Mark::Circle), Some(Mark::Circle)),
        marked(9, Stroke::Normal, Some(Mark::Cross), Some(Mark::Cross)),
    ];
    let page = page(Direction::LeftToRight, items, links);
    let written = text(&page);
    let lines: Vec<&str> = written.lines().skip(11).map(str::trim).collect();
    assert_eq!(lines, ["A --- B", "A ==> C", "A -.-> D", "A ~~~ E", "A --o F", "A --x G", "A <--> H", "A o--o I", "A x--x J"]);
    assert_eq!(back(&page).links.len(), 9);
}

#[test]
fn each_stroke_and_pair_of_marks_is_written_as_the_table_says_and_reads_back() {
    let marks = [None, Some(Mark::Point), Some(Mark::Circle), Some(Mark::Cross)];
    let wanted = [
        ["---", "-->", "--o", "--x", "<-->", "o--o", "x--x"],
        ["===", "==>", "==o", "==x", "<==>", "o==o", "x==x"],
        ["-.-", "-.->", "-.-o", "-.-x", "<-.->", "o-.-o", "x-.-x"],
    ];
    for (stroke, row) in [Stroke::Normal, Stroke::Thick, Stroke::Dotted].into_iter().zip(wanted) {
        for (end, form) in marks.into_iter().zip(&row[..4]) {
            let page = page(Direction::TopToBottom, vec![node("A", "a"), node("B", "b")], vec![Join { stroke, end, ..link(0, 1) }]);
            assert!(text(&page).ends_with(&format!("\n    A {form} B\n")), "{}", text(&page));
            assert_eq!(back(&page).links[0].end, end, "{form}");
        }
        for (mark, form) in marks[1..].iter().zip(&row[4..]) {
            let both = Join { stroke, begin: *mark, end: *mark, ..link(0, 1) };
            let page = page(Direction::TopToBottom, vec![node("A", "a"), node("B", "b")], vec![both]);
            assert!(text(&page).ends_with(&format!("\n    A {form} B\n")), "{}", text(&page));
        }
    }
}

/// A mark at the begin alone turns the link round.
#[test]
fn a_link_with_a_mark_at_its_begin_only_is_written_from_its_end() {
    let backward = Join { begin: Some(Mark::Point), end: None, label: "x".to_owned(), ..link(0, 1) };
    let page = page(Direction::TopToBottom, vec![node("A", "a"), node("B", "b")], vec![backward]);
    assert!(text(&page).ends_with("\n    B -->|\"x\"| A\n"), "{}", text(&page));
}

#[test]
fn a_pair_of_marks_that_no_link_has_is_refused() {
    let items = || vec![node("A", "a"), node("B", "b")];
    let odd = Join { begin: Some(Mark::Circle), end: Some(Mark::Point), ..link(0, 1) };
    assert_eq!(refused(&page(Direction::TopToBottom, items(), vec![odd])).0, ErrorKind::Unwritable);
    let hidden = Join { stroke: Stroke::Invisible, ..link(0, 1) };
    assert_eq!(refused(&page(Direction::TopToBottom, items(), vec![hidden])).0, ErrorKind::Unwritable);
}

#[test]
fn a_hidden_link_holds_no_text() {
    let hidden = Join { stroke: Stroke::Invisible, end: None, label: "secret".to_owned(), ..link(0, 1) };
    let page = page(Direction::TopToBottom, vec![node("A", "a"), node("B", "b")], vec![hidden]);
    assert!(text(&page).ends_with("\n    A ~~~ B\n"), "{}", text(&page));
}

#[test]
fn a_container_is_a_subgraph_with_its_members_and_a_link_may_end_at_it() {
    let inside = |id: &str, label: &str| Item { parent: Some(0), ..node(id, label) };
    let items = vec![subgraph("n1", "Team \"A\"", None), inside("n2", "a"), inside("n3", "b"), node("n4", "c")];
    let page = page(Direction::TopToBottom, items, vec![link(1, 2), link(3, 0)]);
    let wanted = "flowchart TB\n    subgraph n1 [\"Team #34;A#34;\"]\n        n2[\"a\"]\n        n3[\"b\"]\n    end\n    n4[\"c\"]\n    n2 --> n3\n    n4 --> n1\n";
    assert_eq!(text(&page), wanted);
    let chart = back(&page);
    assert_eq!((chart.nodes.len(), chart.links.len()), (3, 1));
}

/// Subgraphs in subgraphs, members that are drawn after a shape that is outside, and an empty title.
#[test]
fn members_stand_in_their_own_subgraph_wherever_they_are_drawn() {
    let inside = |id: &str, parent: usize| Item { parent: Some(parent), ..node(id, id) };
    let items = vec![subgraph("outer", "", None), node("top", "top"), subgraph("inner", "I", Some(0)), inside("a", 2), inside("b", 0)];
    let wanted = "flowchart TB\n    subgraph outer [\" \"]\n        subgraph inner [\"I\"]\n            a[\"a\"]\n        end\n        b[\"b\"]\n    end\n    top[\"top\"]\n";
    assert_eq!(text(&page(Direction::TopToBottom, items, vec![])), wanted);
}

#[test]
fn a_member_that_does_not_follow_its_subgraph_is_refused() {
    for items in [
        vec![Item { parent: Some(1), ..node("A", "a") }, subgraph("S", "s", None)],
        vec![node("A", "a"), Item { parent: Some(0), ..node("B", "b") }],
        vec![Item { parent: Some(9), ..node("A", "a") }],
    ] {
        assert_eq!(refused(&page(Direction::TopToBottom, items, vec![])).0, ErrorKind::Unwritable);
    }
    assert_eq!(refused(&page(Direction::TopToBottom, vec![node("A", "a")], vec![link(0, 3)])).0, ErrorKind::Unwritable);
}

#[test]
fn an_id_that_is_not_plain_or_stands_twice_is_refused() {
    for id in ["", "1a", "_a", "a-b", "a b", "a.b", "é", "End", "Style", "CLASSDEF", "lr", "v", "xstyle", "aclassDef", &"a".repeat(65)] {
        assert_eq!(refused(&page_of_one(node(id, "a"))).0, ErrorKind::Unwritable, "{id}");
    }
    let twice = page(Direction::TopToBottom, vec![node("A", "a"), node("A", "b")], vec![]);
    assert_eq!(refused(&twice).0, ErrorKind::Unwritable);
    // The number of a shape that has no name of its own to give.
    assert!(write(&page_of_one(node("n12", "a"))).is_ok());
}

/// As values: a node's style line and a link's.
#[test]
fn only_what_a_shape_sets_itself_is_a_style_line() {
    let color = |r, g, b| Some([r, g, b, 255]);
    let tint = |r, g, b| Some(Tint::Color([r, g, b, 255]));
    let a =
        Item { style: Dress { fill: tint(255, 153, 255), stroke: tint(51, 51, 51), stroke_width: Some(3.0), ..Dress::default() }, ..node("A", "a") };
    let first = Join { style: Dress { stroke: tint(0, 0, 255), ..Dress::default() }, ..link(0, 1) };
    let second =
        Join { stroke: Stroke::Thick, style: Dress { stroke: tint(255, 255, 51), color: color(255, 0, 0), ..Dress::default() }, ..link(0, 1) };
    let page = page(Direction::TopToBottom, vec![a, node("B", "b")], vec![first, second]);
    let wanted = "flowchart TB\n    A[\"a\"]\n    B[\"b\"]\n    A --> B\n    A ==> B\n    style A fill:#ff99ff,stroke:#333333,stroke-width:4px\n    linkStyle 0 stroke:#0000ff\n    linkStyle 1 stroke:#ffff33,color:#ff0000\n";
    assert_eq!(text(&page), wanted);
}

#[test]
fn a_subgraph_has_its_style_line_in_the_place_of_its_text() {
    let dashed = Dress { is_dashed: true, ..Dress::default() };
    let items = vec![
        Item { style: dashed, ..subgraph("S", "s", None) },
        Item { parent: Some(0), style: dashed, ..node("A", "a") },
        Item { style: dashed, ..node("B", "b") },
    ];
    let written = text(&page(Direction::TopToBottom, items, vec![]));
    let styled: Vec<&str> = written.lines().filter_map(|line| line.trim().strip_prefix("style ")).collect();
    assert_eq!(styled, ["S stroke-dasharray:5 5", "A stroke-dasharray:5 5", "B stroke-dasharray:5 5"]);
}

#[test]
fn the_alt_text_is_the_accessible_title_and_description() {
    let page = Page { title: "T".to_owned(), description: "a}\nb".to_owned(), ..page_of_one(node("A", "a")) };
    assert_eq!(text(&page), "flowchart TB\n    accTitle: T\n    accDescr {\n        a#125;\n        b\n    }\n    A[\"a\"]\n");
    let chart = back(&page);
    assert_eq!((chart.title.as_deref(), chart.description.as_deref()), (Some("T"), Some("a}\nb")));
    let title = Page { title: "one\ntwo".to_owned(), description: " \n".to_owned(), ..page_of_one(node("A", "a")) };
    assert_eq!(text(&title), "flowchart TB\n    accTitle: one two\n    A[\"a\"]\n");
}

#[test]
fn a_text_loses_its_blanks_at_the_line_ends_and_is_cut_at_the_most_characters() {
    let page = page_of_one(node("n1", " a \n b"));
    assert_eq!(text(&page), "flowchart TB\n    n1[\"a<br>b\"]\n");
    let long = page_of_one(node("A", &"x".repeat(9_000)));
    assert_eq!(back(&long).nodes[0].label, "x".repeat(MAX_LABEL_CHARS));
    let ends = page_of_one(node("A", "\r\n\r\n a\r\nb \r c\n\n"));
    assert_eq!(back(&ends).nodes[0].label, "a\nb\nc");
}

#[test]
fn a_page_past_a_limit_is_refused_with_the_limit_named() {
    let ab = || vec![node("A", "a"), node("B", "b")];
    let many = page(Direction::TopToBottom, ab(), (0..501).map(|_| link(0, 1)).collect());
    assert_eq!(back(&many).links.len(), 501);
    let links = page(Direction::TopToBottom, ab(), (0..=MAX_LINKS).map(|_| link(0, 1)).collect());
    let (kind, words) = refused(&links);
    assert_eq!(kind, ErrorKind::TooLarge);
    assert!(words.contains("10000 links"), "{words}");
    let nodes: Vec<Item> = (0..=MAX_NODES).map(|at| node(&format!("n{at}"), "")).collect();
    let (kind, words) = refused(&page(Direction::TopToBottom, nodes, vec![]));
    assert_eq!(kind, ErrorKind::TooLarge);
    assert!(words.contains("10000 nodes"), "{words}");
    let subgraphs: Vec<Item> = (0..1_025).map(|at| subgraph(&format!("n{at}"), "", None)).collect();
    let (_, words) = refused(&page(Direction::TopToBottom, subgraphs, vec![]));
    assert!(words.contains("1024 subgraphs"), "{words}");
}

#[test]
fn subgraphs_may_be_nested_thirty_two_levels_and_no_deeper() {
    let nested = |levels: usize| {
        let items: Vec<Item> = (0..levels).map(|at| subgraph(&format!("n{at}"), "", at.checked_sub(1))).collect();
        page(Direction::TopToBottom, items, vec![])
    };
    assert!(write(&nested(32)).is_ok());
    let (kind, words) = refused(&nested(33));
    assert_eq!(kind, ErrorKind::TooLarge);
    assert!(words.contains("32 levels"), "{words}");
}

#[test]
fn a_text_past_the_most_bytes_is_refused() {
    let items: Vec<Item> = (0..150).map(|at| node(&format!("n{at}"), &"x".repeat(MAX_LABEL_CHARS))).collect();
    let (kind, words) = refused(&page(Direction::TopToBottom, items, vec![]));
    assert_eq!(kind, ErrorKind::TooLarge);
    assert!(words.contains("1024 KiB"), "{words}");
}

#[test]
fn a_text_too_long_for_the_braces_of_a_named_shape_is_refused() {
    let (kind, words) = refused(&page_of_one(item("A", &"\"".repeat(MAX_LABEL_CHARS), Form::Named("bolt"))));
    assert_eq!(kind, ErrorKind::TooLarge);
    assert!(words.contains("32768 bytes"), "{words}");
}

/// The reader's short names that it keeps on a shape are written with their brackets or in braces, and no other name is.
#[test]
fn a_kept_name_is_written_in_brackets_or_in_braces() {
    let bracketed = [
        ("odd", Outline::Asymmetric),
        ("lean-l", Outline::LeanLeft),
        ("trap-b", Outline::Trapezoid),
        ("dbl-circ", Outline::DoubleCircle),
        ("rounded", Outline::Rounded),
    ];
    for (name, outline) in bracketed {
        assert_eq!(kept_form(name), Some((Form::Outline(outline), outline)), "{name}");
    }
    assert_eq!(kept_form("bolt"), Some((Form::Named("bolt"), Outline::Process)));
    assert_eq!(kept_form("text"), Some((Form::Named("text"), Outline::Text)));
    assert_eq!((kept_form("rect"), kept_form("db"), kept_form("frob")), (None, None, None));
}
