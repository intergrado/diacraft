//! The Asian letters of a text item of a metafile that no named face draws take one face that draws them all.

use std::collections::HashMap;
use std::time::Duration;

use diacraft_doc::Document;
use diacraft_fonts::synth::SynthFont;
use diacraft_fonts::{FontDb, FontStyle};

use super::super::*;
use crate::Recorder;
use crate::cells::read::{Cx, eval_ctx};
use crate::frames::limits::Limits;
use crate::lettering::text::Caches;

fn face(family: &str, chars: &str) -> SynthFont {
    SynthFont::new(family).chars(chars, 500)
}

fn thin(family: &str, chars: &str) -> SynthFont {
    face(family, chars).styled("Thin")
}

fn database(more: &[SynthFont]) -> FontDb {
    let mut fonts = FontDb::empty();
    let latin = SynthFont::new("Latin").ascii(500);
    for font in std::iter::once(&latin).chain(more) {
        assert_eq!(fonts.add_font_data(font.build()).added, 1, "{}", font.family);
    }
    fonts
}

/// The family that draws each character of `text`, in a metafile's text that names the face `family`; blanks are left out.
fn families(fonts: &FontDb, family: &str, text: &str) -> Vec<String> {
    let doc = Document::new_blank();
    let mut eval = eval_ctx();
    let cx = Cx::new(&doc, &mut eval);
    let mut caches = Caches::default();
    let mut canvas = Recorder::new(100, 100, Affine::IDENTITY);
    let frame = Frame::new(&cx, &mut canvas, fonts, &mut caches, Limits::default());
    let mut drawing =
        Drawing { report: mf::Report::default(), glyphs: 0, out_of_range: 0, clip_elements: 0, stops: HashMap::new(), halved: HashMap::new() };
    let own = fonts.resolve(family, FontStyle::default());
    let font = mf::Font { family: family.into(), bold: false, italic: false, underline: false, strike_out: false, symbol: false };
    let chars: Vec<char> = text.chars().collect();
    let glyphs = frame.glyphs_of(&own, &font, &chars, Duration::ZERO, &mut drawing);
    chars
        .iter()
        .zip(glyphs)
        .filter(|(c, _)| !c.is_whitespace())
        .map(|(_, g)| g.map_or_else(|| "none".to_owned(), |l| l.own.face.family().to_owned()))
        .collect()
}

#[test]
fn the_letters_of_a_word_of_a_picture_take_the_face_that_has_them_all() {
    let fonts = database(&[face("Few", "软设"), face("Other", "件计"), face("Whole", "软件设计")]);
    assert_eq!(families(&fonts, "Latin", "软件设计"), ["Whole"; 4]);
    assert_eq!(fonts.cover_searches(), 1, "one search for the letters, not one a letter");
}

#[test]
fn the_letters_of_a_word_of_a_picture_do_not_take_a_thin_face_that_has_them_all() {
    let fonts = database(&[face("Plain Han", "软件设"), thin("Thin Han", "软件设计")]);
    assert_eq!(families(&fonts, "Latin", "软件设计"), ["Plain Han", "Plain Han", "Plain Han", "Thin Han"]);
}

#[test]
fn latin_letters_of_a_picture_keep_their_face_beside_the_words() {
    let fonts = database(&[face("Few", "软设"), face("Other", "件计"), face("Whole", "软件设计")]);
    let got = families(&fonts, "Latin", "A 软件 2 设计");
    assert_eq!(got, ["Latin", "Whole", "Whole", "Latin", "Whole", "Whole"]);
}

#[test]
fn a_letter_the_face_of_the_picture_has_stays_in_it_and_the_rest_take_one_face() {
    let fonts = database(&[face("Named", "软"), face("Part", "件"), face("All", "软件设计")]);
    assert_eq!(families(&fonts, "Named", "软件设计"), ["Named", "All", "All", "All"]);
}

#[test]
fn a_picture_whose_letters_no_face_has_together_takes_each_from_the_face_that_has_it() {
    let fonts = database(&[face("Few", "软设"), face("Other", "件计")]);
    assert_eq!(families(&fonts, "Latin", "软件设计"), ["Few", "Other", "Few", "Other"]);
}

#[test]
fn the_korean_letters_of_a_picture_take_a_face_of_their_own() {
    let fonts = database(&[face("Part", "直한"), face("Korean", "한글"), face("Han", "直角")]);
    assert_eq!(families(&fonts, "Latin", "한글 直角"), ["Korean", "Korean", "Han", "Han"]);
}
