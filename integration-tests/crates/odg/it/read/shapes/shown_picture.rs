//! Of the pictures one frame holds, the one the shape shows: the first that is shown whole, else the first that is shown at all. The metafiles are made
//! here record by record.

use diacraft_doc::{RawNode, Shape};
use diacraft_testkit_base::base64::base64;

use crate::package::flat::Flat;
use crate::support::drawing::{Drawing, only, shape};

/// One record of a Windows metafile: its size in words, its function and its parameters, padded to a word.
fn record(function: u16, params: &[u8]) -> Vec<u8> {
    let mut params = params.to_vec();
    if !params.len().is_multiple_of(2) {
        params.push(0);
    }
    let mut out = u32::try_from((6 + params.len()) / 2).unwrap().to_le_bytes().to_vec();
    out.extend(function.to_le_bytes());
    out.extend(params);
    out
}

fn words(values: &[i16]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

/// A metafile in memory: the header of nine words, `records` and the end record.
fn metafile(records: &[Vec<u8>]) -> Vec<u8> {
    let body: Vec<u8> = records.iter().flatten().copied().chain(record(0, &[])).collect();
    let mut out = words(&[1, 9, 0x0300]);
    out.extend(u32::try_from((18 + body.len()) / 2).unwrap().to_le_bytes());
    out.extend(words(&[8, 0, 0, 0]));
    out.extend(body);
    out
}

/// A window of 120 by 80 units and one line from corner to corner.
fn line() -> Vec<Vec<u8>> {
    vec![record(0x020B, &words(&[0, 0])), record(0x020C, &words(&[80, 120])), record(0x0325, &words(&[2, 0, 0, 100, 70]))]
}

/// A metafile that is drawn whole: the line.
pub(crate) fn whole() -> Vec<u8> {
    metafile(&line())
}

/// A metafile with two letters in a symbol font (character set 2) that no computer has: the line is drawn, the letters are not.
pub(crate) fn lettered() -> Vec<u8> {
    let mut font = words(&[-12, 0, 0, 0, 400]);
    font.extend([0, 0, 0, 2, 0, 0, 0, 0]);
    font.extend(b"Tessera Signs\0");
    let mut text = words(&[40, 10, 2, 0]);
    text.extend(b"AB");
    text.extend(words(&[9, 9]));
    let mut records = line();
    records.extend([record(0x02FB, &font), record(0x012D, &words(&[0])), record(0x0A32, &text)]);
    metafile(&records)
}

/// A metafile with a record that is not drawn: the line is, the rest is not known.
fn with_an_unknown_record() -> Vec<u8> {
    let mut records = line();
    records.push(record(0x0999, &words(&[1, 2])));
    metafile(&records)
}

/// Bytes that start as a metafile does and end before its header does: nothing comes of them.
fn cut_short() -> Vec<u8> {
    vec![0xD7, 0xCD, 0xC6, 0x9A, 0, 0, 0, 0]
}

pub(crate) fn png() -> Vec<u8> {
    vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 7]
}

pub(crate) fn gif() -> Vec<u8> {
    b"GIF89a\x01\x00\x01\x00".to_vec()
}

/// A small SVG with the given width, so two of them differ. It draws a rectangle: an SVG of nothing is not a picture that is drawn.
pub(crate) fn svg(width: u32) -> Vec<u8> {
    format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="1"><rect width="{width}" height="1"/></svg>"#).into_bytes()
}

/// An SVG with a filter, which DiaCraft does not draw.
pub(crate) fn filtered_svg() -> Vec<u8> {
    br#"<svg xmlns="http://www.w3.org/2000/svg" width="4" height="4"><filter id="f"><feGaussianBlur stdDeviation="1"/></filter><rect width="4" height="4" filter="url(#f)"/></svg>"#.to_vec()
}

/// An SVG whose document type declares an entity, which DiaCraft does not read.
pub(crate) fn entity_svg() -> Vec<u8> {
    br#"<?xml version="1.0"?><!DOCTYPE svg [<!ENTITY a "b">]><svg xmlns="http://www.w3.org/2000/svg" width="4" height="4"><rect width="4" height="4"/></svg>"#.to_vec()
}

/// An SVG that draws nothing.
fn empty_svg() -> Vec<u8> {
    br#"<svg xmlns="http://www.w3.org/2000/svg" width="4" height="4"/>"#.to_vec()
}

