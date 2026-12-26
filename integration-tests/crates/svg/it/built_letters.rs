//! Letters that are not one glyph each, in an SVG: a letter a face builds from its own letter and accent, a ligature, and
//! what is left as outlines by itself, a joined script or a letter no face draws, with the words around it as text.

use diacraft_doc::RowKey;
use diacraft_fonts::FontDb;
use diacraft_fonts::synth::SynthFont;
use diacraft_opc::xml::El;
use diacraft_render::{Renderer, SkipKind};
use diacraft_svg::SvgOptions;
use diacraft_testkit::build::ShapeBuilder;

use crate::support::*;
use crate::svg::styled;

const WORDS: &str = "\u{11C}is revido, amiko";

/// A renderer with, beside the bundled faces, `Plain Sans`: ASCII, each 500 of 1,000 wide, and a circumflex, in a regular face only. It has no ready `Ĝ`, and it always
/// draws `fi` as one glyph 900 wide.
fn renderer() -> Renderer {
    let mut font = SynthFont::new("Plain Sans").ascii(500).chars("\u{302}", 200);
    (font.ligatures, font.ligature_feature) = (vec![('f', 'i', 900)], *b"rlig");
    let mut db = FontDb::bundled();
    assert_eq!(db.add_font_data(font.build()).added, 1);
    Renderer::with_fonts(db)
}

fn words(text: &str, style: u32) -> ShapeBuilder {
    styled(2, 2.5, text, "Plain Sans", style)
}

/// What the letters of the page are written as, in the order they are painted: the characters of a `<text>`, or `None` for outlines.
fn pieces(root: &El) -> Vec<Option<String>> {
    let letters = all(root).into_iter().filter(|e| e.attr("fill") == Some("#00aa00"));
    letters.map(|e| e.is("text").then(|| e.text())).collect()
}

fn text(s: &str) -> Option<String> {
    Some(s.to_owned())
}

#[test]
fn a_sentence_with_a_built_letter_is_one_text_element_with_its_characters() {
    let (out, root) = export_with(&mut renderer(), &one_page(vec![words(WORDS, 0)]), &SvgOptions::default());
    assert_eq!(pieces(&root), [text(WORDS)], "{:?}", out.skipped);
    assert_eq!(out.count(SkipKind::TextAsOutlines), 0, "{:?}", out.skipped);
    // One x a character, the built letter's its base's: each letter is 0.15 inch wide, 14.4 pixels. The raised accent has no place of its own.
    let t = named(&root, "text")[0];
    let xs = numbers(attr(t, "x"));
    assert_eq!(xs.len(), WORDS.chars().count());
    assert!(xs.windows(2).all(|w| close(w[1] - w[0], 14.4)), "{xs:?}");
    let ys = numbers(attr(t, "y"));
    assert_eq!(ys.len(), WORDS.chars().count(), "a y for each character: {ys:?}");
    assert!(ys.iter().all(|y| close(*y, ys[0])), "one baseline: {ys:?}");
}

#[test]
fn a_built_letter_is_text_in_a_made_up_bold_or_slant() {
    for (style, weight, slant) in [(1, Some("700"), None), (2, None, Some("italic")), (3, Some("700"), Some("italic"))] {
        let (out, root) = export_with(&mut renderer(), &one_page(vec![words(WORDS, style)]), &SvgOptions::default());
        assert_eq!(pieces(&root), [text(WORDS)], "style {style}: {:?}", out.skipped);
        let t = named(&root, "text")[0];
        assert_eq!((t.attr("font-weight"), t.attr("font-style")), (weight, slant), "style {style}");
    }
}

#[test]
fn a_built_letter_is_written_as_it_is_drawn_after_case_and_small_capitals() {
    for (cell, value) in [("Case", "1"), ("Style", "8")] {
        let sb = words("\u{11D}is", 0).row_cell("Character", None, RowKey::Ix(0), cell, value);
        let (out, root) = export_with(&mut renderer(), &one_page(vec![sb]), &SvgOptions::default());
        assert_eq!(pieces(&root), [text("\u{11C}IS")], "{cell}: {:?}", out.skipped);
    }
}

#[test]
fn a_letter_typed_as_a_base_and_a_mark_keeps_both_characters_and_an_x_for_each() {
    // SVG counts the x values by characters, and a viewer that draws two of them as one letter skips the second's (SVG 2, 11.2.2 and 11.5).
    let (out, root) = export_with(&mut renderer(), &one_page(vec![words("G\u{302}is", 0)]), &SvgOptions::default());
    assert_eq!(pieces(&root), [text("G\u{302}is")], "{:?}", out.skipped);
    let xs = numbers(attr(named(&root, "text")[0], "x"));
    assert_eq!(xs.len(), 4, "{xs:?}");
    assert!(close(xs[2] - xs[0], 14.4) && close(xs[3] - xs[2], 14.4), "the letters after it keep their places: {xs:?}");
}

