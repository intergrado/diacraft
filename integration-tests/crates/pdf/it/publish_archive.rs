//! A published archive file (PDF/A-2): the level it says it is, what a drawing may hold and still pass the writer's own check of the format, and what the file states of itself.

use std::sync::Arc;

use craft_pdf::syntax::object::DateTime;
use diacraft_doc::{Document, RowKey};
use diacraft_fonts::FontDb;
use diacraft_fonts::synth::SynthFont;
use diacraft_pdf::{ArchiveLevel, LinkTo, Links, PublishOptions, Published, TextMode, publish};
use diacraft_render::Renderer;
use diacraft_testkit::build::ShapeBuilder;

use crate::built_letters;
use crate::catalog::Catalog;
use crate::pdf::{foreign, picture, styled};
use crate::publish::{element, open, options, publishes, three_pages, whole, xmp};
use crate::readback::{Seen, read, read_page};
use crate::support::{one_page, rect};

fn archive(tags: bool) -> PublishOptions {
    PublishOptions { archive: true, tags, language: Some("en-US".to_owned()), ..options() }
}

/// What the XMP holds in `name`; `None` when it has no such element.
fn stated(bytes: &[u8], name: &str) -> Option<String> {
    let packet = xmp(bytes);
    element(&packet, name).map(|held| held.trim_start_matches(&format!("<{name}>")).to_owned())
}

/// The part and the level of PDF/A that the file says it is.
fn level(out: &Published) -> (Option<String>, Option<String>) {
    (stated(&out.bytes, "pdfaid:part"), stated(&out.bytes, "pdfaid:conformance"))
}

fn is_level(out: &Published, letter: &str) {
    assert_eq!(level(out), (Some("2".to_owned()), Some(letter.to_owned())));
}

#[test]
fn an_archive_with_tags_and_a_language_is_level_a_and_any_other_is_level_b() {
    let doc = three_pages();
    let pages = whole(&doc, &[1, 2, 3]);
    let with = publishes(&doc, &pages, &archive(true));
    is_level(&with, "A");
    assert_eq!(with.archive, Some(ArchiveLevel::Accessible));
    let without = publishes(&doc, &pages, &archive(false));
    is_level(&without, "B");
    assert_eq!(without.archive, Some(ArchiveLevel::Basic));
    assert!(!Catalog::open(&without.bytes).is_tagged());
    // With no language stated: level B, said so, and the tags are kept.
    let unknown = publishes(&doc, &pages, &PublishOptions { language: None, ..archive(true) });
    is_level(&unknown, "B");
    assert_eq!(unknown.archive, Some(ArchiveLevel::Basic));
    assert_eq!(Catalog::open(&unknown.bytes).structure().named("Part").len(), 3);
    assert_eq!(Catalog::open(&unknown.bytes).language(), None);
    let standard = publishes(&doc, &pages, &options());
    assert_eq!((level(&standard), standard.archive), ((None, None), None));
}

/// A picture of 2 by 2 pixels, half of them half see-through.
fn see_through_png() -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, 2, 2);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let pixels = [[255, 0, 0, 255], [255, 0, 0, 128], [0, 0, 255, 128], [0, 0, 255, 255]].concat();
    encoder.write_header().expect("a header").write_image_data(&pixels).expect("pixels");
    out
}

fn gradient(shape: ShapeBuilder, clear: &str) -> ShapeBuilder {
    let stops = [("#FF0000", "0", "0"), ("#0000FF", clear, "1")];
    let shape = shape.cell("FillGradientEnabled", "1").cell("FillGradientDir", "0").cell("FillGradientAngle", "0");
    stops.iter().zip(0..).fold(shape, |shape, ((colour, clear, at), row)| {
        let cells = [("GradientStopColor", colour), ("GradientStopColorTrans", clear), ("GradientStopPosition", at)];
        cells.iter().fold(shape, |shape, (cell, value)| shape.row_cell("FillGradient", None, RowKey::Ix(row), cell, value))
    })
}

