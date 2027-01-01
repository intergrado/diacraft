use super::{Direction, Header, of};

#[test]
fn a_header_is_a_word_a_direction_or_none_and_the_end_of_the_line() {
    for (line, direction, rest) in [
        ("flowchart", Direction::TopToBottom, 9),
        ("graph", Direction::TopToBottom, 5),
        ("  \tgraph  ", Direction::TopToBottom, 10),
        ("flowchart-elk TD", Direction::TopToBottom, 16),
        ("flowchart TB", Direction::TopToBottom, 12),
        ("flowchart BT ", Direction::BottomToTop, 13),
        ("graph\tLR", Direction::LeftToRight, 8),
        ("graph   RL  ", Direction::RightToLeft, 12),
        ("graph LR;A-->B", Direction::LeftToRight, 9),
        ("graph LR ; A", Direction::LeftToRight, 10),
        ("graph LR;", Direction::LeftToRight, 9),
    ] {
        assert_eq!(of(line), Header::Flowchart { direction, rest }, "{line}");
    }
}

#[test]
fn a_line_that_starts_as_one_and_goes_on_is_broken() {
    for line in [
        "graph of sales: up 5%",
        "graph LRA",
        "graph lr",
        "graph BR",
        "graph >",
        "graph TB LR",
        "graph;",
        "graph LR A-->B",
        "flowchart LR %% a comment",
        "Flowchart LR",
        "GRAPH TD",
    ] {
        assert_eq!(of(line), Header::Broken, "{line}");
    }
}

#[test]
fn the_words_of_the_other_diagrams_that_are_read_are_told_apart() {
    for (line, header) in [
        ("sequenceDiagram", Header::Sequence { rest: 15 }),
        ("  sequenceDiagram;", Header::Sequence { rest: 17 }),
        ("sequenceDiagram A->>B: x", Header::Sequence { rest: 15 }),
        ("classDiagram", Header::Class { word: "classDiagram", rest: 12 }),
        ("classDiagram-v2 ", Header::Class { word: "classDiagram-v2", rest: 15 }),
    ] {
        assert_eq!(of(line), header, "{line}");
    }
}

#[test]
fn another_word_names_another_diagram_and_no_word_names_none() {
    for (line, word) in
        [("sequencediagram", "sequencediagram"), ("graphite is soft", "graphite"), ("stateDiagram-v2", "stateDiagram-v2"), ("  gantt", "gantt")]
    {
        assert_eq!(of(line), Header::Other(word.to_owned()), "{line}");
    }
    assert_eq!(of(&"a".repeat(1_000)), Header::Other("a".repeat(40)));
    for line in ["", "   ", "```mermaid", "# Title", "---", "%"] {
        assert_eq!(of(line), Header::Missing, "{line}");
    }
}
