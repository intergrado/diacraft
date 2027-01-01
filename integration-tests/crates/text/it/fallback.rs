//! The face a letter falls back on follows the run's weight and slant.

mod one_face;
mod weights;

use diacraft_fonts::synth::SynthFont;
use diacraft_text::{BlockFormat, CharFormat, GlyphRun, Laid, lay_out, style};

use crate::{cf, db, lay_text, left, run};

fn block() -> BlockFormat {
    BlockFormat { vertical_align: 0, height: Some(2.0), ..BlockFormat::default() }
}

fn runs(laid: &Laid) -> Vec<&GlyphRun> {
    laid.lines.iter().flat_map(|l| l.runs.iter()).collect()
}

/// The family and style of the face of each glyph run.
fn faces(laid: &Laid) -> Vec<(String, String)> {
    runs(laid).iter().map(|r| (r.face.family().to_owned(), r.face.style_name().to_owned())).collect()
}

fn pair(family: &str, style: &str) -> (String, String) {
    (family.to_owned(), style.to_owned())
}

#[test]
fn a_regular_run_and_a_bold_run_fall_back_to_a_face_of_their_own_weight() {
    // The Latin face has no λ. The Greek family lists its bold face first, so a search that ignores weight gives the regular run bold.
    let db = db(&[
        SynthFont::new("Latin Face").ascii(500),
        SynthFont::new("Greek").styled("Bold").chars("λ", 500),
        SynthFont::new("Greek").chars("λ", 500),
    ]);
    let regular = cf("Latin Face", 12.0);
    let bold = CharFormat { style: style::BOLD, ..regular.clone() };
    // The bold run first: its answer must not be the regular run's too.
    let laid = lay_out(&[run("λ ", &bold, &left()), run("λ", &regular, &left())], &block(), None, &db);
    assert_eq!(faces(&laid)[0], pair("Greek", "Bold"));
    assert_eq!(faces(&laid).last(), Some(&pair("Greek", "Regular")));
    // A bold face of its own is not emboldened again, and no face is slanted. The space is the Latin face's, which has no bold and makes it up.
    assert!(runs(&laid).iter().filter(|r| r.face.family() == "Greek").all(|r| r.embolden == 0.0 && r.slant == 0.0), "{laid:?}");
}

#[test]
fn an_italic_run_falls_back_to_the_italic_face() {
    let db = db(&[
        SynthFont::new("Latin Face").ascii(500),
        SynthFont::new("Greek").chars("λ", 500),
        SynthFont::new("Greek").styled("Italic").chars("λ", 500),
    ]);
    let italic = CharFormat { style: style::ITALIC, ..cf("Latin Face", 12.0) };
    let laid = lay_text(&db, "λ", &italic, &left(), &block(), None);
    assert_eq!(faces(&laid), vec![pair("Greek", "Italic")]);
    assert_eq!(runs(&laid)[0].slant, 0.0, "a slanted face is not slanted again");
}

#[test]
fn the_regular_and_bold_words_of_a_label_take_one_family_when_one_has_both() {
    let db = db(&[
        SynthFont::new("Latin Face").ascii(500),
        SynthFont::new("Bold Only").styled("Bold").chars("λ", 500),
        SynthFont::new("Greek").chars("λ", 500),
        SynthFont::new("Greek").styled("Bold").chars("λ", 500),
    ]);
    let regular = cf("Latin Face", 12.0);
    let bold = CharFormat { style: style::BOLD, ..regular.clone() };
    let laid = lay_out(&[run("λ ", &regular, &left()), run("λ", &bold, &left())], &block(), None, &db);
    assert_eq!(faces(&laid)[0], pair("Greek", "Regular"));
    assert_eq!(faces(&laid).last(), Some(&pair("Greek", "Bold")));
}
