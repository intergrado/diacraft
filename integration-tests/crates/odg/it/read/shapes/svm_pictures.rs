//! A StarView metafile as the picture of a frame: held by its first bytes, shown when it is the best of its frame,
//! with the test vectors of the page.

use diacraft_testkit_base::tsv;

use crate::read::shapes::shown_picture::{gif, packaged, png};
use crate::support::drawing::{Drawing, only};

const VECTORS: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../integration-tests/crates/metafile/it/svm/vectors.tsv"));

/// The bytes of the vector `name`.
fn vector(name: &str) -> Vec<u8> {
    let row = tsv::rows(VECTORS).into_iter().find(|row| row.get("name") == name).expect("a vector");
    bytes_of(row.get("bytes"))
}

fn bytes_of(hex: &str) -> Vec<u8> {
    (0..hex.len()).step_by(2).map(|at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap()).collect()
}

/// The frame of an object, whose replacement picture is `bytes`, as LibreOffice writes a chart or a formula.
fn object_of(element: &str, bytes: Vec<u8>) -> Drawing {
    let mut drawing = Drawing::a4().page(&format!(
        r#"<draw:frame svg:width="3cm" svg:height="2cm"><{element} xlink:href="./Object 1"/><draw:image xlink:href="ObjectReplacements/Object 1"/></draw:frame>"#
    ));
    drawing.files.push(("ObjectReplacements/Object 1".to_owned(), bytes));
    drawing
}

#[test]
fn every_vector_of_the_page_is_the_picture_of_an_object() {
    let rows = tsv::rows(VECTORS);
    assert!(rows.len() >= 26);
    for row in rows {
        let (name, bytes) = (row.get("name"), bytes_of(row.get("bytes")));
        for element in ["draw:object", "draw:object-ole"] {
            let (doc, report) = object_of(element, bytes.clone()).read();
            let foreign = only(&doc).foreign.as_deref().expect("foreign data");
            assert_eq!(foreign.picture.as_ref().expect("a picture").bytes.as_ref(), bytes.as_slice(), "{name}, {element}");
            assert_eq!(foreign.attr("ForeignType"), Some("EnhMetaFile"), "{name}, {element}");
            assert_eq!(report.kept("picture_format"), 0, "{name}, {element}");
        }
    }
}

#[test]
fn a_frame_shows_the_starview_picture_that_is_drawn_whole() {
    // V1 is drawn whole, and V26 has the old form, of which nothing is drawn.
    let (whole, old) = (vector("V1"), vector("V26"));
    let cases: [(&str, Vec<Vec<u8>>, usize); 5] = [
        ("a whole StarView picture alone", vec![whole.clone()], 0),
        ("a whole StarView picture before a PNG", vec![whole.clone(), png()], 0),
        ("a PNG before a whole StarView picture", vec![png(), whole.clone()], 0),
        ("the old form before a PNG", vec![old, png()], 1),
        ("a GIF before a whole StarView picture", vec![gif(), whole.clone()], 1),
    ];
    for (what, pictures, wanted) in cases {
        let (doc, _) = packaged(&pictures).read();
        let shape = only(&doc);
        let media = shape.foreign.as_ref().and_then(|f| f.picture.as_ref()).expect("a picture");
        assert_eq!(media.bytes.as_ref(), pictures[wanted].as_slice(), "{what}");
        let kind = if pictures[wanted] == png() { "Bitmap" } else { "EnhMetaFile" };
        assert_eq!(shape.foreign.as_ref().and_then(|f| f.attr("ForeignType")), Some(kind), "{what}");
    }
}
