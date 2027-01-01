//! Classes and styles.

use super::{chart, labels, noted, refused};
use crate::Flowchart;
use crate::style::{Paint, Style};

/// What the styles at `places` ask for together.
fn of(chart: &Flowchart, places: &[usize]) -> Style {
    let mut style = Style::default();
    places.iter().for_each(|place| style.take(chart.styles[*place].clone()));
    style
}

fn colour(text: &str) -> Option<Paint> {
    Some(Paint::Colour(text.to_owned()))
}

#[test]
fn a_style_is_the_nodes_own_and_makes_a_node_that_is_not_there() {
    let chart = chart("flowchart LR\nA\nstyle A fill:#f9f,stroke:#333,stroke-width:4px;\nstyle B color:red");
    let style = of(&chart, &chart.nodes[0].styles);
    assert_eq!((style.fill, style.stroke, style.stroke_width), (colour("#f9f"), colour("#333"), Some(3.0)));
    assert_eq!(labels(&chart), [("A", "A"), ("B", "B")]);
}

/// `end` cannot be a node, so a style cannot make one.
#[test]
fn a_style_of_end_is_refused_on_its_line() {
    for (text, line) in [("flowchart LR\nstyle end fill:#f9f", 2), ("graph\n\nstyle end --> ", 3)] {
        let error = refused(text);
        assert_eq!(error.line, Some(line), "{text:?}: {error}");
        assert!(error.words.contains("write End"), "{text:?}: {error}");
    }
}

/// With a class used before it is defined.
#[test]
fn every_node_has_the_usual_class_then_its_own_then_its_style() {
    let chart = chart(
        "flowchart LR\nA:::hot --> B\nclassDef default fill:#fff\nclassDef hot,warm fill:#f00,color:#fff\nclass B warm\nstyle A fill:#0f0\nclassDef hot stroke:#00f",
    );
    let (a, b) = (of(&chart, &chart.nodes[0].styles), of(&chart, &chart.nodes[1].styles));
    assert_eq!((a.fill, a.colour.as_deref(), a.stroke), (colour("#0f0"), Some("#fff"), colour("#00f")));
    assert_eq!((b.fill, b.colour.as_deref(), b.stroke), (colour("#f00"), Some("#fff"), None));
}

#[test]
fn a_link_is_styled_by_its_number_after_every_links_style() {
    let text =
        "flowchart LR\nA-->B\nB-->C\nlinkStyle 1 stroke:#ff3,stroke-width:4px,color:red\nlinkStyle default stroke:blue\nlinkStyle 5 stroke:red";
    let chart = chart(text);
    let (first, second) = (of(&chart, &chart.links[0].styles), of(&chart, &chart.links[1].styles));
    assert_eq!((first.stroke, first.stroke_width), (colour("blue"), None));
    assert_eq!((second.stroke, second.stroke_width, second.colour.as_deref()), (colour("#ff3"), Some(3.0), Some("red")));
    assert_eq!(noted(&chart, "mermaid_style_unsupported"), (1, vec!["linkStyle 5".to_owned()]));
}

#[test]
fn a_later_link_style_takes_the_place_of_an_earlier_one_and_counts_links_that_are_dropped() {
    let chart = chart(
        "graph\nsubgraph S\nA\nend\nS --> A\nA --> B\nlinkStyle 0, 1 stroke:red,color:red\nlinkStyle 1 interpolate basis stroke:blue\nlinkStyle 0 interpolate basis",
    );
    let style = of(&chart, &chart.links[0].styles);
    assert_eq!((chart.links.len(), style.stroke, style.colour), (1, colour("blue"), None));
    assert_eq!(noted(&chart, "mermaid_edge_option_ignored"), (2, vec!["interpolate".to_owned()]));
}

/// With the dashes drawn.
#[test]
fn a_property_that_is_not_read_is_counted() {
    let chart = chart("graph\nstyle A opacity:0.5,stroke-dasharray: 5 5");
    assert_eq!(noted(&chart, "mermaid_style_unsupported"), (1, vec!["opacity".to_owned()]));
    assert_eq!(of(&chart, &chart.nodes[0].styles).is_dashed, Some(true));
}

#[test]
fn a_class_nothing_defines_and_a_class_for_nothing_are_counted() {
    let chart = chart("graph\nA:::cold\nclassDef hot fill:red\nclass C hot\nclass A hot");
    assert_eq!(noted(&chart, "mermaid_style_unsupported"), (2, vec!["class cold".to_owned(), "class hot".to_owned()]));
    assert_eq!((chart.nodes.len(), chart.nodes[0].styles.len()), (1, 1));
}

/// Mermaid reads `A,B` after `style` as one id, so that a node of that name appears. The statement styles nothing that was asked for: it is left out and counted.
#[test]
fn a_style_of_a_list_is_left_out_and_counted() {
    let chart = chart("flowchart LR\n  A[One] --> B[Two] --> C[Three]\n  style A,B fill:#ffcc00,stroke:#333333\nstyle C,A, B fill:red; D");
    assert_eq!(labels(&chart), [("A", "One"), ("B", "Two"), ("C", "Three"), ("D", "D")]);
    assert!(chart.nodes.iter().all(|node| node.styles.is_empty()));
    assert_eq!(noted(&chart, "mermaid_style_unsupported"), (2, vec!["style A,B".to_owned(), "style C,A,".to_owned()]));
    for text in ["style A,B", "style A,", "style A,;B"] {
        let error = refused(&format!("flowchart LR\n{text}"));
        assert_eq!(error.line, Some(2), "{text}: {error}");
    }
}
