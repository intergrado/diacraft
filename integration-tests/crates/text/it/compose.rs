//! A letter a chosen face lacks and can build stays in that face.

use diacraft_fonts::FontDb;
use diacraft_fonts::synth::SynthFont;
use diacraft_text::{BlockFormat, Laid, Note, limits};

use crate::{cf, db, lay_text, left};

const ACUTE: &str = "\u{301}";

fn block() -> BlockFormat {
    BlockFormat { vertical_align: 0, height: Some(2.0), ..BlockFormat::default() }
}

/// `text` in the face `Chosen`, on one line.
fn laid(db: &FontDb, text: &str) -> Laid {
    lay_text(db, text, &cf("Chosen", 12.0), &left(), &block(), None)
}

/// The family of each glyph drawn, in order.
fn families(laid: &Laid) -> Vec<String> {
    laid.lines.iter().flat_map(|l| l.runs.iter()).flat_map(|r| r.glyphs.iter().map(|_| r.face.family().to_owned())).collect()
}

fn missing(laid: &Laid) -> bool {
    laid.notes.iter().any(|n| matches!(n, Note::MissingGlyphs { .. }))
}

/// `Chosen` with ASCII, each 500 wide, and the letters and marks of `more`.
fn chosen(more: &str) -> SynthFont {
    SynthFont::new("Chosen").ascii(500).chars(more, 200)
}

fn other() -> SynthFont {
    SynthFont::new("Other").chars("é", 1000)
}

#[test]
fn a_chosen_face_with_letter_and_mark_keeps_the_word() {
    let db = db(&[chosen(ACUTE), other()]);
    let built = laid(&db, "café");
    assert_eq!(families(&built), vec!["Chosen"; 5], "{built:?}");
    assert!(!missing(&built), "{built:?}");
    // The mark takes no room: the word is as wide as its four letters.
    let plain = laid(&db, "cafe");
    assert_eq!(built.lines[0].width, plain.lines[0].width);
}

#[test]
fn a_chosen_face_without_the_mark_falls_back_as_before() {
    let db = db(&[chosen(""), other()]);
    assert_eq!(families(&laid(&db, "café")), ["Chosen", "Chosen", "Chosen", "Other"]);
}

#[test]
fn a_chosen_face_with_the_ready_letter_draws_it_as_one_glyph() {
    let db = db(&[chosen("é\u{301}"), other()]);
    assert_eq!(families(&laid(&db, "café")), vec!["Chosen"; 4]);
}

#[test]
fn a_letter_only_the_chosen_face_can_build_is_not_a_missing_one() {
    let db = db(&[chosen(ACUTE)]);
    assert!(!missing(&laid(&db, "é")));
}

#[test]
fn a_fallback_face_that_builds_the_letter_draws_it() {
    let db = db(&[chosen(""), SynthFont::new("Parts").chars("e", 500).chars(ACUTE, 200)]);
    let built = laid(&db, "é");
    assert_eq!(families(&built), ["Parts", "Parts"], "{built:?}");
    assert!(!missing(&built), "{built:?}");
}

#[test]
fn a_letter_typed_as_two_characters_stays_in_the_face_that_has_it_ready() {
    let db = db(&[chosen("é"), SynthFont::new("Marks").chars("e\u{301}", 500)]);
    let built = laid(&db, "cafe\u{301}");
    assert_eq!(families(&built), vec!["Chosen"; 4], "{built:?}");
}

#[test]
fn a_layout_asks_only_so_many_times_whether_a_face_can_build_a_letter() {
    // Different letters with marks, one more than the budget: `é` with three of sixteen marks each, then `é` alone. `Chosen` has to build
    // every one; `Other` has them ready.
    let marks: Vec<char> = (0x300..0x310).filter_map(char::from_u32).collect();
    let all: String = marks.iter().collect();
    let mut text = String::new();
    for n in 0..limits::MAX_BUILD_PROBES {
        text.push('é');
        for place in [256, 16, 1] {
            text.extend(marks.get(n / place % 16));
        }
    }
    text.push('é');
    let db = db(&[SynthFont::new("Chosen").chars("e", 500).chars(&all, 200), SynthFont::new("Other").chars("é", 500).chars(&all, 200)]);
    let families = families(&laid(&db, &text));
    assert_eq!(families.first().map(String::as_str), Some("Chosen"));
    assert_eq!(families.last().map(String::as_str), Some("Other"), "past the budget the chosen face is not asked again");
}
