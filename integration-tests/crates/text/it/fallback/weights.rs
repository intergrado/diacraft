//! A variable font is laid out at the weight its text asks for: 400, and 700 for bold, with strokes
//! made up only where its axis ends below the bold weights. In the made font a letter is 0.9 of the size wide at 400 and 1.2 at 700.

use diacraft_fonts::synth::SynthFont;
use diacraft_text::{BlockFormat, CharFormat, GlyphRun, Laid, lay_out, style};

use crate::{cf, close, db, left, pt, run};

/// A font that is 100 with nothing set, where a letter is 0.6 of the size wide.
fn thin(family: &str, most: i16) -> SynthFont {
    SynthFont::new(family).ascii(600).chars("中文", 600).weights(100, 100, most)
}

fn bold(format: CharFormat) -> CharFormat {
    CharFormat { style: style::BOLD, ..format }
}

fn runs(laid: &Laid) -> Vec<&GlyphRun> {
    laid.lines.iter().flat_map(|line| line.runs.iter()).collect()
}

/// What each run of the text is drawn in: the family, the weight, and whether it is made bolder.
fn drawn(laid: &Laid) -> Vec<(&str, u16, bool)> {
    runs(laid).iter().map(|r| (r.face.family(), r.face.weight(), r.embolden > 0.0)).collect()
}

#[test]
fn a_plain_and_a_bold_word_in_one_font_are_each_as_wide_as_their_weight() {
    let db = db(&[thin("Thin", 900)]);
    let format = cf("Thin", 10.0);
    let laid = lay_out(&[run("ab", &format, &left()), run("cd", &bold(format.clone()), &left())], &BlockFormat::default(), None, &db);
    assert_eq!(drawn(&laid), [("Thin", 400, false), ("Thin", 700, false)]);
    close(laid.size.width, (2.0 * 0.9 + 2.0 * 1.2) * pt(10.0));
    assert_ne!(runs(&laid)[0].face.id(), runs(&laid)[1].face.id(), "what a renderer keeps of one weight is not taken for the other");
}

#[test]
fn a_line_breaks_by_the_widths_of_the_weight() {
    // Seven letters of 12 points are 1.05 inches wide at 400 and 1.4 at 700.
    let db = db(&[thin("Thin", 900)]);
    let format = cf("Thin", 12.0);
    let block = BlockFormat { left_margin: 0.0, right_margin: 0.0, ..BlockFormat::default() };
    let lines = |format: &CharFormat| lay_out(&[run("aaa bbb", format, &left())], &block, Some(1.1), &db).lines.len();
    assert_eq!((lines(&format), lines(&bold(format.clone()))), (1, 2));
}

#[test]
fn a_font_whose_axis_ends_below_the_bold_weights_is_made_bolder() {
    let db = db(&[thin("Short", 500)]);
    let laid = lay_out(&[run("ab", &bold(cf("Short", 10.0)), &left())], &BlockFormat::default(), None, &db);
    assert_eq!(drawn(&laid), [("Short", 500, true)]);
    close(laid.size.width, 2.0 * pt(10.0));
}

#[test]
fn letters_that_no_named_face_has_are_drawn_at_the_weight_of_their_text() {
    // The face that is looked at last has the letters too, and is not taken: the other draws both weights.
    let last = SynthFont::new("Some Fallback").chars("中文", 500);
    let db = db(&[SynthFont::new("Latin").ascii(500), last, thin("Han", 900)]);
    let format = cf("Latin", 10.0);
    let laid = lay_out(&[run("中文", &format, &left()), run("中文", &bold(format.clone()), &left())], &BlockFormat::default(), None, &db);
    assert_eq!(drawn(&laid), [("Han", 400, false), ("Han", 700, false)]);
    close(laid.size.width, (2.0 * 0.9 + 2.0 * 1.2) * pt(10.0));
}

#[test]
fn a_word_is_drawn_whole_in_the_font_that_has_all_its_letters_also_where_that_is_thin_with_nothing_set() {
    // A file with most of the letters, and a font that is 100 with nothing set and has them all.
    let most = SynthFont::new("Most").chars("软件设", 500);
    let db = db(&[SynthFont::new("Latin").ascii(500), most, SynthFont::new("Whole").chars("软件设计", 600).weights(100, 100, 900)]);
    let format = cf("Latin", 10.0);
    let laid = lay_out(&[run("软件设计", &format, &left()), run("软件设计", &bold(format.clone()), &left())], &BlockFormat::default(), None, &db);
    assert_eq!(drawn(&laid), [("Whole", 400, false), ("Whole", 700, false)]);
}
