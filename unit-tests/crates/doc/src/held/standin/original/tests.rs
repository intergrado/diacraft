use super::super::tests::media;
use super::*;

#[test]
fn a_webp_is_a_riff_of_the_webp_form() {
    assert!(is_webp(b"RIFF\x16\0\0\0WEBPVP8X"));
    for none in [&b""[..], b"RIFF", b"RIFF\0\0\0\0WAVE", b"riff\0\0\0\0WEBP", b"RIFF\0\0\0\0WEB"] {
        assert!(!is_webp(none), "{none:?}");
    }
}

#[test]
fn an_svg_is_a_root_element_svg_in_svgs_namespace_or_in_none() {
    let svg = [
        r#"<svg xmlns="http://www.w3.org/2000/svg"/>"#,
        r#"<svg xmlns="">"#,
        "<svg></svg>",
        "<svg\n width='1'/>",
        "\u{feff}<?xml version=\"1.0\"?>\n<!-- a > b --><!DOCTYPE svg PUBLIC \"-//W3C//DTD SVG 1.1//EN\" \"x.dtd\">\n<svg xmlns=\"http://www.w3.org/2000/svg\">",
        "<!DOCTYPE svg [<!ENTITY a \"b\">]><svg>",
        r#"<s:svg xmlns:s="http://www.w3.org/2000/svg">"#,
        r#"<svg a="b>c" xmlns="http://www.w3.org/2000/svg">"#,
    ];
    for text in svg {
        assert!(is_svg(text.as_bytes()), "{text}");
    }
    let other = [
        "",
        "svg",
        "<svg",
        "<svgx>",
        "<picture>",
        "<html><svg/></html>",
        r#"<svg xmlns="urn:other"/>"#,
        r#"<x:svg/>"#,
        r#"<x:svg xmlns:x="urn:other"/>"#,
        "<!-- <svg> -->",
        "<svg a=b>",
    ];
    for text in other {
        assert!(!is_svg(text.as_bytes()), "{text}");
    }
    // UTF-16 with its byte order mark, and a head cut inside a character.
    let utf16: Vec<u8> = [0xFF, 0xFE].into_iter().chain("<svg/>".encode_utf16().flat_map(u16::to_le_bytes)).collect();
    assert!(is_svg(&utf16));
    let mut long = b"<svg/>".to_vec();
    long.extend_from_slice("é".repeat(ROOT_HEAD_BYTES).as_bytes());
    assert!(is_svg(&long));
    // Many declarations before the root are passed in one walk.
    let mut many = b"<!a>".repeat(ROOT_HEAD_BYTES / 8);
    many.extend_from_slice(b"<svg/>");
    assert!(is_svg(&many));
    // What stands before the root is looked through only within the head.
    let mut late = vec![b' '; ROOT_HEAD_BYTES];
    late.extend_from_slice(b"<svg/>");
    assert!(!is_svg(&late));
}

#[test]
fn a_claimed_type_makes_an_svg_of_xml_text_and_nothing_else() {
    let kind = |t: &str, b: &[u8]| Original::of_media(&media(t, b));
    assert_eq!(kind("image/svg+xml", b"<picture/>"), Some(Original::Svg));
    assert_eq!(kind("IMAGE/SVG+XML; charset=utf-8", b"  <a/>"), Some(Original::Svg));
    assert_eq!(kind("image/svg+xml", b"nothing"), None);
    assert_eq!(kind("image/png", b"<picture/>"), None);
    assert_eq!(kind("image/svg+xml", &[0x89, b'P', b'N', b'G']), None);
    assert_eq!(kind("image/png", b"RIFF\0\0\0\0WEBP"), Some(Original::Webp));
}

#[test]
fn a_tiff_is_told_by_its_bytes() {
    for tiff in [&b"II*\0\x08\0\0\0"[..], b"MM\0*\0\0\0\x08"] {
        assert_eq!(Original::of_bytes(tiff), Some(Original::Tiff), "{tiff:?}");
    }
    for none in [&b"II*"[..], b"II+\0", b"MM*\0", b"II\0*"] {
        assert_eq!(Original::of_bytes(none), None, "{none:?}");
    }
    assert_eq!(Original::of_media(&media("image/tiff", b"nothing")), None, "a claimed type alone makes no TIFF");
    assert_eq!((Original::Tiff.media_type(), Original::Tiff.extension()), ("image/tiff", "tif"));
}

/// A VSDX file shows a PNG for an SVG, a WebP and a picture that nothing here draws, and holds every other picture as it is.
#[test]
fn a_vsdx_file_shows_a_png_for_what_it_does_not_hold() {
    let kind = |bytes: &[u8]| Original::for_vsdx(&media("", bytes));
    let emf = [&[1, 0, 0, 0][..], &[0; 36], b" EMF"].concat();
    let held = [&b"\x89PNG"[..], &[0xFF, 0xD8, 0xFF], b"GIF89a", b"BM", b"II*\0", &emf, &[0xD7, 0xCD, 0xC6, 0x9A], &[1, 0, 9, 0]];
    for bytes in held {
        assert_eq!(kind(bytes), None, "{bytes:?}");
    }
    assert_eq!((kind(b"<svg/>"), kind(b"RIFF\0\0\0\0WEBP")), (Some(Original::Svg), Some(Original::Webp)));
    for bytes in [&b"VCLMTF\x01\0"[..], b"%PDF-1.7", b"<picture/>", b""] {
        assert_eq!(kind(bytes), Some(Original::Undrawn), "{bytes:?}");
        assert_eq!(Original::of_bytes(bytes), None, "the page is told of none");
    }
    assert_eq!((Original::Undrawn.media_type(), Original::Undrawn.extension()), ("application/octet-stream", "bin"));
}

/// An SVG that names its namespace by an entity of its own document type is told as SVG, so that it reaches the reader that says why it is refused.
#[test]
fn a_root_whose_namespace_is_an_entity_of_the_document_type_is_an_svg() {
    let declared = "<!DOCTYPE svg [\n<!ENTITY ns_svg \"http://www.w3.org/2000/svg\">\n]>\n<svg xmlns=\"&ns_svg;\"/>";
    assert!(is_svg(declared.as_bytes()));
    assert!(!is_svg(b"<svg xmlns=\"&ns_svg;\"/>"), "no document type declares it");
    assert!(!is_svg(b"<!DOCTYPE svg [<!ENTITY a \"b\">]><svg xmlns=\"urn:other\"/>"));
    assert!(is_svg(b"<!DOCTYPE svg [ ] ><svg/>"));
}