/// The drawings an archive's check could stumble over, by name.
fn drawings() -> Vec<(&'static str, Document)> {
    let square = || rect(1, 1.0, 1.0, 1.0, 1.0).cell("FillForegnd", "#FF0000");
    let shadow = |blur: &str| {
        square()
            .cell("ShdwPattern", "1")
            .cell("ShapeShdwType", "1")
            .cell("ShapeShdwOffsetX", "0.1")
            .cell("ShapeShdwOffsetY", "-0.1")
            .cell("ShdwForegnd", "#808080")
            .cell("ShapeShdwBlur", blur)
    };
    let reflected = square().cell("ReflectionSize", "0.5").cell("ReflectionTrans", "0.5").cell("ReflectionDist", "0").cell("ReflectionBlur", "0.05");
    let faded = square().text("faded").row_cell("Character", None, RowKey::Ix(0), "ColorTrans", "0.5");
    vec![
        ("a see-through shape", one_page(vec![square().cell("FillForegndTrans", "0.5").cell("LineColorTrans", "0.5")])),
        ("a gradient", one_page(vec![gradient(square(), "0")])),
        ("a gradient that fades", one_page(vec![gradient(square(), "1")])),
        ("a picture with alpha", one_page(vec![picture(foreign("image/png", see_through_png()))])),
        ("a shadow", one_page(vec![shadow("0")])),
        ("a blurred shadow", one_page(vec![shadow("0.05")])),
        ("a reflection", one_page(vec![reflected])),
        ("see-through words", one_page(vec![faded])),
        ("letters no face has", one_page(vec![square().text("Go \u{D55C}\u{AE00}")])),
        ("letters of a bundled Han face", one_page(vec![square().text("Go \u{4E2D}\u{6587}")])),
        ("signs that are no letters", one_page(vec![square().text("a\u{0}b\u{1}c\u{B}d\u{FFFE}e\u{200B}f \u{202E}g\u{202C} \u{1F600} \u{10FFFF}")])),
        ("a page with nothing on it", one_page(Vec::new())),
    ]
}

/// The file has no script and starts no program.
fn does_nothing(bytes: &[u8]) {
    let text = String::from_utf8_lossy(bytes);
    for word in ["/JavaScript", "/Launch", "/EmbeddedFile", "/OpenAction"] {
        assert!(!text.contains(word), "{word}");
    }
    assert!(!text.contains("/Interpolate true"), "a reader is not asked to smooth a picture");
}

#[test]
fn whatever_a_drawing_holds_passes_the_archives_check_at_both_levels() {
    for (name, doc) in drawings() {
        for (tags, letter) in [(true, "A"), (false, "B")] {
            for smallest in [false, true] {
                let options = PublishOptions { smallest, ..archive(tags) };
                let out =
                    publish(&mut Renderer::new(), &doc, &whole(&doc, &[1]), &options).unwrap_or_else(|why| panic!("{name}, level {letter}: {why}"));
                is_level(&out, letter);
                does_nothing(&out.bytes);
                assert_eq!(open(&out.bytes).pages().len(), 1, "{name}");
            }
        }
    }
}

/// Publishes page 1 of `doc` as an archive of level A with `renderer`.
fn accessible(renderer: &mut Renderer, doc: &Document) -> (Seen, String) {
    let out = publish(renderer, doc, &whole(doc, &[1]), &archive(true)).expect("publishes");
    is_level(&out, "A");
    (read(&out.bytes), Catalog::open(&out.bytes).structure().named("Part")[0].told())
}

#[test]
fn a_built_letter_is_text_in_an_accessible_archive() {
    let doc = one_page(vec![built_letters::words(built_letters::WORDS, 0)]);
    let (seen, part) = accessible(&mut built_letters::renderer(), &doc);
    assert_eq!(seen.taken, built_letters::WORDS);
    assert_eq!(part, "Part(Page-1)[P]");
}

