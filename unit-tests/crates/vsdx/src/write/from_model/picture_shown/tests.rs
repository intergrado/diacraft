//! What `with_compression` gives a picture of each type, and what it leaves alone.

use diacraft_doc::RawAttrs;

use super::with_compression;

fn attrs(pairs: &[(&str, &str)]) -> RawAttrs {
    RawAttrs::from_pairs(pairs.iter().copied())
}

#[test]
fn a_tiff_without_a_word_is_given_tiff() {
    let out = with_compression(&attrs(&[("ForeignType", "Bitmap")]), "image/tiff");
    assert_eq!(out.get("ForeignType"), Some("Bitmap"));
    assert_eq!(out.get("CompressionType"), Some("TIFF"));
}

#[test]
fn a_tiff_that_has_a_word_keeps_it() {
    let given = attrs(&[("ForeignType", "Bitmap"), ("CompressionType", "JPEG")]);
    assert_eq!(with_compression(&given, "image/tiff"), given);
}

#[test]
fn a_tiff_that_is_no_bitmap_gets_no_word() {
    let given = attrs(&[("ForeignType", "EnhMetaFile")]);
    let out = with_compression(&given, "image/tiff");
    assert_eq!(out, given);
    assert_eq!(out.get("CompressionType"), None);
}

#[test]
fn a_bmp_is_given_no_word() {
    let given = attrs(&[("ForeignType", "Bitmap")]);
    let out = with_compression(&given, "image/bmp");
    assert_eq!(out, given);
    assert_eq!(out.get("CompressionType"), None);
}
