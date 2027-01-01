//! A face whose family name ends in the word `Fallback` is looked at after every other face but the handwriting one, so that another face
//! that has the letter draws it first, and it is still taken where no other face has the letter.

use diacraft_fonts::synth::SynthFont;
use diacraft_fonts::{Cover, FontDb, FontStyle};

use crate::{BOLD, only};

/// A letter the carried faces have too.
const HAN: char = '中';

fn face(family: &str) -> SynthFont {
    SynthFont::new(family).chars("中", 500)
}

fn family(db: &FontDb) -> Option<String> {
    db.covering(&[HAN]).map(|f| f.family().to_owned())
}

fn covered(db: &FontDb, style: FontStyle) -> Option<(String, String)> {
    match db.covering_styled(&[HAN], style) {
        Cover::Found(face) => Some((face.family().to_owned(), face.style_name().to_owned())),
        Cover::Missing | Cover::Cut => None,
    }
}

#[test]
fn a_fallback_face_added_first_is_looked_at_after_a_plain_face() {
    let db = only(&[face("Some Fallback"), face("Plain Han")]);
    assert_eq!(family(&db).as_deref(), Some("Plain Han"));
}

#[test]
fn a_fallback_face_is_taken_when_it_alone_has_the_letter() {
    let db = only(&[face("Some Fallback")]);
    assert_eq!(family(&db).as_deref(), Some("Some Fallback"));
}

#[test]
fn a_fallback_face_is_looked_at_after_the_carried_faces() {
    let mut db = crate::bundled();
    assert_eq!(db.add_font_data(face("Some Fallback").build()).added, 1);
    assert_eq!(family(&db).as_deref(), Some("Noto Sans JP"));
}

#[test]
fn a_round_goes_before_the_weight() {
    let db = only(&[SynthFont::new("Some Fallback").styled("Bold").chars("中", 500), face("Plain Han")]);
    assert_eq!(covered(&db, BOLD), Some(("Plain Han".to_owned(), "Regular".to_owned())));
}

#[test]
fn names_that_do_not_end_in_the_word_fallback_keep_their_place() {
    for name in ["Fallback Sans", "Sansfallback"] {
        let db = only(&[face(name), face("Plain Han")]);
        assert_eq!(family(&db).as_deref(), Some(name), "{name}");
    }
}

#[test]
fn the_diagnostic_walk_chooses_the_face_the_search_does() {
    let db = only(&[face("Some Fallback"), face("Plain Han")]);
    let trace = db.explain_cover(&[HAN]);
    let chosen = trace.chosen.and_then(|i| trace.steps.get(i)).map(|step| step.family.as_str());
    assert_eq!(chosen, Some("Plain Han"));
    assert_eq!(chosen.map(str::to_owned), family(&db));
}
