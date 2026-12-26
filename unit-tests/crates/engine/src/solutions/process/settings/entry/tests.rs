use diacraft_bpmn::model::{Trigger, same};

use super::super::fixtures::{element, nodes, part, text_of};
use super::*;

const ACME: (&str, &str) = ("xmlns:acme", "urn:example:acme");

/// The entry, without the texts that the specification leaves out.
fn task() -> Settings {
    let content = concat!(
        r#"<acme:inputs xmlns:acme="urn:example:acme"><acme:input name="token">s3cret</acme:input></acme:inputs>"#,
        r#"<beta:note xmlns:beta="urn:example:beta" xml:space="preserve">  two  </beta:note>"#,
        r#"<acme:retry xmlns:acme="urn:example:acme" times="3"/>"#,
    );
    let parts = vec![
        part(Of::Element, &[ACME, ("acme:topic", "pay")], content),
        part(Of::Loop, &[ACME, ("acme:collection", "orders")], ""),
        part(Of::Shape, &[("xmlns:beta", "urn:example:beta"), ("beta:tint", "#abc")], ""),
    ];
    Settings { parts, ..Settings::default() }
}

#[test]
fn bpmnkeep_v2_an_entry_has_the_form_of_the_specification_with_no_blank_between_its_elements() {
    let made = keyed(made_of(&task()), "0000000000000001");
    let expected = concat!(
        r#"<entry xmlns="urn:app.diacraft:extension" key="0000000000000001"><part of="element">"#,
        r#"<attributes xmlns:acme="urn:example:acme" acme:topic="pay"/><content>"#,
        r#"<acme:inputs xmlns:acme="urn:example:acme"><acme:input name="token">s3cret</acme:input></acme:inputs>"#,
        r#"<beta:note xmlns:beta="urn:example:beta" xml:space="preserve">  two  </beta:note>"#,
        r#"<acme:retry xmlns:acme="urn:example:acme" times="3"/></content></part>"#,
        r#"<part of="loop"><attributes xmlns:acme="urn:example:acme" acme:collection="orders"/></part>"#,
        r##"<part of="shape"><attributes xmlns:beta="urn:example:beta" beta:tint="#abc"/></part></entry>"##,
    );
    assert_eq!(text_of(&made), expected);
}

#[test]
fn an_entry_is_read_as_the_settings_it_was_made_of() {
    let settings = task();
    assert_eq!(read(&made_of(&settings), &[]), settings);
    assert_eq!(read(&keyed(made_of(&settings), "k"), &[]), settings, "the key is none of the settings");
}

