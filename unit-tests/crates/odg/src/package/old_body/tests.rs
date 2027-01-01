use diacraft_container::Work;
use diacraft_container::limits::XmlLimits;

use super::{as_written, renamed};

const OFFICE: &str = "urn:oasis:names:tc:opendocument:xmlns:office:1.0";

fn of(body: &str) -> Option<String> {
    let xml = format!("<o:document-content xmlns:o=\"{OFFICE}\">{body}</o:document-content>");
    renamed(xml.as_bytes(), &XmlLimits::default(), &mut Work::default()).map(|bytes| String::from_utf8(bytes).unwrap())
}

#[test]
fn both_tags_are_renamed_under_the_prefix_they_have() {
    let made = of("<o:body><o:graphics a=\"1\"><o:x/></o:graphics></o:body>").unwrap();
    assert!(made.contains("<o:body><o:drawing a=\"1\"><o:x/></o:drawing></o:body>"), "{made}");
    let empty = of("<o:body><o:graphics/><o:graphics ></o:graphics ></o:body>").unwrap();
    assert!(empty.contains("<o:body><o:drawing/><o:drawing ></o:drawing ></o:body>"), "{empty}");
}

#[test]
fn a_default_namespace_and_a_prefix_bound_on_the_element_count() {
    let office = format!("<body xmlns=\"{OFFICE}\"><graphics></graphics></body>");
    assert!(of(&office).unwrap().contains("<drawing></drawing>"));
    let own = format!("<o:body><q:graphics xmlns:q=\"{OFFICE}\"></q:graphics></o:body>");
    assert!(of(&own).unwrap().contains(&format!("<q:drawing xmlns:q=\"{OFFICE}\"></q:drawing>")));
}

#[test]
fn only_the_child_of_the_office_body_is_renamed() {
    for body in [
        "<o:body><o:drawing><o:graphics/></o:drawing></o:body>",
        "<o:graphics/>",
        "<o:other><o:graphics/></o:other>",
        "<x:body xmlns:x=\"urn:x\"><o:graphics/></x:body>",
        "<o:body><x:graphics xmlns:x=\"urn:x\"/></o:body>",
        "<o:body><o:graphic/><o:drawing/></o:body>",
    ] {
        assert_eq!(of(body), None, "{body}");
    }
}

#[test]
fn a_declaration_ends_with_its_element() {
    // The prefix of the office is bound to another namespace on an element before the body, and then on the body itself.
    let made = of("<o:other xmlns:o=\"urn:x\"/><o:body><o:graphics/></o:body>").unwrap();
    assert!(made.contains("<o:drawing/>"), "{made}");
    assert_eq!(of("<o:body xmlns:o=\"urn:x\"><o:graphics/></o:body>"), None);
    // Many declarations in force, and many elements beside the body after them.
    let many: String = (0..200).map(|n| format!(" xmlns:p{n}=\"urn:{n}\"")).collect();
    let items = "<o:x xmlns:y=\"urn:y\"/>".repeat(2_000);
    let xml = format!("<o:document-content xmlns:o=\"{OFFICE}\"{many}>{items}<o:body>{items}<o:graphics/></o:body></o:document-content>");
    let made = renamed(xml.as_bytes(), &XmlLimits::default(), &mut Work::default()).unwrap();
    assert!(String::from_utf8(made).unwrap().contains("<o:drawing/></o:body>"));
}

#[test]
fn a_text_that_cannot_be_scanned_is_left_as_it_is() {
    assert_eq!(renamed(b"<o:body><o:graphics>", &XmlLimits::default(), &mut Work::default()), None);
}

#[test]
fn the_name_a_save_writes_keeps_the_prefix() {
    assert_eq!(as_written("office:graphics"), "office:drawing");
    assert_eq!(as_written("graphics"), "drawing");
    assert_eq!(as_written("office:drawing"), "office:drawing");
    assert_eq!(as_written("office:mygraphics"), "office:mygraphics");
}
