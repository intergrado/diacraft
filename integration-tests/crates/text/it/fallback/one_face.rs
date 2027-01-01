//! The Asian letters of a text that no named face draws take one face that draws them all.

use diacraft_fonts::FontDb;
use diacraft_fonts::synth::SynthFont;
use diacraft_text::{BlockFormat, CharFormat, Drawn, Laid, Note, Rgba, lay_out, style, work};

use crate::{cf, db, left, pt, run};

fn block() -> BlockFormat {
    BlockFormat { vertical_align: 0, height: Some(2.0), ..BlockFormat::default() }
}

/// A face of `family` with the letters of `chars`, each `advance` units wide.
fn face(family: &str, chars: &str, advance: u16) -> SynthFont {
    SynthFont::new(family).chars(chars, advance)
}

/// A thin face of `family` with the letters of `chars`, each `advance` units wide.
fn thin(family: &str, chars: &str, advance: u16) -> SynthFont {
    face(family, chars, advance).styled("Thin")
}

/// A face of `family` with the letters of `chars`, each `advance` units wide, of weight class `weight`.
fn weighed(family: &str, chars: &str, advance: u16, weight: u16) -> SynthFont {
    let mut font = face(family, chars, advance);
    font.weight = Some(weight);
    font
}

/// The Latin face of a label: printable ASCII alone.
fn latin() -> SynthFont {
    SynthFont::new("Latin").ascii(500)
}

/// Each letter of the text with the family of the face that draws it, in the order of the text.
fn drawn(laid: &Laid) -> Vec<(char, String)> {
    let mut all: Vec<(usize, char, String)> = Vec::new();
    for run in laid.lines.iter().flat_map(|line| line.runs.iter()) {
        for glyph in &run.glyphs {
            if let Drawn::Letter(c) = glyph.drawn
                && !c.is_whitespace()
            {
                all.push((glyph.chars.start, c, run.face.family().to_owned()));
            }
        }
    }
    all.sort_by_key(|(at, _, _)| *at);
    all.into_iter().map(|(_, c, family)| (c, family)).collect()
}

/// The same letters with the families given for them, one a letter, blanks left out.
fn in_faces(text: &str, families: &[&str]) -> Vec<(char, String)> {
    text.chars().filter(|c| !c.is_whitespace()).zip(families.iter().map(|f| (*f).to_owned())).collect()
}

/// The family that draws every letter of `text` but the blanks.
fn all_in(text: &str, family: &str) -> Vec<(char, String)> {
    text.chars().filter(|c| !c.is_whitespace()).map(|c| (c, family.to_owned())).collect()
}

fn lay(db: &FontDb, text: &str, c: &CharFormat) -> Laid {
    lay_out(&[run(text, c, &left())], &block(), None, db)
}

fn words() -> Vec<SynthFont> {
    vec![latin(), face("Few", "软设", 500), face("Other", "件计", 500), face("Whole", "软件设计", 700)]
}

#[test]
fn a_word_the_first_faces_have_only_in_part_is_drawn_whole_in_the_face_that_has_it_all() {
    let db = db(&words());
    let laid = lay(&db, "软件设计", &cf("Latin", 12.0));
    assert_eq!(drawn(&laid), all_in("软件设计", "Whole"));
    // The width of the line is that of the letters as they are drawn (TEXTWIDTH).
    crate::close(laid.size.width, 4.0 * 0.7 * pt(12.0));
}

#[test]
fn where_no_face_has_all_the_letters_each_goes_its_own_way() {
    let db = db(&words()[..3]);
    let laid = lay(&db, "软件设计", &cf("Latin", 12.0));
    assert_eq!(drawn(&laid), in_faces("软件设计", &["Few", "Other", "Few", "Other"]));
}

#[test]
fn a_letter_only_one_face_has_sends_every_letter_its_own_way() {
    let db = db(&[latin(), face("Part", "软龘", 500), face("Most", "软件", 500)]);
    let laid = lay(&db, "软件龘", &cf("Latin", 12.0));
    assert_eq!(drawn(&laid), in_faces("软件龘", &["Part", "Most", "Part"]));
}

#[test]
fn a_letter_a_named_face_has_stays_in_it_and_the_rest_take_one_face() {
    let db = db(&[latin(), face("Named", "软", 500), face("Part", "件", 500), face("All", "软件设计", 500)]);
    let c = CharFormat { asian_font: "Named".to_owned(), ..cf("Latin", 12.0) };
    let laid = lay(&db, "软件设计", &c);
    assert_eq!(drawn(&laid), in_faces("软件设计", &["Named", "All", "All", "All"]));
}

