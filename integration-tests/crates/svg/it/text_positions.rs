//! Where the letters of a `<text>` element stand: an x and a y for each of them, counted in code points, so that a program that moves the text
//! by writing the lists again finds a place for every letter. Pages are 4 by 4 inches, as in `svg.rs`.

use diacraft_doc::{RowKey, TextPart};
use diacraft_fonts::FontDb;
use diacraft_fonts::synth::SynthFont;
use diacraft_opc::xml::El;
use diacraft_render::{Renderer, SkipKind};
use diacraft_svg::SvgOptions;
use diacraft_svg::read::{Limits, read};
use diacraft_testkit::build::ShapeBuilder;

use crate::read_support::{num, row_num, text_of, top};
use crate::support::*;

fn defaults() -> SvgOptions {
    SvgOptions::default()
}

/// A block of letters 0.3 inch high, with no fill and no line, at paper x 0.5 to 3.5 and y 2.5 to 3.5.
fn block(id: u32) -> ShapeBuilder {
    rect(id, 0.5, 2.5, 3.0, 1.0).cell("FillPattern", "0").cell("LinePattern", "0").row_cell("Character", None, RowKey::Ix(0), "Size", "0.3")
}

/// Asserts that a `<text>` element has an x and a y for each of its characters, and returns the y values.
fn placed(t: &El) -> Vec<f64> {
    let text = t.text();
    let characters = text.chars().count();
    let (xs, ys) = (numbers(attr(t, "x")), numbers(attr(t, "y")));
    assert_eq!(xs.len(), characters, "an x for each character of {text:?}: {xs:?}");
    assert_eq!(ys.len(), characters, "a y for each character of {text:?}: {ys:?}");
    ys
}

#[test]
fn every_letter_of_a_text_element_has_a_y_as_it_has_an_x() {
    let two_colours = block(1)
        .text_parts(vec![TextPart::Cp(0), TextPart::Chars("Red ".into()), TextPart::Cp(1), TextPart::Chars("blue".into())])
        .row_cell("Character", None, RowKey::Ix(0), "Color", "#FF0000")
        .row_cell("Character", None, RowKey::Ix(1), "Size", "0.3")
        .row_cell("Character", None, RowKey::Ix(1), "Color", "#0000FF");
    let turned =
        block(1).text("Turn").cell("PinX", "2").cell("PinY", "2").cell("LocPinX", "1.5").cell("LocPinY", "0.5").cell("Angle", "1.0471975512");
    let wide = block(1).text("Wide").row_cell("Character", None, RowKey::Ix(0), "FontScale", "2");
    let pages = [
        ("one word", block(1).text("Hello")),
        ("two lines", block(1).text("Hello\nworld")),
        ("a turned shape", turned),
        ("a font scale of 2", wide),
        ("a tab and two spaces", block(1).text("a\tb  c")),
        ("two colours in one line", two_colours),
    ];
    for (what, shape) in pages {
        let (out, root) = export(&one_page(vec![shape]), &defaults());
        assert_eq!(out.count(SkipKind::TextAsOutlines), 0, "{what}: {:?}", out.skipped);
        let texts = named(&root, "text");
        assert!(!texts.is_empty(), "{what}: no <text>");
        for t in texts {
            let ys = placed(t);
            assert!(ys.windows(2).all(|w| (w[0] - w[1]).abs() < f64::EPSILON), "{what}: one baseline for the letters of an element: {ys:?}");
        }
    }
}

#[test]
fn raised_letters_are_an_element_of_their_own_with_a_y_each() {
    let shape = block(1)
        .text_parts(vec![TextPart::Cp(0), TextPart::Chars("x".into()), TextPart::Cp(1), TextPart::Chars("23".into())])
        .row_cell("Character", None, RowKey::Ix(1), "Size", "0.3")
        .row_cell("Character", None, RowKey::Ix(1), "Pos", "1");
    let (_, root) = export(&one_page(vec![shape]), &defaults());
    let texts = named(&root, "text");
    assert_eq!(texts.len(), 2);
    let (base, raised) = (texts[0], texts[1]);
    assert_eq!((base.text(), raised.text()), ("x".to_owned(), "23".to_owned()));
    // Both are placed by the same transform, so their y values are in the same frame.
    assert_eq!(attr(base, "transform"), attr(raised, "transform"));
    let (base_ys, raised_ys) = (placed(base), placed(raised));
    assert!((raised_ys[0] - raised_ys[1]).abs() < f64::EPSILON, "{raised_ys:?}");
    assert!(raised_ys[0] < base_ys[0], "y runs down, so a raised letter has the smaller y: {raised_ys:?} against {base_ys:?}");
}

#[test]
fn a_character_outside_the_basic_plane_takes_one_place_in_each_list() {
    let mut db = FontDb::bundled();
    let face = SynthFont::new("Smile Sans").ascii(500).chars("\u{1F600}", 1000);
    assert_eq!(db.add_font_data(face.build()).added, 1);
    let shape = block(1).text("a\u{1F600}b").row_cell("Character", None, RowKey::Ix(0), "Font", "Smile Sans");
    let (out, root) = export_with(&mut Renderer::with_fonts(db), &one_page(vec![shape]), &defaults());
    assert_eq!(out.count(SkipKind::TextAsOutlines), 0, "{:?}", out.skipped);
    let texts = named(&root, "text");
    assert_eq!(texts.len(), 1);
    assert_eq!(texts[0].text(), "a\u{1F600}b");
    assert_eq!(numbers(attr(texts[0], "x")).len(), 3);
    assert_eq!(placed(texts[0]).len(), 3);
}

/// `svg` with each `y` list of its `<text>` elements cut to its first number, which is what a file with one y for the whole run holds.
fn one_y_each(svg: &str) -> String {
    let mut out = String::with_capacity(svg.len());
    let mut rest = svg;
    while let Some(at) = rest.find(" y=\"") {
        let (head, tail) = rest.split_at(at + 4);
        out.push_str(head);
        let end = tail.find('"').unwrap_or(tail.len());
        out.push_str(tail[..end].split(' ').next().unwrap_or_default());
        rest = &tail[end..];
    }
    out.push_str(rest);
    out
}

#[test]
fn the_reader_puts_the_label_where_one_y_put_it() {
    let out = diacraft_svg::export_page(&mut Renderer::new(), &one_page(vec![block(1).text("Hello")]), 1, &defaults()).expect("exports");
    let written = String::from_utf8(out.bytes).expect("UTF-8");
    let cut = one_y_each(&written);
    let label = |svg: &str| {
        let selection = read(svg.as_bytes(), &Limits::default()).expect("reads");
        let shapes = top(&selection);
        // The paper, then the label.
        let shape = shapes.iter().copied().find(|s| !text_of(s).is_empty()).expect("a label");
        let cells = ["PinX", "PinY", "Width", "Height"].map(|c| num(&shape.sheet, c));
        (cells, row_num(&shape.sheet, "Character", 0, "Size"), text_of(shape))
    };
    let (before, after) = (label(&cut), label(&written));
    assert_eq!(after, before);
    assert_eq!(after.2, "Hello");
}