#[test]
fn a_sign_that_means_nothing_without_its_font_is_an_outline_and_the_paragraph_says_the_words() {
    let mut db = FontDb::bundled();
    assert_eq!(db.add_font_data(SynthFont::new("Sign Sans").ascii(500).chars("\u{E010}", 500).build()).added, 1);
    let doc = one_page(vec![styled(1, 1.0, "On \u{E010}", "Sign Sans", 0)]);
    let mut renderer = Renderer::with_fonts(db);
    let (seen, part) = accessible(&mut renderer, &doc);
    assert!(!seen.text().contains('\u{E010}') && seen.text().starts_with("On"), "{:?}", seen.text());
    assert_eq!(part, "Part(Page-1)[P(On \u{E010})]");
    // A basic archive may hold it as text.
    let basic = publish(&mut renderer, &doc, &whole(&doc, &[1]), &archive(false)).expect("publishes");
    assert_eq!(read(&basic.bytes).text(), "On \u{E010}");
}

#[test]
fn a_face_that_may_not_be_put_in_a_file_is_outlines_in_an_archive() {
    let mut font = SynthFont::new("Licensed Sans").ascii(500);
    font.fs_type = 2;
    let mut db = FontDb::bundled();
    assert_eq!(db.add_font_data(font.build()).added, 1);
    let doc = one_page(vec![styled(1, 1.0, "Hello", "Licensed Sans", 0)]);
    let (seen, part) = accessible(&mut Renderer::with_fonts(db), &doc);
    assert!(seen.glyphs.is_empty(), "{:?}", seen.glyphs);
    assert_eq!(part, "Part(Page-1)[P(Hello)]");
}

#[test]
fn links_and_outlined_letters_pass_the_check_too() {
    let doc = three_pages();
    let links = Links::from([((1, 1), LinkTo::Page(3)), ((1, 2), LinkTo::Address("https://example.com".to_owned()))]);
    for tags in [true, false] {
        for text in [TextMode::AsText, TextMode::AsOutlines] {
            let out = publishes(&doc, &whole(&doc, &[1, 2, 3]), &PublishOptions { links: links.clone(), text, ..archive(tags) });
            assert_eq!(out.links_written, 2);
            does_nothing(&out.bytes);
        }
    }
}

/// The drawing of three pages with a title of its own, made on one day and saved on another.
fn dated() -> Document {
    let mut doc = three_pages();
    doc.title = Arc::from("Plant 7");
    let props = Arc::make_mut(&mut doc.props);
    (props.created, props.modified) = (Some(Arc::from("2031-03-07T20:05:09Z")), Some(Arc::from("2031-04-01T06:00:00Z")));
    doc
}

#[test]
fn an_archive_states_its_title_and_its_dates_whatever_the_properties_say() {
    let doc = dated();
    let out = publishes(&doc, &whole(&doc, &[1]), &archive(false));
    let pdf = open(&out.bytes);
    let information = pdf.metadata();
    assert_eq!(information.title.as_deref(), Some(&b"Plant 7"[..]));
    let day = |date: Option<DateTime>| date.map(|date| (date.year, date.month, date.day, date.hour));
    assert_eq!(day(information.creation_date), Some((2031, 3, 7, 20)));
    assert_eq!(day(information.modification_date), Some((2031, 4, 1, 6)));
    assert!(information.subject.is_none() && information.author.is_none(), "nothing else is told");
    let untitled = three_pages();
    let out = publishes(&untitled, &whole(&untitled, &[1]), &archive(false));
    assert_eq!(open(&out.bytes).metadata().title.as_deref(), Some(&b"Drawing1"[..]), "the name in the contents list");
    assert!(open(&out.bytes).metadata().creation_date.is_some(), "the day it is published");
}

#[test]
fn the_same_dated_drawing_gives_the_same_archive() {
    let doc = dated();
    let options = PublishOptions { compress: true, ..archive(true) };
    let twice = [(); 2].map(|()| publishes(&doc, &whole(&doc, &[1, 2, 3]), &options).bytes);
    assert!(twice[0] == twice[1]);
    assert_eq!(read_page(&twice[0], 2).text(), "three");
}
