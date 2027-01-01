//! A letter a face lacks and builds from its own letter and accent, in a PDF: two glyphs for one
//! character, the accent raised. The words around it and the letter itself are text, and the page looks as the layout says.

use diacraft_doc::RowKey;
use diacraft_fonts::FontDb;
use diacraft_fonts::synth::SynthFont;
use diacraft_render::{Renderer, SkipKind};
use diacraft_testkit::build::ShapeBuilder;

use crate::pdf::styled;
use crate::support::*;

pub(crate) const WORDS: &str = "\u{11C}is revido, amiko";
const GREEN: [u8; 3] = [0, 170, 0];
/// A thousandth of the em of the labels, 21.6 points.
const NEAR: f64 = 0.0216;

/// A renderer with, beside the bundled faces, `Plain Sans`: ASCII, each 500 of 1,000 wide, and a circumflex, in a regular face only. It has no ready `Ĝ`.
fn renderer_with(fs_type: u16) -> Renderer {
    let mut font = SynthFont::new("Plain Sans").ascii(500).chars("\u{302}", 200);
    font.fs_type = fs_type;
    let mut db = FontDb::bundled();
    assert_eq!(db.add_font_data(font.build()).added, 1);
    Renderer::with_fonts(db)
}

pub(crate) fn renderer() -> Renderer {
    renderer_with(0)
}

/// `text` in `Plain Sans` with `Char.Style` `style` (1 bold, 2 italic, 3 both), in the upper part of the page.
pub(crate) fn words(text: &str, style: u32) -> ShapeBuilder {
    styled(2, 2.5, text, "Plain Sans", style)
}

#[test]
fn a_sentence_with_a_built_letter_is_text_letter_for_letter() {
    let (out, seen) = export_with(&mut renderer(), &one_page(vec![words(WORDS, 0)]), &plain());
    assert_eq!(out.count(SkipKind::TextAsOutlines), 0, "{:?}", out.skipped);
    assert_eq!(seen.taken, WORDS);
    assert!(seen.with_colour(GREEN).is_empty(), "no letter is drawn as outlines");
    assert_eq!(seen.glyphs.len(), WORDS.chars().count() + 1, "the accent is a glyph of its own");
    // The spans are inside the one text object: poppler finds no letter in a span round an object. The first says the letter for its base, and the second nothing
    // for the accent: poppler takes a span to end where its last glyph does, and would find a space between the accent's end and the next letter.
    let written = String::from_utf8_lossy(&out.bytes);
    let spans: Vec<&str> = written.split("/ActualText").skip(1).map(|span| span.split(">>BDC").next().unwrap()).collect();
    assert_eq!(spans, ["<FEFF011C>", "()"], "{written}");
    let (before, _) = written.split_once("/ActualText").expect("a span");
    assert!(before.rfind("\nBT") > before.rfind("\nET\n"), "{before}");
    assert_eq!(written.matches("\nBT").count(), 1, "one text object for the sentence");
    assert!(!written.contains("/MCID"), "no mark for a structure the file does not have");
}

#[test]
fn a_built_letter_leaves_its_parts_the_characters_they_are_elsewhere() {
    // The font's map holds one meaning for a glyph. A reader that knows no `/ActualText` reads every later `G` by it, so it is `G` and not `Ĝ`.
    let doc = one_page(vec![words(WORDS, 0), styled(3, 0.5, "Go", "Plain Sans", 0)]);
    let (_, seen) = export_with(&mut renderer(), &doc, &plain());
    assert_eq!(seen.taken, format!("{WORDS}Go"));
    assert_eq!(seen.text(), "G\u{302}is revido, amikoGo");
}

#[test]
fn a_built_letter_in_a_made_up_bold_or_slant_is_text() {
    let tan = 12f64.to_radians().tan();
    for style in 1..=3 {
        let (out, seen) = export_with(&mut renderer(), &one_page(vec![words(WORDS, style)]), &plain());
        assert_eq!(out.count(SkipKind::TextAsOutlines), 0, "style {style}: {:?}", out.skipped);
        assert_eq!(seen.taken, WORDS, "style {style}");
        assert!(seen.with_colour(GREEN).is_empty(), "style {style}: no letter is drawn as outlines");
        // The accent leans and is stroked as its letter is.
        let lean = if style & 2 == 2 { tan } else { 0.0 };
        assert!(seen.glyphs.iter().all(|g| (g.matrix[2] / -g.matrix[3] - lean).abs() < 1e-4), "style {style}: {:?}", seen.glyphs);
        let stroked = if style & 1 == 1 { seen.glyphs.len() } else { 0 };
        assert_eq!(seen.glyph_strokes.len(), stroked, "style {style}");
        assert!(seen.glyph_strokes.iter().all(|g| (g.width - 0.648).abs() < 1e-3), "style {style}: {:?}", seen.glyph_strokes);
    }
}