#[test]
fn a_definition_has_its_place_and_its_kind() {
    let settings = Settings {
        parts: vec![
            part(Of::Definition { n: 1, kind: Trigger::Message }, &[ACME, ("acme:channel", "in")], ""),
            part(Of::Definition { n: 2, kind: Trigger::Timer }, &[ACME, ("acme:zone", "UTC")], ""),
        ],
        ..Settings::default()
    };
    let made = made_of(&settings);
    assert!(text_of(&made).contains(r#"<part of="definition" n="2" kind="Timer"><attributes "#), "{}", text_of(&made));
    assert_eq!(read(&made, &[]), settings);
}

/// A file gives CDATA back as text, and text side by side as one.
#[test]
fn bpmnkeep_v9_text_and_cdata_side_by_side_are_one_text_and_the_rest_stays_as_it_is() {
    let mut given = nodes(r#"<!--first--><acme:t xmlns:acme="urn:example:acme" a="1&#10;2&#9;3">x&#13;y]]&gt;<?go now?><!--c--> </acme:t>"#);
    let Some(Node::El(el)) = given.get_mut(1) else { panic!() };
    el.children.insert(3, Node::CData("<b>".to_owned()));
    el.children.push(Node::CData(String::new()));
    let settings = Settings { parts: vec![Part { attributes: Vec::new(), content: given, ..Part::new(Of::Element) }], ..Settings::default() };
    let made = made_of(&settings);
    let Some(RawNode::Element(part)) = made.children.first() else { panic!() };
    let Some(RawNode::Element(content)) = part.children.first() else { panic!("no attributes, so the content is first") };
    let [RawNode::Comment(first), RawNode::Element(t)] = &*content.children else { panic!("{content:?}") };
    assert_eq!((&**first, t.attrs.get("a")), ("first", Some("1\n2\t3")));
    let [RawNode::Text(before), RawNode::Pi { target, data }, RawNode::Comment(comment), RawNode::Text(after)] = &*t.children else {
        panic!("{t:?}")
    };
    assert_eq!([&**before, &**target, &**data, &**comment, &**after], ["x\ry]]>", "go", "now", "c", "<b> "]);
    assert!(same(&read(&made, &[]), &settings), "the same as trees of XML");
}

#[test]
fn an_entry_that_another_writer_spelled_with_a_prefix_is_read_as_well() {
    let data = element(concat!(
        r#"<dc:Data xmlns:dc="urn:app.diacraft:extension"><dc:bpmn_settings><dc:entry key="k"><dc:part of="loop"><dc:attributes a:b="1"/>"#,
        r#"</dc:part></dc:entry></dc:bpmn_settings></dc:Data>"#,
    ));
    let list = ours(&data, "bpmn_settings", &[&data]).next().unwrap();
    let entry = ours(list, ENTRY, &[&data, list]).next().unwrap();
    assert_eq!(read(entry, &[&data, list]).parts, [part(Of::Loop, &[("a:b", "1")], "")]);
}

#[test]
fn what_this_build_does_not_know_is_passed_over() {
    let entry = element(concat!(
        r#"<entry xmlns="urn:app.diacraft:extension" later="1"><part of="later"><attributes a="1"/></part><part><attributes a="1"/></part>"#,
        r#"<part of="definition" n="0" kind="Timer"><attributes a="1"/></part><x:part xmlns:x="urn:x" of="loop"><attributes a="1"/></x:part>"#,
        r#"<part of="element" later="t"><later/><attributes b="2"/><attributes c="3"/></part><later id="m" entry="k"/></entry>"#,
    ));
    assert_eq!(read(&entry, &[]), Settings { parts: vec![part(Of::Element, &[("b", "2")], "")], ..Settings::default() });
}

/// The form: the details of a part, what the element was, what the drawing gave for a name, and the keys of the root elements, after the parts.
#[test]
fn bpmndet_v2_an_entry_holds_the_details_and_leads_to_the_root_elements() {
    let details = r#"<details xmlns:bpmn="urn:bpmn" name="Ship an order" isExecutable="true"><bpmn:message id="Msg"/></details>"#;
    let Some(Node::El(details)) = nodes(details).into_iter().next() else { panic!("no element") };
    let part = Part { details: Some(details), was: Some("serviceTask".into()), beside: Some("Page-1".into()), ..Part::new(Of::Root) };
    let names = vec![NamedRoot { id: "Item".into(), root: RootRef::Key("0000000000000002".into()) }];
    let settings = Settings { parts: vec![part], names };
    let made = made_of(&settings);
    let expected = concat!(
        r#"<entry xmlns="urn:app.diacraft:extension"><part of="root" was="serviceTask" beside="Page-1">"#,
        r#"<details xmlns:bpmn="urn:bpmn" name="Ship an order" isExecutable="true"><bpmn:message id="Msg"/></details></part>"#,
        r#"<names id="Item" entry="0000000000000002"/></entry>"#,
    );
    assert_eq!(text_of(&made), expected);
    assert_eq!(read(&made, &[]), settings);
}

/// A root element that has a place among the file's and no key yet is not written: it is nothing in a drawing.
#[test]
fn a_name_without_a_key_is_not_written() {
    let names = vec![NamedRoot { id: "Item".into(), root: RootRef::Place(0) }];
    let made = made_of(&Settings { parts: task().parts, names });
    assert!(!text_of(&made).contains("names"), "{}", text_of(&made));
}
