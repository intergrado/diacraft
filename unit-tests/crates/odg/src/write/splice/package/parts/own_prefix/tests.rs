use std::borrow::Cow;

use super::declared;

/// The part with the declaration, as text.
fn with(part: &str) -> String {
    String::from_utf8(declared(Cow::Borrowed(part.as_bytes())).unwrap().into_owned()).unwrap()
}

#[test]
fn the_declaration_goes_to_the_end_of_the_root_s_attributes() {
    let ours = r#" xmlns:diacraft="urn:app.diacraft:extension""#;
    let head = "\u{FEFF}<?xml version=\"1.0\"?>\n<!-- <a> -->\n";
    for (before, after) in [
        ("<a", "><b diacraft:id='1'/></a>"),
        ("<a x='>' y=\"1\"", " ><b/></a>"),
        ("<a:b xmlns:a='urn:a'", "\n></a:b>"),
        ("<a diacraft:id='1'", "/>"),
        ("<a diacraft:id='1'", " />"),
    ] {
        for head in ["", head] {
            assert_eq!(with(&format!("{head}{before}{after}")), format!("{head}{before}{ours}{after}"));
        }
    }
}

/// A root that has the declaration, whatever it binds, is as it was, and so is a part that no splice is made in.
#[test]
fn a_part_that_has_the_declaration_or_cannot_be_spliced_is_as_it_was() {
    for part in [r#"<a xmlns:diacraft="urn:app.diacraft:extension"/>"#, "<a xmlns:diacraft='urn:example:other'><b/></a>", "", "no element"] {
        assert_eq!(with(part), part);
    }
    let wide: Vec<u8> = "<a/>".encode_utf16().flat_map(u16::to_le_bytes).collect();
    assert_eq!(declared(Cow::Borrowed(&wide)).unwrap(), wide);
}