#[test]
fn a_built_letter_in_a_made_up_bold_that_is_not_opaque_is_filled_once_as_text_and_stroked_where_it_stands() {
    let sb = words(WORDS, 1).row_cell("Character", None, RowKey::Ix(0), "ColorTrans", "0.5");
    let (out, seen) = export_with(&mut renderer(), &one_page(vec![sb]), &plain());
    assert_eq!(out.count(SkipKind::TextAsOutlines), 0, "{:?}", out.skipped);
    assert_eq!(seen.taken, WORDS);
    assert!(seen.glyph_strokes.is_empty(), "no stroked text: {:?}", seen.glyph_strokes);
    let strokes = seen.with_colour(GREEN);
    let drawn: Vec<_> = seen.glyphs.iter().filter(|g| g.drawn).collect();
    assert_eq!(strokes.len(), drawn.len());
    // A glyph of the face is a box that stands on its origin.
    for (stroke, glyph) in strokes.iter().zip(&drawn) {
        assert!(stroke.stroked && (f64::from(stroke.width) - 0.648).abs() < 1e-3, "{stroke:?}");
        assert!((stroke.bbox.x0 - glyph.origin.x).abs() < NEAR && (stroke.bbox.y1 - glyph.origin.y).abs() < NEAR, "{stroke:?} {glyph:?}");
    }
}

#[test]
fn each_glyph_of_a_built_letter_stands_where_the_layout_put_it() {
    for (style, scale, angle) in [(0, "1", "0"), (1, "1", "0"), (2, "1", "0"), (3, "1", "0"), (0, "1.2", "0"), (2, "1.2", "0.4")] {
        let sb = words("\u{11C}is, \u{11D}", style).cell("Angle", angle).row_cell("Character", None, RowKey::Ix(0), "FontScale", scale);
        let doc = one_page(vec![sb]);
        let laid = places(&mut renderer(), &doc);
        let (_, seen) = export_with(&mut renderer(), &doc, &plain());
        let what = format!("style {style}, scale {scale}, angle {angle}");
        assert_eq!(seen.glyphs.len(), laid.len(), "{what}");
        assert!((laid[1] - laid[0]).hypot() > 10.0, "{what}: the accent is well above its letter: {laid:?}");
        for (glyph, at) in seen.glyphs.iter().zip(&laid) {
            assert!((glyph.origin - *at).hypot() < NEAR, "{what}: {:?} at {:?}, laid at {at:?}", glyph.text, glyph.origin);
        }
    }
}

#[test]
fn a_letter_no_face_draws_is_the_only_outline_of_its_sentence() {
    let (out, seen) = export_with(&mut renderer(), &one_page(vec![words("Ask \u{D55C} now", 0)]), &plain());
    assert_eq!(seen.taken, "Ask  now");
    assert_eq!(out.count(SkipKind::TextAsOutlines), 1, "{:?}", out.skipped);
    let boxes = seen.with_colour(GREEN);
    assert_eq!(boxes.len(), 1, "{boxes:?}");
    // The box stands between the words: after the space that follows "Ask", before the one that "now" follows.
    let (before, after) = (seen.glyphs[3].origin.x, seen.glyphs[4].origin.x);
    assert!(boxes[0].bbox.x0 > before && boxes[0].bbox.x1 < after, "{:?} between {before} and {after}", boxes[0].bbox);
}

#[test]
fn a_run_in_a_face_that_may_not_be_embedded_is_one_piece_of_outlines() {
    let (out, seen) = export_with(&mut renderer_with(2), &one_page(vec![words("\u{11C}is \u{D55C} amiko", 0)]), &plain());
    assert!(seen.glyphs.is_empty(), "{:?}", seen.glyphs);
    assert_eq!(out.count(SkipKind::TextAsOutlines), 1, "{:?}", out.skipped);
}

