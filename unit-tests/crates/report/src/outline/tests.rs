use super::*;
use crate::block::Block;
use crate::run::Run;
use crate::text_kind::TextKind;

fn heading(level: u8, text: &str, listed: bool) -> Block {
    Block::Text { kind: TextKind::Heading { level, anchor: None, listed }, runs: vec![Run::plain(text)] }
}

fn outline(blocks: Vec<Block>) -> Outline {
    let mut report = Report::default();
    for block in blocks {
        report.push(block).unwrap();
    }
    Outline::of(&report)
}

fn numbers(levels: &[u8]) -> Vec<String> {
    let blocks = levels.iter().map(|&level| heading(level, "x", true)).collect();
    outline(blocks).entries().iter().map(|entry| entry.number.clone()).collect()
}

#[test]
fn headings_are_numbered_by_level() {
    assert_eq!(numbers(&[1, 2, 3, 3, 2, 1]), ["1", "1.1", "1.1.1", "1.1.2", "1.2", "2"]);
}

#[test]
fn a_level_that_is_skipped_counts_as_1() {
    assert_eq!(numbers(&[1, 3]), ["1", "1.1.1"]);
    assert_eq!(numbers(&[3]), ["1.1.1"]);
    assert_eq!(numbers(&[1, 3, 2]), ["1", "1.1.1", "1.2"]);
}

#[test]
fn an_unlisted_heading_has_no_number_and_changes_none() {
    let found = outline(vec![heading(1, "a", true), heading(2, "u", false), heading(1, "u", false), heading(3, "b", true)]);
    let numbers: Vec<&str> = found.entries().iter().map(|entry| entry.number.as_str()).collect();
    assert_eq!(numbers, ["1", "1.1.1"]);
}

#[test]
fn an_entry_holds_the_level_text_anchor_and_block_of_its_heading() {
    let anchored = Block::Text {
        kind: TextKind::Heading { level: 2, anchor: Some(Anchor::new("r", &[3])), listed: true },
        runs: vec![Run::plain("Check\nthe "), Run::plain("total")],
    };
    let found = outline(vec![Block::Rule, heading(1, "Ground", true), anchored]);
    assert_eq!(
        found.entries(),
        [
            Entry { number: "1".to_owned(), level: 1, text: "Ground".to_owned(), anchor: Anchor::new("heading", &[1]), block: 1 },
            Entry { number: "1.1".to_owned(), level: 2, text: "Check the total".to_owned(), anchor: Anchor::new("r", &[3]), block: 2 },
        ]
    );
}
