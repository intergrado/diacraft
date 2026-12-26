use super::{Kind, header_kind, kind_of};

#[test]
fn a_flowchart_is_claimed_by_its_header() {
    for text in ["graph", "flowchart LR\nA-->B", "%% c\nflowchart TD"] {
        assert_eq!(kind_of(text), Some(Kind::Flowchart), "{text}");
    }
}

#[test]
fn a_sequence_diagram_is_claimed_when_its_header_stands_alone_and_a_participant_is_named() {
    for text in [
        "sequenceDiagram\nA->>B: Hi",
        "  sequenceDiagram ;\nA->>B: Hi",
        "---\ntitle: T\n---\n%% c\nsequenceDiagram\n  participant A",
        "sequenceDiagram\nA->>B",
        "sequenceDiagram\nactor A",
        "sequenceDiagram\ncreate participant C",
        "sequenceDiagram\nNote over A: n",
        "sequenceDiagram\nlink A: x @ y",
        "sequenceDiagram\nloop->>A: x",
        "sequenceDiagram\nNote->>A: x",
        "sequenceDiagram\nrect rgb(1,2,3)\nA-)B: x\nend",
        "sequenceDiagram\naccDescr {\n a->>b\n}\nA->>B: x",
        "sequenceDiagram\nA->>B: x\nstateX",
    ] {
        assert_eq!(kind_of(text), Some(Kind::Sequence), "{text}");
    }
}

#[test]
fn a_sentence_that_holds_the_word_pastes_as_text() {
    for text in [
        "sequenceDiagram",
        "sequenceDiagram is a keyword",
        "sequenceDiagram shows calls",
        "sequenceDiagram A->>B: x",
        "sequenceDiagram: A->>B",
        "sequencediagram\nA->>B: x",
        "A\nsequenceDiagram\nA->>B: x",
        "sequenceDiagram\n",
        "sequenceDiagram\n# A->>B: x",
        "sequenceDiagram\n%% A->>B: x",
        "sequenceDiagram\ntitle Request->Response",
        "sequenceDiagram\nactivate A",
        "sequenceDiagram\nloop every day\nend",
        "sequenceDiagram\naccDescr {\n a->>b\n}",
    ] {
        assert_eq!(kind_of(text), None, "{text}");
    }
}

#[test]
fn a_class_diagram_is_claimed_when_its_header_stands_alone_and_a_class_is_named() {
    for text in
        ["classDiagram\nclass A", "classDiagram-v2\n  A <|-- B", "classDiagram\nA : +run()", "classDiagram\n<<interface>> A", "classDiagram\nA .. B"]
    {
        assert_eq!(kind_of(text), Some(Kind::Class), "{text}");
    }
    for text in [
        "classDiagram",
        "classDiagram is one of many",
        "classDiagram\ndirection LR",
        "classDiagram\nnote \"a -- b\"",
        "classDiagram\naccTitle: x -- y",
    ] {
        assert_eq!(kind_of(text), None, "{text}");
    }
}

/// A file is read by its header, whether or not it names anything, and in any letters where only the reader of the type can say so.
#[test]
fn a_header_names_the_type_of_a_file_with_nothing_after_it() {
    for (text, kind) in [
        ("graph", Some(Kind::Flowchart)),
        ("sequenceDiagram", Some(Kind::Sequence)),
        ("---\ntitle: T\n---\n%% c\nsequenceDiagram shows calls", Some(Kind::Sequence)),
        ("sequencediagram\nA->>B: x", Some(Kind::Sequence)),
        ("classDiagram", Some(Kind::Class)),
        ("erDiagram", None),
        ("", None),
    ] {
        assert_eq!(header_kind(text), kind, "{text}");
    }
}