#[test]
fn the_marks_over_joined_letters_are_text() {
    // Meem with a fatha, reh with a sukun: the marks stand off the baseline, and right to left the shaper gives a mark before its letter.
    let text = "\u{645}\u{64E}\u{631}\u{652}";
    let (out, seen) = export(&one_page(vec![styled(2, 2.5, text, "DejaVu Sans", 0)]), &plain());
    assert_eq!(out.count(SkipKind::TextAsOutlines), 0, "{:?}", out.skipped);
    let sorted = |s: &str| {
        let mut chars: Vec<char> = s.chars().collect();
        chars.sort_unstable();
        chars
    };
    assert_eq!(sorted(&seen.taken), sorted(text), "each character once: {:?}", seen.taken);
}

#[test]
fn a_ligature_stands_for_all_its_letters() {
    let mut font = SynthFont::new("Joined Sans").ascii(500);
    // A ligature the face always makes; the optional ones (`liga`) are off in a layout.
    (font.ligatures, font.ligature_feature) = (vec![('f', 'i', 900)], *b"rlig");
    let mut db = FontDb::bundled();
    assert_eq!(db.add_font_data(font.build()).added, 1);
    let doc = one_page(vec![styled(2, 2.5, "office", "Joined Sans", 0)]);
    let (out, seen) = export_with(&mut Renderer::with_fonts(db), &doc, &plain());
    assert_eq!(out.count(SkipKind::TextAsOutlines), 0, "{:?}", out.skipped);
    assert_eq!((seen.taken.as_str(), seen.glyphs.len()), ("office", 5));
}

#[test]
fn a_run_of_ordinary_letters_is_one_text_object_of_these_bytes() {
    let hello = "q 1 0 0 -1 36 180 cm 0 0.6666667 0 rg\nBT 0 Tr/f0 21.6 Tf 1 0 0 -1 81 -29.52 Tm[(\\000\\001\\000\\002\\000\\003\\000\\003\\000\\004)]TJ\nET\nQ\n";
    let both = "q 1 0 -0.21255656 -1 29.72533 180 cm 0 0.6666667 0 rg 0 0.6666667 0 RG 0.648 w 1 J 1 j\n\
                BT 2 Tr/f0 21.6 Tf 1 0 0 -1 54 -29.52 Tm[(\\000\\001\\000\\002\\000\\003\\000\\004\\000\\005\\000\\006\\000\\002\\000\\007\\000\\b\\000\\t)]TJ\nET\nQ\n";
    for (text, style, expected) in [("Hello", 0, hello), ("Both words", 3, both)] {
        let (out, _) = export_with(&mut renderer(), &one_page(vec![words(text, style)]), &plain());
        let written = String::from_utf8_lossy(&out.bytes);
        assert_eq!(written.matches(expected).count(), 1, "{text}: {written}");
        assert_eq!(written.matches("\nBT ").count(), 1, "{text}: one text object");
    }
}

/// The hyphen of a line cut at a soft hyphen is drawn, and the file says it stands for U+00AD, so that a reader joins the word again. A hyphen that was typed has the same
/// glyph and stays a hyphen. A letter is 0.15 inch wide.
#[test]
fn the_hyphen_of_a_soft_hyphen_is_drawn_where_it_fits_and_stands_for_the_soft_hyphen() {
    for (letters, width, taken) in [
        ("aaaa\u{AD}bb", "0.8", "aaaa\u{AD}bb"),
        ("aaaa\u{AD}bb", "0.65", "aaaabb"),
        ("aaaa\u{AD}bb", "0.5", "aaaabb"),
        ("aaaa\u{AD} bb", "0.8", "aaaabb"),
    ] {
        let cut = words(letters, 0).cell("TxtWidth", width).cell("LeftMargin", "0").cell("RightMargin", "0");
        let doc = one_page(vec![cut, styled(3, 0.5, "a-b", "Plain Sans", 0)]);
        let (out, seen) = export_with(&mut renderer(), &doc, &plain());
        assert_eq!(seen.taken, format!("{taken}a-b"), "{letters:?} in {width}: {:?}", out.skipped);
        assert_eq!(seen.glyphs.len(), taken.chars().count() + 3, "{letters:?} in {width}: a glyph for each");
    }
}