#[test]
fn an_asian_face_with_some_of_the_letters_keeps_them_and_the_first_face_with_all_the_rest_takes_those() {
    let db = db(&words());
    let c = CharFormat { asian_font: "Few".to_owned(), ..cf("Latin", 12.0) };
    let laid = lay(&db, "软件设计", &c);
    assert_eq!(drawn(&laid), in_faces("软件设计", &["Few", "Other", "Few", "Other"]));
}

#[test]
fn a_letter_the_font_cell_has_stays_in_it_as_one_the_asian_face_has_does() {
    let font = SynthFont::new("Latin").ascii(500).chars("软", 500);
    let db = db(&[face("Part", "件", 500), font, face("All", "软件设计", 500)]);
    let laid = lay(&db, "软件设计", &cf("Latin", 12.0));
    assert_eq!(drawn(&laid), in_faces("软件设计", &["Latin", "All", "All", "All"]));
}

#[test]
fn latin_letters_digits_and_blanks_between_two_words_keep_their_face_and_do_not_part_them() {
    let db = db(&words());
    let text = "Plan 软件 A 设计 12";
    let laid = lay(&db, text, &cf("Latin", 12.0));
    let families = ["Latin", "Latin", "Latin", "Latin", "Whole", "Whole", "Latin", "Whole", "Whole", "Latin", "Latin"];
    assert_eq!(drawn(&laid), in_faces(text, &families));
}

#[test]
fn runs_that_differ_in_colour_or_underline_and_the_lines_of_one_text_take_one_face() {
    let db = db(&words());
    let c = cf("Latin", 12.0);
    let red = CharFormat { color: Rgba { r: 200, g: 0, b: 0, a: 255 }, ..c.clone() };
    let underlined = CharFormat { style: style::UNDERLINE, ..c.clone() };
    let laid = lay_out(&[run("软", &red, &left()), run("件", &underlined, &left()), run("\n设\u{2028}计", &c, &left())], &block(), None, &db);
    assert_eq!(drawn(&laid).into_iter().map(|(_, f)| f).collect::<Vec<_>>(), ["Whole"; 4]);
}

#[test]
fn the_korean_letters_take_a_face_of_their_own_beside_the_han() {
    let db = db(&[latin(), face("Part", "直한", 500), face("Korean", "한글", 500), face("Han", "直角骨", 500)]);
    let text = "한글 直角骨";
    let laid = lay(&db, text, &cf("Latin", 12.0));
    assert_eq!(drawn(&laid), in_faces(text, &["Korean", "Korean", "Han", "Han", "Han"]));
}

#[test]
fn kana_and_han_are_one_set() {
    let db = db(&[latin(), face("Part", "か漢", 500), face("All", "かな漢字", 500)]);
    let laid = lay(&db, "かな漢字", &cf("Latin", 12.0));
    assert_eq!(drawn(&laid), all_in("かな漢字", "All"));
}

#[test]
fn a_thin_face_that_has_all_the_letters_is_passed_over_for_a_plain_face_that_has_most() {
    let plain = face("Plain Han", "软件设", 500);
    let thin = thin("Thin Han", "软件设计", 500);
    let database = db(&[latin(), plain.clone(), thin.clone()]);
    let laid = lay(&database, "软件设计", &cf("Latin", 12.0));
    assert_eq!(drawn(&laid), in_faces("软件设计", &["Plain Han", "Plain Han", "Plain Han", "Thin Han"]));
    // Thin first, the search for the set passes it over too, and each letter's own search, unchanged, takes the first face that has it.
    let database = db(&[latin(), thin, plain]);
    let laid = lay(&database, "软件设计", &cf("Latin", 12.0));
    assert_eq!(drawn(&laid), all_in("软件设计", "Thin Han"));
}

#[test]
fn a_regular_face_after_a_thin_and_a_plain_one_takes_the_whole_word() {
    let plain = face("Plain Han", "软件设", 500);
    let thin = thin("Thin Han", "软件设计", 500);
    let whole = face("Whole Han", "软件设计", 500);
    for fonts in [vec![latin(), plain.clone(), thin.clone(), whole.clone()], vec![latin(), thin.clone(), plain.clone(), whole.clone()]] {
        let db = db(&fonts);
        let laid = lay(&db, "软件设计", &cf("Latin", 12.0));
        assert_eq!(drawn(&laid), all_in("软件设计", "Whole Han"));
    }
}

