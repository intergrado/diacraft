use diacraft_container::xml::parse;

use super::*;
use crate::names::MODEL;

fn gathered(text: &str) -> (Arc<str>, bool) {
    let root = parse(text.as_bytes()).unwrap();
    let mut names = Names::default();
    names.enter(&root);
    let mut gathered = Gathered::new();
    gathered.push_text_of(&root, &mut names);
    let is_cut = gathered.is_cut;
    (gathered.finish(), is_cut)
}

fn says(text: &str) -> bool {
    let root = parse(text.as_bytes()).unwrap();
    let mut names = Names::default();
    names.enter(&root);
    says_something(&root, &mut names)
}

#[test]
fn text_is_what_stands_in_an_element_with_its_markup_left_out() {
    assert_eq!(gathered("<d>one <b>two</b><!-- no -->\n<![CDATA[<three>]]></d>"), ("one two\n<three>".into(), false));
    assert_eq!(gathered("<d/>"), ("".into(), false));
}

#[test]
fn a_text_is_cut_at_the_limit_by_its_characters() {
    for more in ["x", "é"] {
        let whole = more.repeat(MAX_TEXT_CHARS);
        assert_eq!(gathered(&format!("<d>{whole}</d>")), (whole.as_str().into(), false));
        assert_eq!(gathered(&format!("<d>{whole}<b/>y</d>")), (whole.as_str().into(), true));
        assert_eq!(gathered(&format!("<d>{whole}{whole}</d>")), (whole.as_str().into(), true));
    }
}

#[test]
fn white_space_says_nothing() {
    assert!(!says("<c> \n </c>") && !says("<c><b/></c>") && says("<c><b>x</b></c>") && says("<c><![CDATA[1]]></c>"));
}

#[test]
fn the_extension_element_of_the_model_is_no_text() {
    let plain =
        format!(r#"<d xmlns="{MODEL}">keep<extensionElements><acme:hint xmlns:acme="urn:example:acme">big</acme:hint></extensionElements>after</d>"#);
    assert_eq!(gathered(&plain), ("keepafter".into(), false));
    assert!(!says(&format!(r#"<d xmlns="{MODEL}"><extensionElements>big</extensionElements></d>"#)));
    let prefixed = r#"<d xmlns:b="http://www.omg.org/spec/BPMN/20100524/MODEL">keep<b:extensionElements>big</b:extensionElements>after</d>"#;
    assert_eq!(gathered(prefixed), ("keepafter".into(), false));
    assert!(!says(r#"<d xmlns:b="http://www.omg.org/spec/BPMN/20100524/MODEL"><b:extensionElements>big</b:extensionElements></d>"#));
}

#[test]
fn an_extension_element_of_another_namespace_is_text() {
    let prefixed = r#"<d xmlns:acme="urn:example:acme">keep<acme:extensionElements>big</acme:extensionElements>after</d>"#;
    assert_eq!(gathered(prefixed), ("keepbigafter".into(), false));
    assert!(says(prefixed));
    let default = r#"<d xmlns="urn:example:acme">keep<extensionElements>big</extensionElements>after</d>"#;
    assert_eq!(gathered(default), ("keepbigafter".into(), false));
    assert!(says(default));
}

#[test]
fn markup_inside_a_documentation_keeps_its_text() {
    let markup = format!(
        r#"<documentation xmlns="{MODEL}"><p xmlns="http://www.w3.org/1999/xhtml">one <b>two</b></p><extensionElements>no</extensionElements></documentation>"#
    );
    assert_eq!(gathered(&markup), ("one two".into(), false));
    assert!(says(&format!(r#"<documentation xmlns="{MODEL}"><p xmlns="http://www.w3.org/1999/xhtml">one</p></documentation>"#)));
}
