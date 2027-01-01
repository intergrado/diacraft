//! The paragraphs of a picture's `draw:image` that another program wrote are the words of the picture's shape, placed by the frame's style and as wide as they are.

use diacraft_doc::{Document, ShapeType, TextPart};
use diacraft_testkit_base::base64::base64;

use crate::package::flat::Flat;
use crate::read::shapes::shown_picture::{gif, png, svg};
use crate::support::drawing::{Drawing, cell, formula, num, only};

const STYLE: &str = r##"<style:style style:name="gr1" style:family="graphic"><style:graphic-properties draw:stroke="none" draw:fill="none" draw:textarea-horizontal-align="center" draw:textarea-vertical-align="bottom"/></style:style>"##;

/// A frame with `images` (the children of the frame) and the pictures at `Pictures/`.
fn framed(images: &str, pictures: &[(&str, Vec<u8>)]) -> Drawing {
    let frame =
        format!(r#"<draw:frame draw:name="x" draw:style-name="gr1" svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="3cm">{images}</draw:frame>"#);
    let mut drawing = Drawing::a4().auto(STYLE).page(&frame);
    drawing.files.extend(pictures.iter().map(|(name, bytes)| (format!("Pictures/{name}"), bytes.clone())));
    drawing
}

fn image(href: &str, inner: &str) -> String {
    format!(r#"<draw:image xlink:href="{href}">{inner}</draw:image>"#)
}

fn words(doc: &Document) -> Option<String> {
    let text = only(doc).text.as_deref()?;
    Some(text.parts.iter().filter_map(|part| if let TextPart::Chars(chars) = part { Some(chars.as_ref()) } else { None }).collect())
}

fn paragraph(words: Option<&str>) -> String {
    words.map(|w| format!("<text:p>{w}</text:p>")).unwrap_or_default()
}

fn package_of(first: (&[u8], Option<&str>), second: (&[u8], Option<&str>)) -> Drawing {
    let images = image("Pictures/a", &paragraph(first.1)) + &image("Pictures/b", &paragraph(second.1));
    framed(&images, &[("a", first.0.to_vec()), ("b", second.0.to_vec())])
}

fn flat_of(first: (&[u8], Option<&str>), second: (&[u8], Option<&str>)) -> Flat {
    let inline = |bytes: &[u8], words: Option<&str>| {
        format!("<draw:image><office:binary-data>{}</office:binary-data>{}</draw:image>", base64(bytes), paragraph(words))
    };
    let frame = format!(
        r#"<draw:frame draw:name="x" draw:style-name="gr1" svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="3cm">{}{}</draw:frame>"#,
        inline(first.0, first.1),
        inline(second.0, second.1)
    );
    Flat::of(&Drawing::a4().auto(STYLE).page(&frame))
}

fn shown(doc: &Document) -> &[u8] {
    only(doc).foreign.as_ref().and_then(|f| f.picture.as_ref()).expect("a picture").bytes.as_ref()
}

fn shown_type(doc: &Document) -> &str {
    only(doc).foreign.as_ref().and_then(|f| f.picture.as_ref()).expect("a picture").content_type.as_ref()
}

#[test]
fn words_on_a_picture_are_the_words_of_its_shape() {
    let drawing = framed(&image("Pictures/a", "<text:p>Left picture</text:p>"), &[("a", png())]);
    let (doc, report) = drawing.read();
    assert_eq!(words(&doc).as_deref(), Some("Left picture"));
    let shape = only(&doc);
    assert_eq!(shape.kind, ShapeType::Foreign);
    assert!(shape.foreign.as_ref().is_some_and(|f| f.picture.is_some()));
    assert_eq!(num(cell(shape, "VerticalAlign")), 2.0);
    assert_eq!(formula(cell(shape, "TxtWidth")), Some("TEXTWIDTH(TheText)"));
    assert_eq!(report.kept("picture_text"), 0);
}

#[test]
fn words_with_no_height_named_stand_at_the_top_of_the_picture() {
    let mut drawing = framed(&image("Pictures/a", "<text:p>Title</text:p>"), &[("a", png())]);
    drawing.auto = drawing.auto.replace(r#" draw:textarea-vertical-align="bottom""#, "");
    let (doc, _) = drawing.read();
    assert_eq!(num(cell(only(&doc), "VerticalAlign")), 0.0);
}

#[test]
fn an_image_with_an_empty_paragraph_has_no_words_and_no_block() {
    let (doc, _) = framed(&image("Pictures/a", "<text:p/>"), &[("a", png())]).read();
    assert_eq!(words(&doc), None);
    assert!(cell(only(&doc), "TxtWidth").is_none());
}

#[test]
fn of_two_images_the_words_of_the_one_shown_are_taken() {
    let images = image("Pictures/a", "<text:p>first</text:p>") + &image("Pictures/b", "<text:p>second</text:p>");
    let (doc, _) = framed(&images, &[("a", gif()), ("b", png())]).read();
    assert_eq!(words(&doc).as_deref(), Some("second"));
}

#[test]
fn of_a_png_and_an_svg_the_svg_is_shown_in_every_row_of_the_table() {
    let small_png = png();
    let small_svg = svg(1);
    let rows = [
        ("PNG with words, SVG", (small_png.clone(), Some("png words")), (small_svg.clone(), None), false),
        ("PNG, SVG with words", (small_png.clone(), None), (small_svg.clone(), Some("svg words")), false),
        ("SVG with words, PNG", (small_svg.clone(), Some("svg words")), (small_png.clone(), None), true),
        ("SVG, PNG with words", (small_svg.clone(), None), (small_png.clone(), Some("png words")), true),
        ("PNG with words, SVG with words", (small_png.clone(), Some("png words")), (small_svg.clone(), Some("svg words")), false),
    ];
    for (what, first, second, svg_first) in rows {
        let (doc, _) = package_of((&first.0, first.1), (&second.0, second.1)).read();
        assert_eq!(shown(&doc), if svg_first { first.0.as_slice() } else { second.0.as_slice() }, "{what}, package");
        let (doc, _) = flat_of((&first.0, first.1), (&second.0, second.1)).read();
        assert_eq!(shown(&doc), small_svg.as_slice(), "{what}, flat");
        assert_eq!(shown_type(&doc), "image/svg+xml", "{what}, flat media type");
    }
}

#[test]
fn the_words_are_the_shown_pictures_and_else_the_first_picture_with_words() {
    let small_png = png();
    let small_svg = svg(1);
    let rows = [
        ("PNG with words, SVG", (small_png.clone(), Some("png words")), (small_svg.clone(), None), "png words"),
        ("PNG, SVG with words", (small_png.clone(), None), (small_svg.clone(), Some("svg words")), "svg words"),
        ("SVG with words, PNG", (small_svg.clone(), Some("svg words")), (small_png.clone(), None), "svg words"),
        ("SVG, PNG with words", (small_svg.clone(), None), (small_png.clone(), Some("png words")), "png words"),
        ("PNG with words, SVG with words", (small_png.clone(), Some("png words")), (small_svg.clone(), Some("svg words")), "svg words"),
    ];
    for (what, first, second, wanted) in rows {
        let (doc, _) = package_of((&first.0, first.1), (&second.0, second.1)).read();
        assert_eq!(words(&doc).as_deref(), Some(wanted), "{what}, package");
        let (doc, _) = flat_of((&first.0, first.1), (&second.0, second.1)).read();
        assert_eq!(words(&doc).as_deref(), Some(wanted), "{what}, flat");
    }
}

#[test]
fn words_of_a_linked_picture_are_the_shapes_too() {
    let (doc, _) = framed(&image("https://example.org/a.png", "<text:p>Linked</text:p>"), &[]).read();
    assert_eq!(words(&doc).as_deref(), Some("Linked"));
}

#[test]
fn words_of_a_linked_picture_are_the_shapes_under_another_prefix_for_xlink() {
    let linked = r#"<draw:image xmlns:xl="http://www.w3.org/1999/xlink" xl:href="https://example.org/a.png"><text:p>Caption</text:p></draw:image>"#;
    let (doc, _) = framed(linked, &[]).read();
    assert_eq!(words(&doc).as_deref(), Some("Caption"));
}

#[test]
fn an_image_that_shows_nothing_keeps_its_words_as_markup() {
    let (doc, report) = framed("<draw:image><text:p>nowhere</text:p></draw:image>", &[]).read();
    assert_eq!(words(&doc), None);
    assert_eq!(report.kept("picture_text"), 1);
}

#[test]
fn the_words_of_the_picture_of_an_object_stay_in_its_markup() {
    let inner = format!(r#"<draw:object xlink:href="./Object 1"/>{}"#, image("Pictures/a", "<text:p>chart</text:p>"));
    let (doc, _) = framed(&inner, &[("a", png())]).read();
    assert_eq!(words(&doc), None);
    assert_eq!(only(&doc).kind, ShapeType::Foreign);
}
