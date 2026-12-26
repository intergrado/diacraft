//! A letter that a metafile's face lacks is drawn by a face of the weight the text is drawn in, and
//! one that a face can build from its own letter and mark stays in that face.

use diacraft_fonts::FontDb;
use diacraft_fonts::synth::SynthFont;
use diacraft_render::Renderer;

use crate::painting::picture::pictures::{foreign, picture};
use crate::support::meta_build::*;
use crate::support::*;

/// The letter only the fallback faces have. A face's glyph is a box three quarters of its advance wide.
const LAMBDA: &str = "λ";
/// A font record with a weight of 700.
const BOLD_WEIGHT: i32 = 700;
/// Where a `font_record`'s weight starts in the record's bytes.
const WEIGHT_AT: usize = 28;
/// The text alignment `TA_BASELINE`: the reference point of a text record is on its baseline.
const BASELINE: u32 = 0x18;

fn db(faces: &[SynthFont]) -> FontDb {
    let mut db = FontDb::empty();
    for face in faces {
        assert_eq!(db.add_font_data(face.build()).added, 1, "{} should parse", face.family);
    }
    db
}

/// The picture of one `λ` in `Main` at 20 pixels to the em, at x = 5 and baseline y = 30, in the weight `weight`.
fn drawn(db: FontDb, weight: i32) -> Pic {
    drawn_text(db, weight, LAMBDA)
}

/// As [`drawn`], with `text` for the letter.
fn drawn_text(db: FontDb, weight: i32, text: &str) -> Pic {
    let mut font = font_record(1, -20, "Main", 0);
    font[WEIGHT_AT..WEIGHT_AT + 4].copy_from_slice(&weight.to_le_bytes());
    let recs = vec![font, r(37, &u32s(&[1])), r(22, &u32s(&[BASELINE])), text_record([5, 30], text, &[], 0)];
    let doc = one_page(vec![picture(1.0, 1.0, 2.0, 1.0, foreign("EnhMetaFile", "image/x-emf", emf(&recs)))]);
    let mut renderer = Renderer::with_fonts(db);
    renderer.set_limits(diacraft_render::Limits::unlimited_time());
    draw_with(&mut renderer, &doc)
}

/// Is frame pixel `(u, v)` dark? Forty frame pixels to the inch, from the picture's left and top.
fn dark(pic: &Pic, u: f64, v: f64) -> bool {
    pic.is_dark(1.0 + u / 40.0, 2.0 - v / 40.0)
}

/// The fallback faces: a narrow box (6 pixels wide) in the regular face, a wide one (15 pixels) in the bold.
fn greek(style: &str, advance: u16) -> SynthFont {
    SynthFont::new("Greek").styled(style).chars(LAMBDA, advance)
}

#[test]
fn a_bold_metafile_text_takes_its_missing_letter_from_a_bold_face() {
    let faces = [SynthFont::new("Main").ascii(500), SynthFont::new("Main").styled("Bold").ascii(500), greek("Regular", 400), greek("Bold", 1000)];
    let pic = drawn(db(&faces), BOLD_WEIGHT);
    assert!(dark(&pic, 17.0, 25.0), "the bold face's box reaches 17 pixels");
}

#[test]
fn a_regular_metafile_text_takes_its_missing_letter_from_a_regular_face() {
    let pic = drawn(db(&[SynthFont::new("Main").ascii(500), greek("Bold", 1000), greek("Regular", 400)]), 400);
    assert!(dark(&pic, 8.0, 25.0), "the box is there");
    assert!(!dark(&pic, 17.0, 25.0), "the regular face's box ends at 11 pixels");
}

#[test]
fn a_made_up_bold_is_made_up_over_a_regular_face_and_not_a_bold_one() {
    // `Main` has no bold, so its own letters are thickened. The letter that stands in for one of them is asked for in bold as the text is, and is
    // thickened by what its own face lacks: a stroke 0.7 pixels wide about it, 0.35 beyond its box.
    let main = || SynthFont::new("Main").ascii(500);
    let bold = drawn(db(&[main(), greek("Regular", 400), greek("Bold", 1000)]), BOLD_WEIGHT);
    assert!(dark(&bold, 17.0, 25.0), "the bold face's box, though `Main` is a regular face");
    assert!(!dark(&bold, 20.2, 25.0), "the box ends at 20 pixels: a bold face is not thickened");
    let regular = drawn(db(&[main(), greek("Regular", 400)]), BOLD_WEIGHT);
    assert!(dark(&regular, 11.1, 25.0), "the regular face's box ends at 11 pixels and is thickened");
    assert!(!dark(&regular, 17.0, 25.0), "it is the regular face's box");
}

/// A face of `family` with `e`, 500 wide, and the acute accent, 200 wide.
fn parts(family: &str) -> SynthFont {
    SynthFont::new(family).chars("e", 500).chars("\u{301}", 200)
}

/// Is some pixel above the base letter's box dark: the mark's place?
fn mark_drawn(pic: &Pic) -> bool {
    (2..15).any(|v| (2..20).any(|u| dark(pic, f64::from(u), f64::from(v))))
}

#[test]
fn the_named_face_builds_the_letter_it_lacks() {
    let pic = drawn_text(db(&[parts("Main"), SynthFont::new("Other").chars("é", 1000)]), 400, "é");
    assert!(dark(&pic, 8.0, 25.0), "the box is there");
    assert!(!dark(&pic, 17.0, 25.0), "the named face's `e`, not the wide letter of the other face");
    assert!(mark_drawn(&pic), "the accent stands over the letter");
}

#[test]
fn a_fallback_face_that_builds_the_letter_draws_it() {
    let pic = drawn_text(db(&[SynthFont::new("Main").ascii(500), parts("Parts")]), 400, "é");
    assert!(dark(&pic, 8.0, 25.0), "the `e` is there");
    assert!(mark_drawn(&pic), "with its accent");
}
