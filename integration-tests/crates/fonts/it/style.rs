//! The face a search for a fallback takes follows the weight and the slant asked for.

use diacraft_fonts::synth::SynthFont;
use diacraft_fonts::{Cover, FontDb, FontStyle, HANDWRITING_FAMILY};

use crate::{BOLD, ITALIC, REGULAR, only};

/// A face of `family` in `style` with one Greek letter and nothing else.
fn greek(family: &str, style: &str) -> SynthFont {
    SynthFont::new(family).styled(style).chars("λ", 500)
}

/// The family and style of the face found for the letter in `style`.
fn found(db: &FontDb, style: FontStyle) -> Option<(String, String)> {
    match db.covering_styled(&['λ'], style) {
        Cover::Found(face) => Some((face.family().to_owned(), face.style_name().to_owned())),
        Cover::Missing | Cover::Cut => None,
    }
}

fn pair(family: &str, style: &str) -> Option<(String, String)> {
    Some((family.to_owned(), style.to_owned()))
}

#[test]
fn a_regular_request_takes_the_regular_face_of_a_family_listed_bold_first() {
    let db = only(&[greek("Greek", "Bold"), greek("Greek", "Regular")]);
    assert_eq!(db.covering(&['λ']).map(|f| f.style_name().to_owned()), Some("Regular".to_owned()));
    assert_eq!(found(&db, REGULAR), pair("Greek", "Regular"));
}

#[test]
fn a_bold_or_italic_request_takes_the_bold_or_italic_face() {
    let db = only(&[greek("Greek", "Regular"), greek("Greek", "Bold"), greek("Greek", "Italic")]);
    assert_eq!(found(&db, BOLD), pair("Greek", "Bold"));
    assert_eq!(found(&db, ITALIC), pair("Greek", "Italic"));
    assert_eq!(found(&db, REGULAR), pair("Greek", "Regular"));
}

#[test]
fn a_face_of_the_asked_style_beats_one_earlier_in_the_order() {
    let db = only(&[greek("First", "Bold"), greek("Second", "Regular")]);
    assert_eq!(found(&db, REGULAR), pair("Second", "Regular"));
    assert_eq!(found(&db, BOLD), pair("First", "Bold"));
}

#[test]
fn between_faces_of_the_asked_style_a_family_that_also_has_a_regular_face_goes_first() {
    // The first family has only a bold face. The regular word of a label takes the second, so the bold word takes it too.
    let db = only(&[greek("Bold Only", "Bold"), greek("Full", "Regular"), greek("Full", "Bold")]);
    assert_eq!(found(&db, BOLD), pair("Full", "Bold"));
    assert_eq!(found(&db, REGULAR), pair("Full", "Regular"));

    let italic = only(&[greek("Italic Only", "Italic"), greek("Full", "Regular"), greek("Full", "Italic")]);
    assert_eq!(found(&italic, ITALIC), pair("Full", "Italic"));
}

#[test]
fn a_family_whose_regular_face_lacks_the_letter_does_not_go_first() {
    let half = SynthFont::new("Half").chars("x", 500);
    let db = only(&[greek("Half", "Bold"), half, greek("Full", "Regular"), greek("Full", "Bold")]);
    assert_eq!(found(&db, BOLD), pair("Full", "Bold"));
}

#[test]
fn the_answer_remembered_is_the_one_for_the_style_asked() {
    // The first to ask must not decide for the rest.
    let db = only(&[greek("Greek", "Bold"), greek("Greek", "Regular")]);
    assert_eq!(found(&db, BOLD), pair("Greek", "Bold"));
    assert_eq!(found(&db, REGULAR), pair("Greek", "Regular"));
    assert_eq!(found(&db, BOLD), pair("Greek", "Bold"));
    assert_eq!(db.cover_searches(), 2, "one search for each style, then remembered");
}

#[test]
fn within_a_family_the_nearest_weight_wins() {
    let mut light = greek("Weights", "Light");
    light.weight = Some(300);
    let regular = only(&[light, greek("Weights", "Regular")]);
    assert_eq!(found(&regular, REGULAR), pair("Weights", "Regular"));

    let mut semi = greek("Weights", "SemiBold");
    semi.weight = Some(600);
    let bold = only(&[semi, greek("Weights", "Bold")]);
    assert_eq!(found(&bold, BOLD), pair("Weights", "Bold"));
}

#[test]
fn a_letter_only_a_regular_face_has_is_still_drawn_for_a_bold_request() {
    let db = only(&[greek("Plain", "Regular")]);
    assert_eq!(found(&db, BOLD), pair("Plain", "Regular"));
}

#[test]
fn the_handwriting_face_stays_last_whatever_style_is_asked() {
    let db = only(&[greek(HANDWRITING_FAMILY, "Regular"), greek("Plain", "Bold")]);
    assert_eq!(found(&db, REGULAR), pair("Plain", "Bold"), "a letter another face can draw is never drawn by the handwriting face");
}

#[test]
fn the_diagnostic_walk_chooses_as_the_search_does() {
    let db = only(&[greek("Greek", "Bold"), greek("Greek", "Regular")]);
    let trace = db.explain_cover(&['λ']);
    assert_eq!(trace.chosen.and_then(|i| trace.steps.get(i)).map(|s| s.style.as_str()), Some("Regular"));
}
