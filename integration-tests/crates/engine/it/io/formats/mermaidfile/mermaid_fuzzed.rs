//! The fuzz target `mermaid_open` of `crates/engine/fuzz` run here: its law (`fuzz/src/graph.rs`, which `external_fuzzed` includes) held to crafted texts and to texts made of the syntax's words.

use crate::io::clipboard::external_fuzzed::law::graph as law;

/// Inputs of the target that took seconds to open.
const SLOW_TEXTS: [&[u8]; 2] = [
    b"\n\0\0\0\0\0\0\x01\r\0\0\0\0\t\t\t\t<\0\0;0\n;0;0\n;0\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\0\x01\r\0\0\0\0\
    \t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\0\0\0\0",
    b"\n\0\0\0\0\0\0\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\0\0\0\
    \x01\r\0\0\0\0\t\t\t\t\t?\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\0\t\
    \0\0\0",
];

#[test]
fn the_law_holds_for_crafted_texts() {
    for text in [
        "",
        "graph",
        "flowchart LR\nA --> A & B\nB -- x --> A",
        "flowchart LR\nA@{ shape: f-circ }\nB@{ shape: text, label: \"\" }\nSheet.1 ~~~ B",
        "flowchart RL\nsubgraph A\nA --> B\nend",
        "pie",
        "PK\u{3}\u{4}",
        "sequenceDiagram\nloop a\nalt b\nA->>B: x\nelse\nend\nend",
        "sequenceDiagram\ntitle T\nbox Aqua x\nparticipant A\nend\nrect red\npar p\nA->>A: y\nand q\nend\nend",
        "sequenceDiagram\ncritical\nbreak\nopt\nend\nend\nend",
    ] {
        for first in [0, 16, 17, 255] {
            law::mermaid_open(&[&[first], text.as_bytes()].concat());
        }
    }
}

/// An `&` with white space on both sides parts two nodes and is the id of none: these texts are refused where one stands for a node, before any link is made.
#[test]
fn a_lone_ampersand_is_no_node_and_no_link_is_made() {
    for input in SLOW_TEXTS {
        match diacraft_mermaid::read(&law::flowchart::chart(&input[1..])) {
            Err(error) => assert!(error.words.contains("after &"), "{error}"),
            Ok(chart) => panic!("it reads {} links", chart.links.len()),
        }
        law::mermaid_open(input);
    }
}

#[test]
#[expect(clippy::cast_possible_truncation, reason = "the round's kind is 0 to 4 and a byte is the state's low bits")]
fn the_law_holds_for_texts_made_of_the_syntaxs_words() {
    let words = u8::try_from(law::flowchart::WORDS.len()).unwrap();
    let mut state = 0x2545_F491_4F6C_DD1D_u64;
    for round in 0..400_usize {
        let mut input = vec![1, (round % 5) as u8];
        for _ in 0..4 + round % 40 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            input.push((state >> 32) as u8 % words);
        }
        law::mermaid_open(&input);
    }
}

#[test]
#[expect(clippy::cast_possible_truncation, reason = "the round's kind is 0 to 3 and a byte is the state's low bits")]
fn the_law_holds_for_sequence_diagrams_made_of_the_syntaxs_words() {
    let words = u8::try_from(law::sequence_recipe::WORDS.len()).unwrap();
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    for round in 0..400_usize {
        let mut input = vec![3, (round % 4) as u8];
        for _ in 0..4 + round % 40 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            input.push((state >> 32) as u8 % words);
        }
        law::mermaid_open(&input);
    }
}
