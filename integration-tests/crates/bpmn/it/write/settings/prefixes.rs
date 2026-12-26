//! The prefixes of settings in a file.

use super::*;

const MOST: usize = 48;

/// The declarations on the root of `file` after the writer's own, each as its prefix.
fn declared(file: &File) -> Vec<String> {
    let root = root(file);
    let further = root.attrs.iter().filter_map(|(name, _)| name.strip_prefix("xmlns:")).skip(7);
    further.map(str::to_owned).collect()
}

/// A task with an element of the namespace `uri` that is called with `prefix` and has an attribute of it.
fn element_of(shape: u32, prefix: &str, uri: &str) -> Node {
    let setting = format!(r#"<{prefix}:x xmlns:{prefix}="{uri}" {prefix}:k="1"/>"#);
    holding(shape, vec![part(Of::Element, &[], &[&setting])])
}

/// A task with an attribute of the namespace `uri` that is called with `prefix`.
fn attribute_of(shape: u32, prefix: &str, uri: &str) -> Node {
    holding(shape, vec![part(Of::Element, &[(&format!("xmlns:{prefix}"), uri), (&format!("{prefix}:k"), "1")], &[])])
}

#[test]
fn a_prefix_of_the_writer_is_declared_by_the_element_and_replaced_on_an_attribute() {
    for prefix in ["bpmn", "bpmndi", "dc", "di", "color", "diacraft", "xsi", "bpsim"] {
        let file = nodes(vec![element_of(1, prefix, "urn:other")]);
        let (text, told) = kept(&file);
        assert!(text.contains(&format!(r#"<{prefix}:x xmlns:{prefix}="urn:other" {prefix}:k="1"/>"#)), "{text}");
        assert!(declared(&file).is_empty() && is_all_there(&told), "{prefix}");

        let file = nodes(vec![attribute_of(1, prefix, "urn:other")]);
        let (text, told) = kept(&file);
        assert!(text.contains(r#"<bpmn:task id="activity_1_1" ns1:k="1"/>"#), "{text}");
        assert!(declared(&file) == ["ns1"] && is_all_there(&told), "{prefix}");
    }
    // One of the form of those that are made is like any other.
    for step in [element_of(1, "ns1", "urn:other"), attribute_of(1, "ns1", "urn:other")] {
        let file = nodes(vec![step]);
        assert_eq!(declared(&file), ["ns1"]);
        let text = kept(&file).0;
        assert!(text.contains(r#" ns1:k="1"/>"#) && text.matches("xmlns:ns1=").count() == 1, "{text}");
    }
}

#[test]
fn an_attribute_of_xml_itself_needs_no_declaration_and_is_no_program_s() {
    let file = nodes(vec![holding(1, vec![part(Of::Element, &[("xml:lang", "en")], &[])])]);
    let (text, told) = kept(&file);
    assert!(text.contains(r#"<bpmn:task id="activity_1_1" xml:lang="en"/>"#), "{text}");
    assert!(declared(&file).is_empty() && told == Kept::default());
}

#[test]
fn the_value_of_an_attribute_that_gets_another_prefix_stays_as_it_is() {
    let attributes = [("xmlns:dc", "http://purl.org/dc/elements/1.1/"), ("dc:kind", "dc:Text")];
    let (text, told) = kept(&nodes(vec![holding(1, vec![part(Of::Element, &attributes, &[])])]));
    assert!(text.contains(r#" ns1:kind="dc:Text"/>"#), "{text}");
    assert!(is_all_there(&told));
}

#[test]
fn a_prefix_that_only_a_value_or_a_text_holds_is_declared_on_the_root_too() {
    let setting = r#"<a:x xmlns:a="urn:a" xmlns:b="urn:b" xmlns:c="urn:c" xmlns:d="urn:d" k="b:One">12:30 c:Two</a:x>"#;
    let attributes = [("xmlns:e", "urn:e"), ("xmlns:f", "urn:f"), ("e:k", "f:Three")];
    let file = nodes(vec![holding(1, vec![part(Of::Element, &attributes, &[setting])])]);
    assert_eq!(declared(&file), ["e", "f", "a", "b", "c"]);
    // One that nothing in it needs stays where it is.
    assert!(kept(&file).0.contains(r#"<a:x xmlns:d="urn:d" k="b:One">12:30 c:Two</a:x>"#));
}

#[test]
fn a_declaration_that_says_what_is_in_scope_is_not_written_again() {
    let setting = r#"<a:x xmlns:a="urn:a"><a:y xmlns:a="urn:a"/><a:y xmlns:a="urn:b"><a:z xmlns:a="urn:b"/><a:z xmlns:a="urn:a"/></a:y></a:x>"#;
    let (text, _) = kept(&nodes(vec![holding(1, vec![part(Of::Element, &[], &[setting])])]));
    assert!(text.contains(r#"<a:x><a:y/><a:y xmlns:a="urn:b"><a:z/><a:z xmlns:a="urn:a"/></a:y></a:x>"#), "{text}");
}

#[test]
fn past_48_prefixes_an_element_declares_its_own() {
    for count in [48, 49, 60] {
        let steps = (1..=count).map(|shape| element_of(shape, &format!("p{shape}"), &format!("urn:{shape}")));
        let file = nodes(steps.collect());
        let (text, told) = kept(&file);
        assert!(is_all_there(&told));
        let first: Vec<String> = (1..=MOST).map(|number| format!("p{number}")).collect();
        assert_eq!(declared(&file), first);
        for shape in 1..=usize::try_from(count).unwrap() {
            let own = if shape > MOST { format!(r#" xmlns:p{shape}="urn:{shape}""#) } else { String::new() };
            assert!(text.contains(&format!(r#"<p{shape}:x{own} p{shape}:k="1"/>"#)), "{shape}");
        }
    }
}

#[test]
fn past_55_prefixes_an_attribute_is_left_out() {
    for (count, left_out) in [(48, 0), (49, 0), (55, 0), (56, 1), (60, 5)] {
        let mut steps: Vec<Node> = (1..=count).map(|shape| attribute_of(shape, &format!("p{shape}"), &format!("urn:{shape}"))).collect();
        // Another prefix for the first namespace is one more. The prefix that stands for it already is none, wherever it is asked for.
        steps.push(attribute_of(61, "q", "urn:1"));
        steps.push(attribute_of(62, "p1", "urn:1"));
        let file = nodes(steps);
        let (text, told) = kept(&file);
        let expected: Vec<Key> = (count + 1 - left_out..=count).map(key).collect();
        if count < 48 + 7 {
            assert!(told.left_out.is_empty(), "{count}");
        } else {
            let others = if count == 55 { vec![key(61)] } else { expected.iter().copied().chain([key(61)]).collect() };
            assert_eq!(told.left_out, others, "{count}");
        }
        assert!(text.contains(r#"<bpmn:task id="activity_1_62" p1:k="1"/>"#));
        assert!(declared(&file).len() <= MOST + 7);
        assert_eq!(declared(&file).iter().filter(|prefix| prefix.starts_with('p')).count(), MOST);
    }
}

#[test]
fn of_two_attributes_with_one_name_and_namespace_the_first_is_written() {
    let attributes = [("xmlns:a", "urn:a"), ("xmlns:b", "urn:a"), ("a:k", "1"), ("b:k", "2"), ("b:l", "3")];
    let (text, told) = kept(&nodes(vec![holding(1, vec![part(Of::Element, &attributes, &[])])]));
    assert!(text.contains(r#"<bpmn:task id="activity_1_1" a:k="1" b:l="3"/>"#), "{text}");
    assert_eq!(told.left_out, [key(1)]);
}
