//! A letter built from a face's own letter and its own mark.

use diacraft_fonts::synth::SynthFont;
use diacraft_fonts::{Cover, Face, FontDb, FontStyle, HANDWRITING_FAMILY, ShapeParams};

use crate::{BOLD, REGULAR, bundled, only};

const ACUTE: &str = "\u{301}";

/// A face of `family` in `style` with `letters`, each 500 wide, and the marks `marks`, each 200 wide: nothing else.
fn parts(family: &str, style: &str, letters: &str, marks: &str) -> SynthFont {
    SynthFont::new(family).styled(style).chars(letters, 500).chars(marks, 200)
}

/// The family and style of the face found for the cluster in `style`.
fn found(db: &FontDb, cluster: &[char], style: FontStyle) -> Option<(String, String)> {
    match db.covering_styled(cluster, style) {
        Cover::Found(face) => Some((face.family().to_owned(), face.style_name().to_owned())),
        Cover::Missing | Cover::Cut => None,
    }
}

fn pair(family: &str, style: &str) -> Option<(String, String)> {
    Some((family.to_owned(), style.to_owned()))
}

/// The face of the one search, for shaping.
fn face_of(db: &FontDb, cluster: &[char]) -> Face {
    match db.covering_styled(cluster, REGULAR) {
        Cover::Found(face) => face,
        Cover::Missing | Cover::Cut => Face::null(),
    }
}

fn gids(face: &Face, text: &str) -> Vec<u32> {
    face.shape(text, &ShapeParams::default()).iter().map(|g| g.gid).collect()
}

#[test]
fn a_face_with_the_letter_and_the_mark_draws_the_letter_it_lacks() {
    let db = only(&[parts("Parts", "Regular", "e", ACUTE)]);
    assert_eq!(found(&db, &['é'], REGULAR), pair("Parts", "Regular"));
    let built = gids(&face_of(&db, &['é']), "é");
    assert_eq!(built.len(), 2, "the letter and its mark: {built:?}");
    assert!(built.iter().all(|g| *g != 0), "{built:?}");
}

#[test]
fn a_face_with_the_ready_letter_goes_before_one_that_builds_it() {
    let ready = SynthFont::new("Ready").chars("é", 500);
    let db = only(&[parts("Parts", "Regular", "e", ACUTE), ready]);
    assert_eq!(found(&db, &['é'], REGULAR), pair("Ready", "Regular"));
}

#[test]
fn the_weight_asked_goes_before_having_the_ready_letter() {
    let db = only(&[SynthFont::new("Ready").chars("é", 500), parts("Parts", "Bold", "e", ACUTE)]);
    assert_eq!(found(&db, &['é'], BOLD), pair("Parts", "Bold"));
    assert_eq!(found(&db, &['é'], REGULAR), pair("Ready", "Regular"));
}

#[test]
fn a_face_without_the_mark_builds_nothing() {
    let db = only(&[parts("No Mark", "Regular", "e", "")]);
    assert_eq!(found(&db, &['é'], REGULAR), None);
}

#[test]
fn a_mark_with_no_ink_builds_nothing() {
    // A picture face keeps a blank outline for a mark it holds only as a picture: the built letter would lose its accent.
    let db = only(&[parts("Blank Mark", "Regular", "e", "").pictures(ACUTE, 200)]);
    assert_eq!(found(&db, &['é'], REGULAR), None);
}

#[test]
fn several_letters_are_not_one_letter_to_build() {
    let db = only(&[parts("Parts", "Regular", "e", ACUTE)]);
    assert_eq!(found(&db, &['é', 'é'], REGULAR), None);
}

#[test]
fn a_letter_with_two_marks_is_built_where_the_face_has_both() {
    let db = only(&[parts("Parts", "Regular", "e", "\u{323}\u{302}")]);
    assert_eq!(found(&db, &['ệ'], REGULAR), pair("Parts", "Regular"));
    let built = gids(&face_of(&db, &['ệ']), "ệ");
    assert!(built.len() == 3 && built.iter().all(|g| *g != 0), "{built:?}");
}

#[test]
fn a_letter_the_face_has_with_one_mark_takes_the_other_mark() {
    // No U+0302, but `ê` itself: the letter is `ê` with the dot below.
    let db = only(&[parts("Half Built", "Regular", "eê", "\u{323}")]);
    assert_eq!(found(&db, &['ệ'], REGULAR), pair("Half Built", "Regular"));
    let built = gids(&face_of(&db, &['ệ']), "ệ");
    assert!(built.len() == 2 && built.iter().all(|g| *g != 0), "{built:?}");
}

#[test]
fn taking_a_letter_apart_keeps_the_space_after_it() {
    let db = only(&[parts("Half Built", "Regular", "eêx ", "\u{323}")]);
    let built = gids(&face_of(&db, &['ệ']), "ệ x");
    assert!(built.len() == 4 && built.iter().all(|g| *g != 0), "the letter, its dot, the space and the x: {built:?}");
}

#[test]
fn a_face_with_both_half_built_letters_and_one_mark_is_still_passed_over() {
    // The shaper joins `e` with the dot first, and then has no U+0302 to add: the known limit.
    let db = only(&[parts("Both Halves", "Regular", "eêẹ", "\u{323}")]);
    assert_eq!(found(&db, &['ệ'], REGULAR), None);
}

#[test]
fn a_letter_typed_as_two_characters_finds_the_face_that_has_it_ready() {
    let db = only(&[SynthFont::new("Ready").chars("é", 500)]);
    assert_eq!(found(&db, &['e', '\u{301}'], REGULAR), pair("Ready", "Regular"));
}

#[test]
fn the_diagnostic_walk_says_which_face_builds_the_letter() {
    let db = only(&[parts("Parts", "Regular", "e", ACUTE)]);
    let trace = db.explain_cover(&['é']);
    let chosen = trace.chosen.and_then(|i| trace.steps.get(i)).map(|s| format!("{} {:?}", s.family, s.verdict));
    assert_eq!(chosen.as_deref(), Some("Parts Composes"));
}

#[test]
fn the_handwriting_face_builds_the_vietnamese_letters_it_lacks() {
    // A: 14 of the 90 letters are in the face, 36 more are its own letter with its own marks.
    let db = bundled();
    let mut ready = 0;
    let mut built = 0;
    for letter in ('\u{1EA0}'..='\u{1EF9}').map(|c| [c]) {
        for step in db.explain_cover(&letter).steps.iter().filter(|s| s.family == HANDWRITING_FAMILY) {
            match format!("{:?}", step.verdict).as_str() {
                "Draws" => ready += 1,
                "Composes" => built += 1,
                _ => {}
            }
        }
    }
    assert_eq!((ready, built), (14, 36));
}
