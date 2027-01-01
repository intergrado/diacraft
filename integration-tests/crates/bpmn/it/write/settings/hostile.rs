//! Entries that no reader made: whoever can change a drawing can put anything into them.

use super::*;

const MODEL: &str = "http://www.omg.org/spec/BPMN/20100524/MODEL";
const OWN: &str = "urn:app.diacraft:extension";

fn el(name: &str, attributes: &[(&str, &str)], children: Vec<Child>) -> El {
    El { name: name.to_owned(), attrs: attributes.iter().map(|(name, value)| ((*name).to_owned(), (*value).to_owned())).collect(), children }
}

/// A file of a task with `part` and one with a setting that is good.
fn beside_a_good_one(part: Part) -> File {
    nodes(vec![holding(1, vec![part]), holding(2, vec![super::part(Of::Element, &[], &[PAY[2]])])])
}

/// Tests that nothing of `part` is in the file, that its holder is told of, and that the setting after it is there.
fn assert_left_out(part: Part, what: &str) {
    let file = beside_a_good_one(part);
    let (text, told) = kept(&file);
    let mut without = file.clone();
    without.pages[0].processes[0].content.nodes[0].common.settings = Arc::default();
    assert!(text == kept(&without).0, "{what}: {text}");
    assert_eq!((told.left_out.as_slice(), namespaces(&told)), (&[key(1)][..], vec!["urn:example:acme"]), "{what}");
}

fn content(children: Vec<Child>) -> Part {
    Part { attributes: Vec::new(), content: children, ..Part::new(Of::Element) }
}

