//! The words of the readers and writers of files are rows of the list: what a person is told when a file is not taken, or a part of a drawing is not written.

use std::path::Path;

use xtask::code::i18n::reasons::{REASON, Reasons};

#[test]
fn the_words_of_the_readers_are_listed() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("xtask sits in the workspace");
    let reasons = Reasons::read(root).unwrap();
    assert_eq!(reasons.problems, Vec::<String>::new());
    for english in [
        "this legacy XML drawing cannot be read: {why}",
        "this is not a legacy XML drawing: its root is not the one the format has",
        "the shapes are cut short: there is less than they say",
        "The SVG drawing holds nothing to draw.",
        "the file holds more than {most} shapes",
        "a document cannot hold more than {max} masters",
        "the drawing is signed and was changed, so the signature no longer matches it",
        "This file is not a diagram file that DiaCraft reads.",
        "the EMF picture would pass {cap} bytes",
        "this graph cannot be read ({class}): {words}",
    ] {
        assert!(reasons.rows.contains_key(&(REASON.to_owned(), english.to_owned())), "no row for `{english}`");
    }
}
