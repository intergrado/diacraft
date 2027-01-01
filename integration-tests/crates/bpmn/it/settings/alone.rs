//! A setting that is kept stands alone: it carries each declaration from further out that it needs, and no other.

use diacraft_bpmn::model::{Of, Part, Settings};
use diacraft_bpmn::notes::class;

use super::{node, only, part, process, read, said, settings};

const V8: &str = r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:t="http://example.com/pay" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:a="urn:example:one" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" targetNamespace="http://example.com/pay"><process id="P">
  <task id="T" dc:creator="Ann" a:mode="x">
    <extensionElements>
      <a:one ref="t:T"/>
      <a:two xmlns:a="urn:example:two"/>
      <kind xmlns="urn:example:three" xsi:type="a:Kind"/>
      <plain xmlns=""/>
      <a:typed xsi:type="tExpression"/>
    </extensionElements>
  </task>
</process></definitions>"#;

/// The settings of the task T of `file`.
fn of_task(file: &str) -> Settings {
    node(only(&read(file)), "T").settings.clone()
}

/// A task T with the attributes `more` and `content` in its extension element.
fn task(more: &str, content: &str) -> String {
    format!(r#"<task id="T" {more}><extensionElements>{content}</extensionElements></task>"#)
}

fn element(content: &str) -> Settings {
    settings([part(Of::Element, "", content)])
}

#[test]
fn v8_each_setting_carries_the_declarations_it_needs() {
    let xsi = r#"xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance""#;
    let attributes = r#"xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:a="urn:example:one" dc:creator="Ann" a:mode="x""#;
    let content = [
        r#"<a:one xmlns:a="urn:example:one" xmlns:t="http://example.com/pay" ref="t:T"/>"#.to_owned(),
        r#"<a:two xmlns:a="urn:example:two"/>"#.to_owned(),
        format!(r#"<kind {xsi} xmlns:a="urn:example:one" xmlns="urn:example:three" xsi:type="a:Kind"/>"#),
        r#"<plain xmlns=""/>"#.to_owned(),
        format!(r#"<a:typed xmlns:a="urn:example:one" {xsi} xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" xsi:type="tExpression"/>"#),
    ];
    let drawing = read(V8);
    let Part { of, attributes: held, content: elements, .. } = &node(only(&drawing), "T").settings.parts[0];
    let expected = part(Of::Element, attributes, &content.concat());
    assert_eq!((of, held), (&expected.of, &expected.attributes));
    assert_eq!(elements.len(), expected.content.len());
    for (held, expected) in elements.iter().zip(&expected.content) {
        assert_eq!(held, expected);
    }
    let programs = ["http://purl.org/dc/elements/1.1/", "urn:example:one", "urn:example:two", "urn:example:three", "no namespace"];
    assert_eq!(said(&drawing), [(class::SETTINGS_KEPT, 5, programs.to_vec())]);
}

/// A word before a colon counts wherever it stands when the file declares it, at the end of another word too, and in no other case.
#[test]
fn a_prefix_in_a_value_or_a_text_is_carried_when_the_file_declares_it() {
    let held = |content: &str| {
        let more = r#"xmlns:n="urn:n" xmlns:note="urn:note" xmlns:p-1="urn:p""#;
        of_task(&process(&task(more, &format!(r#"<n:x xmlns:n="urn:n">{content}</n:x>"#))))
    };
    let with = |more: &str, content: &str| element(&format!(r#"<n:x {more} xmlns:n="urn:n">{content}</n:x>"#));
    let (note, dashed) = (r#"xmlns:note="urn:note""#, r#"xmlns:p-1="urn:p""#);
    assert_eq!(held("note: see below"), with(note, "note: see below"));
    assert_eq!(held("${note:find(p-1:x)}"), with(&format!("{note} {dashed}"), "${note:find(p-1:x)}"));
    assert_eq!(held("<![CDATA[a<note:b>]]>"), with(note, "<![CDATA[a<note:b>]]>"));
    assert_eq!(held(r#"<n:y at="12:30 http://x -note:z"/>"#), with(note, r#"<n:y at="12:30 http://x -note:z"/>"#));
    for content in ["12:30 http://x :note", "notes:a", "note :a", "<!--note:a--><?go note:a?>", ":: : ", "\u{e9}note:a"] {
        assert_eq!(held(content), with("", content), "{content}");
    }
}

/// A declaration in the setting itself is in scope in its element alone. Before it and behind it the name is the outer one's.
#[test]
fn a_prefix_that_is_declared_again_inside_stays_so() {
    let more = r#"xmlns:n="urn:outer""#;
    let inside = r#"<n:in xmlns:n="urn:inner"><n:deep/></n:in>"#;
    let held = of_task(&process(&task(more, &format!(r#"<m:x xmlns:m="urn:m">{inside}</m:x>"#))));
    assert_eq!(held, element(&format!(r#"<m:x xmlns:m="urn:m">{inside}</m:x>"#)), "nothing names the outer one");
    let held = of_task(&process(&task(more, &format!(r#"<m:x xmlns:m="urn:m">{inside}<n:out/></m:x>"#))));
    assert_eq!(held, element(&format!(r#"<m:x xmlns:n="urn:outer" xmlns:m="urn:m">{inside}<n:out/></m:x>"#)));
}

/// The default namespace of the file goes along with an element that has no prefix, wherever in the setting it stands. Where the file has none, that is said.
#[test]
fn an_element_without_a_prefix_carries_the_default_namespace() {
    let model = "http://www.omg.org/spec/BPMN/20100524/MODEL";
    let held = of_task(&process(&task(r#"xmlns:n="urn:n""#, "<n:x><y/></n:x>")));
    assert_eq!(held, element(&format!(r#"<n:x xmlns:n="urn:n" xmlns="{model}"><y/></n:x>"#)));
    let body = r#"<b:process id="P"><b:task id="T"><b:extensionElements><n:x><y/></n:x><z/></b:extensionElements></b:task></b:process>"#;
    let drawing = read(&format!(r#"<b:definitions xmlns:b="{model}" xmlns:n="urn:n">{body}</b:definitions>"#));
    let expected = element(r#"<n:x xmlns:n="urn:n" xmlns=""><y/></n:x><z xmlns=""/>"#);
    assert_eq!(node(only(&drawing), "T").settings, expected);
    assert_eq!(said(&drawing), [(class::SETTINGS_KEPT, 2, vec!["urn:n", "no namespace"])]);
}

/// A declaration may stand on the extension element, or on any other round the setting. The innermost one counts.
#[test]
fn the_innermost_declaration_round_a_setting_is_the_one_it_carries() {
    let inside = r#"<extensionElements xmlns:n="urn:near"><n:x/></extensionElements>"#;
    let held = of_task(&process(&format!(r#"<task id="T" xmlns:n="urn:far" n:y="1">{inside}</task>"#)));
    assert_eq!(held, settings([part(Of::Element, r#"xmlns:n="urn:far" n:y="1""#, r#"<n:x xmlns:n="urn:near"/>"#)]));
}

/// Two extension elements of one element are read as one, and a comment is kept with the setting that stands beside it.
#[test]
fn two_extension_elements_are_one_and_a_comment_stays_with_its_setting() {
    let extension = |inside: &str| format!("<extensionElements>{inside}</extensionElements>");
    let two = [extension("<!--a--><n:x/><!--b-->"), "<documentation/>".to_owned(), extension("<!--c-->"), extension("<n:y/>")].concat();
    let held = of_task(&process(&format!(r#"<task id="T" xmlns:n="urn:n">{two}</task>"#)));
    assert_eq!(held, element(r#"<!--a--><n:x xmlns:n="urn:n"/><!--b--><n:y xmlns:n="urn:n"/>"#));
}