fn tiff() -> Vec<u8> {
    b"II*\0\x08\0\0\0".to_vec()
}

/// A drawing whose one frame holds `pictures` as entries of the package, in order.
pub(crate) fn packaged(pictures: &[Vec<u8>]) -> Drawing {
    let images: String = (0..pictures.len()).map(|n| format!(r#"<draw:image xlink:href="Pictures/p{n}"/>"#)).collect();
    let mut drawing = Drawing::a4().page(&format!(r#"<draw:frame svg:width="3cm" svg:height="2cm">{images}</draw:frame>"#));
    drawing.files.extend(pictures.iter().enumerate().map(|(n, bytes)| (format!("Pictures/p{n}"), bytes.clone())));
    drawing
}

/// The flat drawing whose one frame holds `pictures` inline, in order.
pub(crate) fn flat(pictures: &[Vec<u8>]) -> Flat {
    let images: String =
        pictures.iter().map(|bytes| format!("<draw:image><office:binary-data>{}</office:binary-data></draw:image>", base64(bytes))).collect();
    Flat::of(&Drawing::a4().page(&format!(r#"<draw:frame svg:width="3cm" svg:height="2cm">{images}</draw:frame>"#)))
}

fn shown(shape: &Shape) -> Vec<u8> {
    shape.foreign.as_ref().and_then(|f| f.picture.as_ref()).expect("a picture").bytes.to_vec()
}

/// The `draw:image` elements the shape keeps beside the one it shows.
fn kept_images(shape: &Shape) -> usize {
    let kept = shape.ext.get().map(|data| data.odf.kept.kept.iter());
    kept.into_iter().flatten().filter(|p| matches!(&p.node, RawNode::Element(e) if e.name.ends_with("image"))).count()
}

#[test]
fn of_a_metafile_with_a_symbol_font_and_a_png_the_png_is_shown() {
    let pictures = [lettered(), png()];
    for (doc, _) in [packaged(&pictures).read(), flat(&pictures).read()] {
        let shape = only(&doc);
        assert_eq!(shown(shape), png());
        assert_eq!(shape.foreign.as_ref().and_then(|f| f.attr("ForeignType")), Some("Bitmap"));
        assert_eq!(kept_images(shape), 1, "the metafile stays with the frame");
    }
}

#[test]
fn the_picture_that_is_shown_whole_is_taken_else_the_first_that_is_shown_at_all() {
    let cases: [(&str, Vec<Vec<u8>>, usize); 12] = [
        ("a whole metafile before a PNG", vec![whole(), png()], 0),
        ("a PNG before a whole metafile", vec![png(), whole()], 0),
        ("a PNG before a symbol font", vec![png(), lettered()], 0),
        ("an unknown record before a PNG", vec![with_an_unknown_record(), png()], 1),
        ("a cut short metafile before a PNG", vec![cut_short(), png()], 1),
        ("two metafiles drawn in part", vec![lettered(), with_an_unknown_record()], 0),
        ("in part before whole", vec![lettered(), whole(), png()], 1),
        ("a symbol font before a GIF", vec![lettered(), gif()], 0),
        ("a GIF before a symbol font", vec![gif(), lettered()], 1),
        ("a cut short metafile before a GIF", vec![cut_short(), gif()], 0),
        ("a TIFF before a symbol font", vec![tiff(), lettered()], 0),
        ("a GIF before a PNG", vec![gif(), png()], 1),
    ];
    for (what, pictures, wanted) in cases {
        for (how, (doc, _)) in [("package", packaged(&pictures).read()), ("flat", flat(&pictures).read())] {
            assert_eq!(shown(only(&doc)), pictures[wanted], "{what}, {how}");
        }
    }
}

#[test]
fn an_svg_is_shown_before_a_png_and_the_first_of_a_kind_stays() {
    let mut second_png = png();
    second_png.push(8);
    let cases: [(&str, Vec<Vec<u8>>, usize); 5] = [
        ("a PNG before an SVG", vec![png(), svg(1)], 1),
        ("an SVG before a PNG", vec![svg(1), png()], 0),
        ("a PNG before a PNG", vec![png(), second_png], 0),
        ("an SVG before an SVG", vec![svg(1), svg(2)], 0),
        ("a whole metafile before an SVG", vec![whole(), svg(1)], 0),
    ];
    for (what, pictures, wanted) in cases {
        for (how, (doc, _)) in [("package", packaged(&pictures).read()), ("flat", flat(&pictures).read())] {
            assert_eq!(shown(only(&doc)), pictures[wanted], "{what}, {how}");
        }
    }
}

#[test]
fn an_svg_that_is_not_drawn_gives_way_to_a_picture_that_is() {
    let cases: [(&str, Vec<Vec<u8>>, usize); 9] = [
        ("a PNG before an SVG with a filter", vec![png(), filtered_svg()], 0),
        ("a PNG before an SVG with an entity", vec![png(), entity_svg()], 0),
        ("a PNG before an SVG of nothing", vec![png(), empty_svg()], 0),
        ("an SVG with a filter alone", vec![filtered_svg()], 0),
        ("an SVG with a filter before a whole metafile", vec![filtered_svg(), whole()], 1),
        ("a whole metafile before an SVG with a filter", vec![whole(), filtered_svg()], 0),
        ("an SVG with a filter, a whole metafile and a PNG", vec![filtered_svg(), whole(), png()], 1),
        ("an SVG with a filter, a metafile drawn in part and a PNG", vec![filtered_svg(), lettered(), png()], 2),
        ("an SVG with a filter before an SVG that is drawn", vec![filtered_svg(), svg(1)], 1),
    ];
    for (what, pictures, wanted) in cases {
        for (how, (doc, _)) in [("package", packaged(&pictures).read()), ("flat", flat(&pictures).read())] {
            assert_eq!(shown(only(&doc)), pictures[wanted], "{what}, {how}");
        }
    }
}

/// The page shows the PNG that stands right after an SVG for it, so the SVG stays the shape's picture there.
#[test]
fn an_svg_that_is_not_drawn_stays_before_the_png_that_stands_for_it() {
    let mut second = png();
    second.push(8);
    for unread in [filtered_svg(), entity_svg()] {
        let cases = [
            ("the SVG and its PNG", vec![unread.clone(), png()], png()),
            ("a PNG, the SVG and its PNG", vec![png(), unread.clone(), second.clone()], second.clone()),
        ];
        for (what, pictures, stands) in cases {
            for (how, (doc, _)) in [("package", packaged(&pictures).read()), ("flat", flat(&pictures).read())] {
                let shape = only(&doc);
                assert_eq!(shown(shape), unread, "{what}, {how}");
                let media = shape.foreign.as_ref().and_then(|f| f.picture.as_ref()).expect("a picture");
                assert_eq!(doc.stand_ins.png(media).map(|png| png.bytes.to_vec()), Some(stands.clone()), "{what}, {how}: on the page");
            }
        }
    }
}

#[test]
fn the_picture_shown_is_told_by_its_media_type() {
    let (doc, _) = flat(&[png(), svg(1)]).read();
    let media = only(&doc).foreign.as_ref().and_then(|f| f.picture.as_ref()).expect("a picture");
    assert_eq!(&*media.content_type, "image/svg+xml");
    assert_eq!(shown(only(&doc)), svg(1));
    let (doc, _) = flat(&[svg(1), png()]).read();
    let media = only(&doc).foreign.as_ref().and_then(|f| f.picture.as_ref()).expect("a picture");
    assert_eq!(&*media.content_type, "image/svg+xml");
    assert_eq!(shown(only(&doc)), svg(1));
    let (doc, _) = flat(&[png()]).read();
    let media = only(&doc).foreign.as_ref().and_then(|f| f.picture.as_ref()).expect("a picture");
    assert_eq!(&*media.content_type, "image/png");
}

#[test]
fn a_metafile_that_many_frames_name_is_looked_at_once() {
    let frame = r#"<draw:frame svg:width="3cm" svg:height="2cm"><draw:image xlink:href="Pictures/a.wmf"/><draw:image xlink:href="Pictures/b.png"/></draw:frame>"#;
    let read = |frames: usize| {
        let mut drawing = Drawing::a4().page(&frame.repeat(frames));
        drawing.files.push(("Pictures/a.wmf".to_owned(), lettered()));
        drawing.files.push(("Pictures/b.png".to_owned(), png()));
        drawing.read()
    };
    let (one, report_one) = read(1);
    let (three, report_three) = read(3);
    assert_eq!(shown(shape(&three, 0, 2)), shown(only(&one)));
    assert_eq!(report_three.work.scanned_bytes, report_one.work.scanned_bytes);
}
