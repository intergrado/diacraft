//! Links and chains.

use super::{chart, noted, pairs, refused};
use crate::arrow::{Mark, Stroke};

#[test]
fn a_link_has_its_stroke_and_marks() {
    let text = "flowchart LR\nA --- B\nA ==> C\nA -.-> D\nA ~~~ E\nA --o F\nA --x G\nA <--> H\nA o--o I\nA x--x J";
    let chart = chart(text);
    let found: Vec<_> = chart.links.iter().map(|link| (link.stroke, link.begin, link.end)).collect();
    let (point, circle, cross) = (Some(Mark::Point), Some(Mark::Circle), Some(Mark::Cross));
    let wanted = [
        (Stroke::Normal, None, None),
        (Stroke::Thick, None, point),
        (Stroke::Dotted, None, point),
        (Stroke::Invisible, None, None),
        (Stroke::Normal, None, circle),
        (Stroke::Normal, None, cross),
        (Stroke::Normal, point, point),
        (Stroke::Normal, circle, circle),
        (Stroke::Normal, cross, cross),
    ];
    assert_eq!(found, wanted);
    assert_eq!(chart.nodes.len(), 10);
    assert_eq!(noted(&chart, "mermaid_arrow_approximated"), (3, vec!["x".to_owned()]));
}

#[test]
fn a_link_has_its_text_in_the_middle_or_in_bars() {
    let text = "flowchart LR\nA -- yes --> B\nA -->|no| C\nA == big ==> D\nA -. maybe .-> E\nA ---->|long| F\nA -- \"a --> b; c\" --> G\nA -->|\"x | y\"| H\nA --> | \"z\" | I\nA-- #35;1; two -->J";
    let chart = chart(text);
    let found: Vec<&str> = chart.links.iter().map(|link| &*link.label).collect();
    assert_eq!(found, ["yes", "no", "big", "maybe", "long", "a --> b; c", "x | y", "z", "#1; two"]);
    assert!(chart.links.iter().all(|link| link.end == Some(Mark::Point)));
}

#[test]
fn chains_and_lists_join_every_pair_in_order() {
    assert_eq!(pairs(&chart("flowchart TB\na --> b & c --> d")), ["a-b", "a-c", "b-d", "c-d"]);
    assert_eq!(pairs(&chart("flowchart TB\nA & B --> C & D")), ["A-C", "A-D", "B-C", "B-D"]);
    assert_eq!(pairs(&chart("graph\nA-->B-->C;D---A")), ["A-B", "B-C", "D-A"]);
    assert_eq!(pairs(&chart("graph\nA&B --> C")), ["A&B-C"], "an & with no blank is part of the id");
    assert_eq!(pairs(&chart("graph\nA & &B --> C")), ["A-C", "&B-C"], "and so is an & with a blank on one side");
    assert_eq!(pairs(&chart("graph\nA --> B\nA --> B\nA --> A")), ["A-B", "A-B", "A-A"], "a link made again is another one");
}

#[test]
fn a_link_may_stand_on_the_next_line() {
    assert_eq!(pairs(&chart("graph\nA\n  --> B\n\n  -- yes --> C\nx --> D")), ["A-B", "B-C", "x-D"]);
    assert_eq!(pairs(&chart("graph\nA -->\n  B")), ["A-B"]);
    assert_eq!(pairs(&chart("graph\nA\nx--> B\no--o C")), ["x-B", "o-C"], "a letter that starts a line is a node");
}

/// Mermaid takes the text of a link up to the part that ends it, on whichever line that stands.
#[test]
fn the_text_of_a_link_may_go_on_in_the_next_line() {
    for (link, text) in [
        ("-- a text\n  on two lines -->", "a text\non two lines"),
        ("-- a text\n-->", "a text"),
        ("--\n  a text -->", "a text"),
        ("== a text\n  on two lines ==>", "a text\non two lines"),
        ("-. a text\n  on two lines .->", "a text\non two lines"),
    ] {
        let chart = chart(&format!("flowchart LR\n  A[One] {link} B[Two]"));
        assert_eq!(pairs(&chart), ["A-B"], "{link}");
        assert_eq!(&*chart.links[0].label, text, "{link}");
    }
}

#[test]
fn marks_that_do_not_go_together_and_a_text_with_no_end_are_refused() {
    for text in [
        "A x--o B",
        "A <--- B",
        "A <-- text --x B",
        "A -- text B",
        "A -- text\non and on",
        "A -->|text B",
        "A -- say \"hi\" --> B",
        "A -- \"hi\" there --> B",
    ] {
        let error = refused(&format!("flowchart LR\n{text}"));
        assert_eq!(error.line, Some(2), "{text}: {error}");
    }
}

#[test]
fn a_link_may_have_an_id_and_options_which_are_counted() {
    let chart =
        chart("graph\nA e1@--> B & C\ne1@{ animate: true, curve: linear, speed: 2 }\nclassDef hot stroke:red\nclass e1 hot\nstyle e1 color:blue");
    assert_eq!((pairs(&chart), chart.nodes.len()), (vec!["A-B".to_owned(), "A-C".to_owned()], 3));
    assert_eq!(noted(&chart, "mermaid_edge_option_ignored"), (2, vec!["animate".to_owned(), "curve".to_owned()]));
    assert_eq!(noted(&chart, "mermaid_metadata_ignored"), (1, vec!["speed".to_owned()]));
    assert_eq!((chart.links[0].styles.len(), chart.links[1].styles.len()), (2, 0), "only the first link made has the id");
    assert_eq!(refused("graph\nA e1@ B").line, Some(2));
}
