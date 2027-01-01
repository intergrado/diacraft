//! The document type of an SVG file: a bare one, or one with an empty subset, is read as the long form is. One that declares entities is refused in words
//! that say so.

use diacraft_svg::read::{Limits, ReadError, read};

const SHAPE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="96" height="96"><rect x="8" y="8" width="80" height="80"/></svg>"#;

#[test]
fn a_document_type_that_declares_nothing_is_read() {
    let long = r#"<!DOCTYPE svg PUBLIC "-//W3C//DTD SVG 1.1//EN" "http://www.w3.org/Graphics/SVG/1.1/DTD/svg11.dtd">"#;
    let expected = read(format!("{long}{SHAPE}").as_bytes(), &Limits::default()).unwrap();
    for doctype in ["<!DOCTYPE svg>", "<!DOCTYPE svg []>", "<!DOCTYPE svg [ ] >"] {
        let selection = read(format!("{doctype}\n{SHAPE}").as_bytes(), &Limits::default()).unwrap_or_else(|error| panic!("{doctype}: {error}"));
        assert_eq!(selection.size, expected.size, "{doctype}");
    }
}

#[test]
fn a_document_type_that_declares_entities_is_refused_in_words_that_say_so() {
    let text = "<!DOCTYPE svg [<!ENTITY ns_svg \"http://www.w3.org/2000/svg\">]><svg xmlns=\"&ns_svg;\"/>";
    let refused = read(text.as_bytes(), &Limits::default()).unwrap_err();
    assert_eq!((refused.class(), &refused), ("xml_entity_refused", &ReadError::Entities));
    assert!(refused.to_string().contains("declares entities"), "{refused}");
}
