//! A text in a variable font, in a PDF: letters that can be selected, in a fixed copy of the font at
//! the weight of the text, as wide in the file as on the page.
//!
//! The letters of the made font are boxes, 0.45 of the size wide with nothing set, at the weight 100, and their advance is 0.6; both are
//! wider by a thousandth of the size for each unit of weight.

use diacraft_doc::Document;
use diacraft_fonts::FontDb;
use diacraft_fonts::synth::SynthFont;
use diacraft_render::{Renderer, SkipKind};

use crate::pdf::styled;
use crate::readback::Seen;
use crate::support::*;

const GREEN: [u8; 3] = [0, 170, 0];
/// The size of the labels, 0.3 inch, in points.
const SIZE: f64 = 21.6;

/// A renderer with, beside the bundled faces, a font from the weight 100 up to `most`.
fn renderer(most: i16) -> Renderer {
    let mut db = FontDb::bundled();
    assert_eq!(db.add_font_data(SynthFont::new("Thin Han").ascii(600).weights(100, 100, most).build()).added, 1);
    Renderer::with_fonts(db)
}

/// "Plain" above and "Bold" in bold below.
fn plain_over_bold() -> Document {
    one_page(vec![styled(2, 2.5, "Plain", "Thin Han", 0), styled(3, 0.5, "Bold", "Thin Han", 1)])
}

/// How wide the ink of each letter is, as a share of the size.
fn ink(seen: &Seen) -> Vec<f64> {
    seen.glyphs.iter().map(|g| g.ink.width() / SIZE).collect()
}

/// The last width of each `/W` list of the file, in thousandths of the size: that of the letters, since `.notdef` comes first.
fn stated_widths(bytes: &[u8]) -> Vec<f64> {
    let written = String::from_utf8_lossy(bytes);
    let lists = written.split("/W").skip(1).filter_map(|rest| rest.trim_start().strip_prefix('[')?.split(']').next());
    lists.filter_map(|list| list.split_whitespace().next_back()?.parse().ok()).collect()
}

fn all_near(seen: &[f64], want: f64) -> bool {
    !seen.is_empty() && seen.iter().all(|v| (v - want).abs() < 2e-3)
}

#[test]
fn a_plain_and_a_bold_word_are_text_in_fixed_copies_of_the_font_at_their_weights() {
    let (doc, mut renderer) = (plain_over_bold(), renderer(900));
    let laid = places(&mut renderer, &doc);
    let (out, seen) = export_with(&mut renderer, &doc, &plain());
    assert_eq!(out.count(SkipKind::TextAsOutlines), 0, "{:?}", out.skipped);
    assert_eq!(seen.taken, "PlainBold");
    assert!(seen.with_colour(GREEN).is_empty(), "no letter is drawn as outlines");
    assert!(seen.glyphs.iter().all(|g| g.embedded) && seen.glyph_strokes.is_empty(), "the bold is the font's, and no stroke");
    let ink = ink(&seen);
    assert!(all_near(&ink[..5], 0.75) && all_near(&ink[5..], 1.05), "{ink:?}");
    assert_eq!(stated_widths(&out.bytes), [900.0, 1200.0]);
    assert_eq!(seen.glyphs.len(), laid.len());
    for (glyph, at) in seen.glyphs.iter().zip(&laid) {
        assert!((glyph.origin - *at).hypot() < 0.03, "{:?} at {:?}, laid at {at:?}", glyph.text, glyph.origin);
    }
}

#[test]
fn a_font_whose_axis_ends_below_the_bold_weights_is_stroked_as_wide_as_on_the_page() {
    let (out, seen) = export_with(&mut renderer(500), &plain_over_bold(), &plain());
    assert_eq!(out.count(SkipKind::TextAsOutlines), 0, "{:?}", out.skipped);
    let ink = ink(&seen);
    assert!(all_near(&ink[..5], 0.75) && all_near(&ink[5..], 0.85), "{ink:?}");
    assert_eq!(seen.glyph_strokes.iter().map(|g| g.text.as_str()).collect::<String>(), "Bold");
    assert!(seen.glyph_strokes.iter().all(|g| (g.width - 0.03 * SIZE).abs() < 1e-3), "{:?}", seen.glyph_strokes);
}

#[test]
fn a_plain_and_a_bold_word_of_the_same_letters_are_in_two_fonts_of_two_names() {
    // A program that joins the fonts of a file by their names would draw both words in one weight.
    let doc = one_page(vec![styled(2, 2.5, "Same", "Thin Han", 0), styled(3, 0.5, "Same", "Thin Han", 1)]);
    let (out, _) = export_with(&mut renderer(900), &doc, &plain());
    let written = String::from_utf8_lossy(&out.bytes);
    let after = written.split("/FontName").skip(1).map(|rest| rest.trim_start().trim_start_matches('/'));
    let mut names: Vec<&str> = after.filter_map(|name| name.split(|c: char| c.is_whitespace() || c == '/').next()).collect();
    assert_eq!(names.len(), 2, "{names:?}");
    names.dedup();
    assert_eq!(names.len(), 2, "{names:?}");
}
