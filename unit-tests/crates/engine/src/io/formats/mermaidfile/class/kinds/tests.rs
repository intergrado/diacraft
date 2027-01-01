use diacraft_mermaid::Class;

use super::Kind;

fn class(keywords: &[&str]) -> Class {
    Class { keywords: keywords.iter().map(|word| (*word).to_owned()).collect(), ..Class::default() }
}

#[test]
fn a_class_is_made_from_the_master_its_first_annotation_names() {
    let plain = Kind::of(&class(&[]));
    assert_eq!((plain.master, plain.written, plain.shown), ("uml-class.class", None, None));
    let service = Kind::of(&class(&["Service"]));
    assert_eq!((service.master, service.written.as_deref()), ("uml-class.class", Some("\u{ab}Service\u{bb}")));
    let abstract_one = Kind::of(&class(&["abstract"]));
    assert_eq!(abstract_one.master, "uml-class.class");
    assert!(abstract_one.shows_keyword_itself());
    for word in ["interface", "Interface"] {
        let interface = Kind::of(&class(&[word]));
        assert_eq!((interface.master, interface.written, interface.shown.as_deref()), ("uml-class.interface", None, Some("\u{ab}Interface\u{bb}")));
    }
    for word in ["enum", "enumeration", "Enumeration"] {
        let list = Kind::of(&class(&[word]));
        assert!(!list.shows_keyword_itself());
        assert_eq!((list.master, list.written), ("uml-class.enumeration", None));
    }
}

#[test]
fn several_annotations_are_all_in_the_keyword_line() {
    let both = Kind::of(&class(&["interface", "remote"]));
    assert_eq!((both.master, both.written.as_deref()), ("uml-class.interface", Some("\u{ab}interface, remote\u{bb}")));
    let two = Kind::of(&class(&["Service", "entity"]));
    assert_eq!((two.master, two.written.as_deref()), ("uml-class.class", Some("\u{ab}Service, entity\u{bb}")));
}

#[test]
fn a_lollipop_is_an_interface_with_the_masters_own_words() {
    let lollipop = Class { is_lollipop: true, ..class(&[]) };
    let kind = Kind::of(&lollipop);
    assert_eq!((kind.master, kind.written, kind.shown.as_deref()), ("uml-class.interface", None, Some("\u{ab}Interface\u{bb}")));
}