#[test]
fn a_ligature_is_text_with_all_its_letters() {
    let (out, root) = export_with(&mut renderer(), &one_page(vec![words("office", 0)]), &SvgOptions::default());
    assert_eq!(pieces(&root), [text("office")], "{:?}", out.skipped);
    assert_eq!(out.count(SkipKind::TextAsOutlines), 0, "{:?}", out.skipped);
    // 14.4 pixels a letter, and 25.92 for the ligature, which its two letters share.
    let xs = numbers(attr(named(&root, "text")[0], "x"));
    let steps: Vec<f64> = xs.windows(2).map(|w| w[1] - w[0]).collect();
    let expected = [14.4, 14.4, 12.96, 12.96, 14.4];
    assert!(steps.len() == 5 && steps.iter().zip(expected).all(|(s, e)| close(*s, e)), "{steps:?}");
}

#[test]
fn an_arabic_word_between_latin_words_is_outlines_by_itself() {
    let sb = styled(2, 2.5, "one \u{633}\u{644}\u{627}\u{645} two", "DejaVu Sans", 0);
    let (out, root) = export(&one_page(vec![sb]), &SvgOptions::default());
    assert_eq!(pieces(&root), [text("one "), None, text(" two")], "{:?}", out.skipped);
    assert_eq!(out.count(SkipKind::TextAsOutlines), 1, "{:?}", out.skipped);
}

#[test]
fn a_letter_no_face_draws_is_the_only_outline_of_its_sentence() {
    let (out, root) = export_with(&mut renderer(), &one_page(vec![words("Ask \u{D55C} now", 0)]), &SvgOptions::default());
    assert_eq!(pieces(&root), [text("Ask "), None, text(" now")], "{:?}", out.skipped);
    assert_eq!(out.count(SkipKind::TextAsOutlines), 1, "{:?}", out.skipped);
}

#[test]
fn a_run_of_ordinary_letters_is_one_text_element_of_these_bytes() {
    let hello = "<text transform=\"matrix(1 0 0 1 48 144)\" font-family=\"&apos;Plain Sans&apos;, sans-serif\" font-size=\"28.8\" fill=\"#00aa00\" \
                 x=\"108 122.4 136.8 151.2 165.6\" y=\"-39.36 -39.36 -39.36 -39.36 -39.36\" xml:space=\"preserve\">Hello</text>\n";
    let both = "<text transform=\"matrix(1 0 0 1 48 144)\" font-family=\"&apos;Plain Sans&apos;, sans-serif\" font-size=\"28.8\" font-weight=\"700\" \
                font-style=\"italic\" fill=\"#00aa00\" x=\"72 86.4 100.8 115.2 129.6 144 158.4 172.8 187.2 201.6\" \
                y=\"-39.36 -39.36 -39.36 -39.36 -39.36 -39.36 -39.36 -39.36 -39.36 -39.36\" xml:space=\"preserve\">Both words</text>\n";
    for (letters, style, expected) in [("Hello", 0, hello), ("Both words", 3, both)] {
        let (out, _) = export_with(&mut renderer(), &one_page(vec![words(letters, style)]), &SvgOptions::default());
        let written = String::from_utf8(out.bytes).expect("UTF-8");
        assert_eq!(written.matches(expected).count(), 1, "{letters}: {written}");
        assert_eq!(written.matches("<text").count(), 1, "{letters}: one element");
    }
}

/// The hyphen of a line cut at a soft hyphen is a character of its `<text>` where it is drawn, and U+00AD is never written. A letter is 0.15 inch wide.
#[test]
fn a_soft_hyphen_is_a_hyphen_in_the_file_where_its_line_shows_one() {
    for (letters, width, lines) in [
        ("aaaa\u{AD}bb", "0.8", ["aaaa-", "bb"]),
        ("aaaa\u{AD}bb", "0.65", ["aaaa", "bb"]),
        ("aaaa\u{AD}bb", "0.5", ["aaa", "abb"]),
        ("aaaa\u{AD} bb", "0.8", ["aaaa", "bb"]),
    ] {
        let shape = words(letters, 0).cell("TxtWidth", width).cell("LeftMargin", "0").cell("RightMargin", "0");
        let (out, root) = export_with(&mut renderer(), &one_page(vec![shape]), &SvgOptions::default());
        assert_eq!(pieces(&root), lines.map(text), "{letters:?} in {width}: {:?}", out.skipped);
    }
}
