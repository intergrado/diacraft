//! A text in a variable font, in an SVG: it names the weight it is drawn at with its family, and its
//! letters stand where that weight puts them. In the made font a letter is 0.9 of the size wide at 400 and 1.2 at 700.

use diacraft_doc::Document;
use diacraft_fonts::FontDb;
use diacraft_fonts::synth::SynthFont;
use diacraft_render::{Renderer, SkipKind};
use diacraft_svg::{SvgOptions, TextMode};

use crate::support::*;
use crate::svg::styled;

/// The size of the labels, 0.3 inch, in pixels of the file.
const SIZE: f64 = 28.8;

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

#[test]
fn a_plain_word_names_no_weight_and_a_bold_one_names_700() {
    let (out, root) = export_with(&mut renderer(900), &plain_over_bold(), &SvgOptions::default());
    assert_eq!(out.count(SkipKind::TextAsOutlines), 0, "{:?}", out.skipped);
    let texts = named(&root, "text");
    assert_eq!(texts.iter().map(|t| t.text()).collect::<Vec<_>>(), ["Plain", "Bold"]);
    assert_eq!(texts.iter().map(|t| t.attr("font-weight")).collect::<Vec<_>>(), [None, Some("700")]);
    for (text, step) in texts.iter().zip([0.9, 1.2]) {
        let xs = numbers(attr(text, "x"));
        assert!(xs.windows(2).all(|w| close(w[1] - w[0], step * SIZE)), "{xs:?}");
    }
}

#[test]
fn a_font_that_ends_or_begins_beside_the_weight_asked_for_names_the_one_it_is_drawn_at() {
    let mut db = FontDb::bundled();
    assert_eq!(db.add_font_data(SynthFont::new("Thin Han").ascii(600).weights(500, 500, 900).build()).added, 1);
    let (_, root) = export_with(&mut Renderer::with_fonts(db), &plain_over_bold(), &SvgOptions::default());
    assert_eq!(named(&root, "text").iter().map(|t| t.attr("font-weight")).collect::<Vec<_>>(), [Some("500"), Some("700")]);
    // A bold that strokes make of the weight 500 asks the viewer for a bold, as every made-up one does.
    let (_, root) = export_with(&mut renderer(500), &plain_over_bold(), &SvgOptions::default());
    assert_eq!(named(&root, "text").iter().map(|t| t.attr("font-weight")).collect::<Vec<_>>(), [None, Some("700")]);
}

#[test]
fn letters_drawn_as_outlines_are_those_of_the_weight() {
    let options = SvgOptions { text: TextMode::AsOutlines, ..SvgOptions::default() };
    let (_, root) = export_with(&mut renderer(900), &plain_over_bold(), &options);
    let drawn: Vec<f64> = named(&root, "path")
        .into_iter()
        .filter(|p| p.attr("fill") == Some("#00aa00"))
        .map(|p| {
            let (left, _, right, _) = bbox(attr(p, "d"));
            (right - left) / SIZE
        })
        .collect();
    // The boxes are 0.75 of the size wide at 400 and 1.05 at 700, one path for a letter or one for a word.
    let words = [4.0 * 0.9 + 0.75, 3.0 * 1.2 + 1.05];
    let letters = [[0.75; 5].as_slice(), &[1.05; 4]].concat();
    let is = |want: &[f64]| drawn.len() == want.len() && drawn.iter().zip(want).all(|(seen, want)| (seen - want).abs() < 0.02);
    assert!(is(&words) || is(&letters), "{drawn:?}");
}
