//! The sentences that the card says of the shapes draw.io draws itself (M-WARN).

use diacraft_engine::import::{Imported, words};
use serde_json::Value;

use crate::io::formats::drawiofile::drawio_library::{file_of, lab, opened};

/// The card's sentences for a file of one shape for each of `styles`.
fn said(styles: &[&str]) -> Vec<String> {
    let cells: Vec<String> =
        styles.iter().enumerate().map(|(i, style)| lab(&format!("c{i}"), style, "", 100.0, 20.0 + 320.0 * i as f64, 100.0, 300.0)).collect();
    let (_s, _dir, result): (_, _, Value) = opened("own.drawio", &file_of(&cells.concat()));
    words(&Imported::from_json(&result["imported"]).expect("what the open noted"))
}

#[test]
fn v110_the_card_says_that_the_line_below_the_head_is_solid() {
    let sentence =
        |lifelines: &str| format!("The line below the head of {lifelines} is drawn solid and in the color of the head, not as the file has it.");
    let one = said(&["shape=umlLifeline;"]);
    assert!(one.contains(&sentence("1 UML lifeline")), "{one:?}");
    let two = said(&["shape=umlLifeline;", "shape=umlLifeline;lifelineColor=#ff0000;"]);
    assert!(two.contains(&sentence("2 UML lifelines")), "{two:?}");
    let none = said(&["shape=umlLifeline;lifelineDashed=0;"]);
    assert!(!none.iter().any(|line| line.contains("lifeline")), "{none:?}");
}

#[test]
fn the_card_says_that_a_frame_loses_a_body_colour_of_its_own_and_counts_no_library_shape() {
    let card = said(&["shape=umlFrame;fillColor=#fff2cc;swimlaneFillColor=#ffffff;"]);
    assert!(card.contains(&"1 swimlane or frame had a body color of its own, which is not kept.".to_owned()), "{card:?}");
    let ten: Vec<String> = ["cloud", "singleArrow", "doubleArrow", "curlyBracket", "module", "folder", "cube", "umlFrame", "callout", "umlLifeline"]
        .iter()
        .map(|name| format!("shape={name};lifelineDashed=0;"))
        .collect();
    let ten: Vec<&str> = ten.iter().map(String::as_str).collect();
    assert!(!said(&ten).iter().any(|line| line.contains("shape libraries")), "{:?}", said(&ten));
}
