//! The kinds of picture a scene's files hold and what each opens as.
use super::{image, media, png, scene};
use diacraft_doc::ShapeType;
use diacraft_scenejson::{Limits, Read, read};

fn gif(width: u16, height: u16) -> Vec<u8> {
    [&b"GIF89a"[..], &width.to_le_bytes(), &height.to_le_bytes(), &[0, 0, 0, b';']].concat()
}

fn bmp(width: i32, height: i32) -> Vec<u8> {
    let mut v = b"BM".to_vec();
    v.extend([0; 12]);
    v.extend(40u32.to_le_bytes());
    v.extend(width.to_le_bytes());
    v.extend(height.to_le_bytes());
    v.extend([1, 0, 24, 0]);
    v
}

/// A WebP of the extended form, which names its canvas in its first chunk.
fn webp(width: u32, height: u32) -> Vec<u8> {
    let mut v = b"RIFF\x1a\0\0\0WEBPVP8X".to_vec();
    v.extend(10u32.to_le_bytes());
    v.extend([0; 4]);
    for side in [width, height] {
        v.extend_from_slice(&(side - 1).to_le_bytes()[..3]);
    }
    v
}

fn svg(size: &str) -> Vec<u8> {
    format!(r#"<svg xmlns="http://www.w3.org/2000/svg" {size}><rect width="4" height="4"/></svg>"#).into_bytes()
}

/// The picture of the four kinds the drawing takes without decoding them, a BMP among them.
fn all() -> [(&'static str, Vec<u8>); 4] {
    [("image/gif", gif(80, 60)), ("image/webp", webp(80, 60)), ("image/bmp", bmp(80, -60)), ("image/svg+xml", svg(r#"width="80" height="60""#))]
}

fn opened(bytes: &[u8], mime: &str) -> Read {
    read(&scene(&[image("a", "pic")], bytes, mime), &Limits::default()).unwrap()
}

#[test]
fn gif_webp_bmp_and_svg_are_taken_as_the_bytes_they_are() {
    for (mime, bytes) in all() {
        let r = opened(&bytes, mime);
        assert!(r.report.notes.is_empty(), "{mime}: {:?}", r.report.notes);
        let shape = r.doc.pages.get(0).unwrap().shapes.get(0).unwrap();
        assert_eq!(shape.kind, ShapeType::Foreign, "{mime}");
        let foreign = shape.foreign.as_ref().unwrap();
        assert_eq!(foreign.attr("ForeignType"), Some("Bitmap"), "{mime}");
        assert_eq!(foreign.attr("CompressionType"), (mime == "image/gif").then_some("GIF"), "{mime}");
        assert_eq!(media(&r, 0).bytes.as_ref(), bytes, "{mime}");
        assert_eq!(media(&r, 0).content_type.as_ref(), mime);
    }
}

/// A picture that is not what its type says, or whose header says no size, is a placeholder, counted.
#[test]
fn a_picture_that_is_not_what_it_says_is_a_placeholder() {
    let cases: [(&str, Vec<u8>); 7] = [
        ("image/gif", png()),
        ("image/webp", gif(4, 4)),
        ("image/bmp", gif(4, 4)),
        ("image/svg+xml", b"<p>no drawing</p>".to_vec()),
        ("image/gif", b"GIF89a".to_vec()),
        ("image/gif", gif(0, 4)),
        ("image/webp", b"RIFF\x1a\0\0\0WEBP".to_vec()),
    ];
    for (mime, bytes) in cases {
        let r = opened(&bytes, mime);
        let shape = r.doc.pages.get(0).unwrap().shapes.get(0).unwrap();
        assert!(shape.foreign.is_none(), "{mime} {bytes:?}");
        assert_eq!(r.report.notes["scenejson_image_unavailable"].count, 1, "{mime} {bytes:?}");
    }
}

/// The pixels a raster picture's header says are held to the limit, as a PNG's are; the size a drawing states is no number of pixels.
#[test]
fn a_raster_picture_is_held_to_the_pixel_limit_and_a_drawing_is_not() {
    for (mime, bytes) in [("image/gif", gif(65_535, 65_535)), ("image/webp", webp(16_384, 16_384)), ("image/bmp", bmp(100_000, 100_000))] {
        let refused = read(&scene(&[image("a", "pic")], &bytes, mime), &Limits::default()).unwrap_err();
        assert_eq!(refused.class, "scenejson_image_pixels", "{mime}");
    }
    let r = opened(&svg(r#"width="100000" height="100000""#), "image/svg+xml");
    assert_eq!(r.report.notes.len(), 0, "{:?}", r.report.notes);
}

#[test]
fn each_kind_is_held_to_the_limit_of_its_bytes() {
    let limits = Limits { max_image_bytes: 13, ..Limits::default() };
    for (mime, bytes) in all() {
        assert!(read(&scene(&[image("a", "pic")], &bytes, mime), &limits).is_err(), "{mime}");
    }
}