#[test]
fn an_entry_can_add_no_step_no_id_and_no_shape_data() {
    let step = format!(r#"<bpmn:task xmlns:bpmn="{MODEL}" id="evil"/>"#);
    let data = format!(r#"<diacraft:shapeData xmlns:diacraft="{OWN}"><diacraft:row name="Evil"/></diacraft:shapeData>"#);
    let good = r#"<acme:ok xmlns:acme="urn:example:acme"/>"#;
    let entry = part(Of::Element, &[ACME, ("id", "x"), ("acme:ok", "1")], &[&step, &data, good]);
    let file = nodes(vec![holding(1, vec![entry])]);
    let (text, told) = kept(&file);
    assert_eq!(told.left_out, [key(1)]);
    assert_eq!(namespaces(&told), ["urn:example:acme"]);
    let root = root(&file);
    assert_eq!(all(&root, "bpmn:task").len(), 1);
    let step = all(&root, "bpmn:task")[0];
    assert_eq!((step.attr("id"), step.attr("acme:ok")), (Some("activity_1_1"), Some("1")));
    assert!(text.contains("<acme:ok/>") && !text.contains("evil") && !text.contains("shapeData") && !text.contains("Evil"), "{text}");
}

#[test]
fn a_name_of_the_standard_or_of_diacraft_may_stand_further_in_alone() {
    let inner = format!(r#"<acme:x xmlns:acme="urn:example:acme" xmlns:bpmn="{MODEL}"><bpmn:task id="activity_1_9"/></acme:x>"#);
    let file = nodes(vec![holding(1, vec![part(Of::Element, &[], &[&inner])]), task(9, "")]);
    let (text, told) = kept(&file);
    assert!(text.contains(r#"<acme:x><bpmn:task id="activity_1_9"/></acme:x>"#) && is_all_there(&told), "{text}");
    // It is no step of the process, and the id of the one that is differs from it.
    assert!(text.contains(r#"<bpmn:task id="activity_1_9_1"/>"#));
    let drawing = diacraft_bpmn::read(text.as_bytes(), 1 << 28).unwrap();
    assert_eq!(drawing.pages[0].nodes.len(), 2);

    // The names of the standard, of its diagrams, of the schema and of DiaCraft, under whatever prefix.
    for space in [MODEL, "http://www.omg.org/spec/BPMN/20100524/DI", "http://www.w3.org/2001/XMLSchema-instance", OWN] {
        assert_left_out(part(Of::Element, &[], &[&format!(r#"<p:x xmlns:p="{space}"/>"#)]), space);
        assert_left_out(part(Of::Element, &[("xmlns:p", space), ("p:x", "1")], &[]), space);
    }
}

#[test]
fn what_xml_does_not_allow_is_left_out() {
    let good = || el("acme:x", &[ACME], Vec::new());
    let child = |name: &str| Child::El(el("acme:x", &[ACME], vec![Child::El(el(name, &[], Vec::new()))]));
    let with = |name: &str, value: &str| Child::El(el("acme:x", &[ACME, (name, value)], Vec::new()));
    let holding = |inner: Child| Child::El(el("acme:x", &[ACME], vec![inner]));
    let pi = |target: &str, data: &str| Child::Pi { target: target.to_owned(), data: data.to_owned() };
    for bad in [
        Child::El(el("acme:a b", &[ACME], Vec::new())),
        Child::El(el("acme:x><bpmn:task", &[ACME], Vec::new())),
        Child::El(el("", &[ACME], Vec::new())),
        // A prefix that nothing declares, in a name, in an attribute's and further in.
        Child::El(el("acme:x", &[], Vec::new())),
        child("zzz:y"),
        with("zzz:y", "1"),
        with("a b", "1"),
        with("a", "s3cret\u{0}"),
        with("xmlns:b", ""),
        with("xmlns:xml", "urn:example:acme"),
        with("xmlns:acme", "urn:example:acme"),
        holding(Child::Text("s3cret\u{b}".to_owned())),
        holding(Child::CData("s3cret\u{fffe}".to_owned())),
        holding(Child::Comment("s3cret--".to_owned())),
        holding(pi("xml", "version=\"1.0\"")),
        holding(pi("go", "?><s3cret/>")),
        Child::Text("s3cret".to_owned()),
        Child::CData("s3cret".to_owned()),
        pi("go", "s3cret"),
    ] {
        let what = format!("{bad:?}");
        assert_left_out(content(vec![bad]), &what);
    }
    assert!(is_all_there(&kept(&beside_a_good_one(content(vec![Child::El(good())]))).1));

    let long = "x".repeat(300_000);
    for (name, value) in [("zzz:k", "1"), ("k", "1"), ("acme:k l", "1"), ("acme:", "1"), ("acme:k", "s3cret\u{1}"), ("acme:k", long.as_str())] {
        assert_left_out(part(Of::Element, &[ACME, (name, value)], &[]), name);
    }
}

#[test]
fn a_comment_that_ends_too_early_is_left_out_alone() {
    let good = Child::El(parse(PAY[2].as_bytes()).unwrap());
    let comments = ["a--><s3cret/>", "a-", "a\u{1}", "good"].map(|text| Child::Comment(text.to_owned()));
    let file = nodes(vec![holding(1, vec![content(comments.into_iter().chain([good]).collect())])]);
    let (text, told) = kept(&file);
    assert!(text.contains("<bpmn:extensionElements>\n        <!--good-->\n        <acme:retry times=\"3\"/>\n"), "{text}");
    assert_eq!((told.left_out, text.contains("s3cret")), (vec![key(1)], false));
}

#[test]
fn an_entry_that_is_larger_than_a_file_costs_no_file() {
    let huge = || Child::Text("s3cret ".repeat((60 << 20) / 7));
    assert_left_out(content(vec![Child::El(el("acme:x", &[ACME], vec![huge()]))]), "in an element");
    assert_left_out(content(vec![huge()]), "beside the elements");
    // An element that needs more declarations than the reader takes on one (256). The one that its name uses goes to the root, so 257 stay on it.
    let declared: Vec<(String, String)> = (0..258).map(|n| (format!("xmlns:p{n}"), format!("urn:{n}"))).collect();
    let mut crowded = el("p0:x", &[], Vec::new());
    crowded.attrs = declared;
    crowded.attrs.push(("k".to_owned(), "1".to_owned()));
    assert_left_out(content(vec![Child::El(crowded)]), "declarations");
}

#[test]
fn a_task_looks_at_64_parts_of_its_entry() {
    let repeated = || part(Of::Element, &[ACME, ("acme:ok", "1")], &[]);
    let good = || part(Of::Element, &[], &[PAY[2]]);
    let check = |copies: usize| {
        let file = nodes(vec![holding(1, vec![repeated(); copies]), holding(2, vec![good()])]);
        let (text, told) = kept(&file);
        (told, text.matches(r#"acme:ok="1""#).count(), text.contains(r#"<acme:retry times="3"/>"#))
    };
    let (told, count, good) = check(64);
    assert!(is_all_there(&told));
    assert_eq!((count, good), (1, true));
    let (told, count, good) = check(65);
    assert_eq!((told.left_out, count, good), (vec![key(1)], 1, true));
}

#[test]
fn an_event_looks_at_64_definitions_of_its_settings() {
    let triggers = vec![Trigger::Timer; 65];
    let settings = (1..=65)
        .map(|n| {
            let value = n.to_string();
            part(Of::Definition { n, kind: Trigger::Timer }, &[ACME, ("acme:zone", value.as_str())], &[])
        })
        .collect();
    let mut event = make::node(1, "", make::event(Position::Start, &triggers));
    event.common.settings = held(settings);
    let file = nodes(vec![event]);
    let (text, told) = kept(&file);
    assert_eq!(text.matches("acme:zone=").count(), 64);
    assert!(!text.contains(r#"acme:zone="65""#));
    assert_eq!(told.left_out, [key(1)]);
}

#[test]
fn a_part_that_no_such_holder_has_is_left_out() {
    for of in [Of::Diagram, Of::Plane, Of::Collaboration, Of::Process, Of::Lanes, Of::Multiplicity, Of::Loop, Of::Behind, Of::State, Of::Condition] {
        assert_left_out(part(of, &[ACME, ("acme:k", "s3cret")], &[PAY[2]]), of.word());
    }
    for n in [0, 1, u32::MAX] {
        assert_left_out(part(Of::Definition { n, kind: Trigger::Timer }, &[ACME, ("acme:k", "s3cret")], &[]), "a definition");
    }
    // The root and a diagram have no extension, so an element has no place there, and an attribute has.
    let mut file = nodes(vec![task(1, "")]);
    file.settings = held(vec![part(Of::Element, &[ACME, ("acme:k", "1")], &[PAY[2]])]);
    file.pages[0].settings = held(vec![part(Of::Diagram, &[ACME, ("acme:k", "1")], &[PAY[2]])]);
    let (text, told) = kept(&file);
    assert_eq!((told.left_out, text.matches(" acme:k=\"1\"").count(), text.contains("retry")), (vec![Key::Definitions, Key::Diagram(1)], 2, false));
}