#[test]
fn a_thin_face_that_is_the_only_asian_face_still_draws_every_letter() {
    let db = db(&[latin(), thin("Thin Han", "软件设计", 500)]);
    let laid = lay(&db, "软件设计", &cf("Latin", 12.0));
    assert_eq!(drawn(&laid), all_in("软件设计", "Thin Han"));
}

#[test]
fn a_single_asian_letter_skips_a_thin_face_for_a_regular_one() {
    let db = db(&[latin(), thin("Thin Han", "软", 500), face("Regular Han", "软", 500)]);
    let laid = lay(&db, "软", &cf("Latin", 12.0));
    assert_eq!(drawn(&laid), all_in("软", "Regular Han"));
}

#[test]
fn the_lightest_common_face_has_weight_class_300() {
    let regular = face("Regular Han", "软件", 500);
    let db_300 = db(&[latin(), weighed("Light Han", "软件", 500, 300), regular.clone()]);
    let laid = lay(&db_300, "软件", &cf("Latin", 12.0));
    assert_eq!(drawn(&laid), all_in("软件", "Light Han"));
    let db_299 = db(&[latin(), weighed("Under Han", "软件", 500, 299), regular]);
    let laid = lay(&db_299, "软件", &cf("Latin", 12.0));
    assert_eq!(drawn(&laid), all_in("软件", "Regular Han"));
}

#[test]
fn a_thin_face_the_run_names_draws_every_letter_it_has() {
    let db = db(&[latin(), face("Plain Han", "软件设计", 500), thin("Thin Han", "软件设计", 500)]);
    let c = CharFormat { asian_font: "Thin Han".to_owned(), ..cf("Latin", 12.0) };
    let laid = lay(&db, "软件设计", &c);
    assert_eq!(drawn(&laid), all_in("软件设计", "Thin Han"));
}

#[test]
fn a_bold_word_passes_over_a_thin_face_too() {
    let db = db(&[latin(), thin("Thin Han", "软件设计", 500), face("Plain Han", "软件设计", 500)]);
    let bold = CharFormat { style: style::BOLD, ..cf("Latin", 12.0) };
    let laid = lay(&db, "软件设计", &bold);
    assert_eq!(drawn(&laid), all_in("软件设计", "Plain Han"));
    assert!(laid.lines.iter().flat_map(|l| l.runs.iter()).all(|r| r.embolden > 0.0), "made bold: {laid:?}");
}

#[test]
fn a_bold_word_takes_one_face_and_is_made_bold_where_that_has_no_bold() {
    let db = db(&[latin(), SynthFont::new("Few").styled("Bold").chars("软设", 500), face("Whole", "软件设计", 500)]);
    let bold = CharFormat { style: style::BOLD, ..cf("Latin", 12.0) };
    let laid = lay(&db, "软件设计", &bold);
    assert_eq!(drawn(&laid), all_in("软件设计", "Whole"));
    assert!(laid.lines.iter().flat_map(|l| l.runs.iter()).all(|r| r.embolden > 0.0), "made bold: {laid:?}");
}

#[test]
fn a_bold_word_takes_a_family_whose_upright_face_is_not_thin() {
    let db = db(&[
        latin(),
        SynthFont::new("Thin Upright").styled("Thin").chars("软件", 500),
        SynthFont::new("Thin Upright").styled("Bold").chars("软件", 500),
        face("Regular Upright", "软件", 500),
        SynthFont::new("Regular Upright").styled("Bold").chars("软件", 500),
    ]);
    let bold = CharFormat { style: style::BOLD, ..cf("Latin", 12.0) };
    let laid = lay(&db, "软件", &bold);
    assert_eq!(drawn(&laid), all_in("软件", "Regular Upright"));
}

#[test]
fn a_bold_run_and_a_slanted_run_take_the_face_of_their_own_style_that_has_all_their_letters() {
    let db = db(&[
        latin(),
        face("Part", "软", 500),
        face("All", "软件", 500),
        SynthFont::new("All").styled("Bold").chars("软件", 500),
        SynthFont::new("All").styled("Italic").chars("软件", 500),
    ]);
    let regular = cf("Latin", 12.0);
    let bold = CharFormat { style: style::BOLD, ..regular.clone() };
    let italic = CharFormat { style: style::ITALIC, ..regular.clone() };
    let laid = lay_out(&[run("软件", &bold, &left()), run("软件", &italic, &left()), run("软件", &regular, &left())], &block(), None, &db);
    let styles: Vec<(String, String)> =
        laid.lines.iter().flat_map(|l| l.runs.iter()).map(|r| (r.face.family().to_owned(), r.face.style_name().to_owned())).collect();
    let all = |style: &str| ("All".to_owned(), style.to_owned());
    assert_eq!(styles, [all("Bold"), all("Italic"), all("Regular")]);
}

#[test]
fn a_note_that_a_face_stands_in_for_the_missing_asian_face_is_given_once() {
    let db = db(&words());
    let c = CharFormat { asian_font: "Gone".to_owned(), ..cf("Latin", 12.0) };
    let laid = lay(&db, "软件 设计", &c);
    assert_eq!(drawn(&laid), in_faces("软件 设计", &["Whole"; 4]));
    let gone = laid.notes.iter().filter(|n| matches!(n, Note::StandIn { requested, .. } if requested == "Gone")).count();
    assert_eq!(gone, 1, "{:?}", laid.notes);
}

/// `count` different Han letters from U+4E00.
fn han(count: u32) -> String {
    (0..count).filter_map(|i| char::from_u32(0x4E00 + i)).collect()
}

/// The first faces of a database: the Latin one, `Part` with the first five letters, and the others.
fn part_and(more: Vec<SynthFont>) -> FontDb {
    let mut all = vec![latin(), face("Part", &han(5), 500)];
    all.extend(more);
    db(&all)
}

#[test]
fn a_thousand_letters_that_one_face_has_make_two_searches_not_a_thousand() {
    let text = han(1000);
    let db = part_and(vec![face("All", &text, 500)]);
    work::reset();
    let laid = lay(&db, &text, &cf("Latin", 12.0));
    assert_eq!(work::face_searches(), 2, "one for the first letter and one for the set, not one a letter");
    assert_eq!(drawn(&laid), all_in(&text, "All"));
}

#[test]
fn a_letter_past_the_ones_searched_for_together_that_the_face_lacks_looks_for_itself() {
    // Eighty letters: the face found for the first of them lacks the seventieth, which alone looks for a face of its own.
    let text = han(80);
    let seventieth = text.chars().nth(69).unwrap().to_string();
    let lacking = text.replace(&seventieth, "");
    let db = part_and(vec![face("Most", &lacking, 500), face("Rare", &seventieth, 500)]);
    work::reset();
    let laid = lay(&db, &text, &cf("Latin", 12.0));
    let want: Vec<(char, String)> = text.chars().enumerate().map(|(i, c)| (c, if i == 69 { "Rare" } else { "Most" }.to_owned())).collect();
    assert_eq!(drawn(&laid), want);
    assert_eq!(work::face_searches(), 3, "the first letter's, the set's and the one of the letter it lacks");
}

#[test]
fn a_text_laid_out_again_makes_no_further_search_of_the_faces() {
    let text = han(20);
    let db = part_and(vec![face("All", &text, 500)]);
    lay(&db, &text, &cf("Latin", 12.0));
    let searches = db.cover_searches();
    lay(&db, &text, &cf("Latin", 12.0));
    assert_eq!(db.cover_searches(), searches, "the answer for the letters is remembered");
}

#[test]
fn letters_no_face_has_make_no_search_for_them_together() {
    let db = db(&[latin()]);
    work::reset();
    lay(&db, "软件设", &cf("Latin", 12.0));
    assert_eq!(work::face_searches(), 3, "one for each letter, as each would look for itself");
}

#[test]
fn a_text_whose_letters_named_faces_have_makes_no_search() {
    let db = db(&words());
    let c = CharFormat { asian_font: "Whole".to_owned(), ..cf("Latin", 12.0) };
    work::reset();
    let laid = lay(&db, "Plan 软件设计", &c);
    assert_eq!(work::face_searches(), 0);
    assert_eq!(drawn(&laid).last(), Some(&('计', "Whole".to_owned())));
}

#[test]
fn letters_of_other_scripts_still_go_their_own_way() {
    let db = db(&[latin(), face("Part", "α", 500), face("All", "αβγ", 500)]);
    let laid = lay(&db, "αβγ", &cf("Latin", 12.0));
    assert_eq!(drawn(&laid), in_faces("αβγ", &["Part", "All", "All"]));
}

#[test]
fn a_block_of_text_that_runs_down_takes_the_same_face() {
    let db = db(&words());
    let down = BlockFormat { text_direction: 1, height: Some(3.0), ..block() };
    let laid = lay_out(&[run("软件设计", &cf("Latin", 12.0), &left())], &down, Some(1.0), &db);
    assert_eq!(drawn(&laid).into_iter().map(|(_, f)| f).collect::<Vec<_>>(), ["Whole"; 4]);
}
