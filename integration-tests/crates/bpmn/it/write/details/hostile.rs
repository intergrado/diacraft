//! Entries that no reader made: the file stays one that opens, and what may not stand in it is left out.

use diacraft_bpmn::schema::{Element, Form, Holds, element};
use diacraft_testkit_base::rng::SplitMix;

use super::law::kind_of;
use super::maker::Maker;
use super::places::{Holder, places, put, whole};
use super::*;

const CASES: u64 = 150;

const CORRELATED: &str = r#"<details><bpmn:correlationSubscription correlationKeyRef="Key"><bpmn:correlationPropertyBinding correlationPropertyRef="One"><bpmn:dataPath>x</bpmn:dataPath></bpmn:correlationPropertyBinding></bpmn:correlationSubscription></details>"#;

#[test]
fn a_step_in_the_details_of_a_step_is_passed_over() {
    let hostile = r#"<details name="x" startQuantity="3"><bpmn:task id="Other"/><bpmn:laneSet/></details>"#;
    let file = nodes(vec![with(task(1, "Pay"), Of::Element, hostile, &[])]);
    let (text, told) = kept(&file);
    assert_eq!(told, Details { written: 1, left_out: vec![key(1)] });
    let without = kept(&nodes(vec![task(1, "Pay")])).0;
    assert_eq!(text.replace(" startQuantity=\"3\"", ""), without);
}

#[test]
fn two_root_entries_that_name_each_other_are_written_once_each() {
    let signal = |id: &str, other: usize| rooted(&format!("<bpmn:signal id=\"{id}\"/>"), &[("One", other), ("Two", other)]);
    let mut file = nodes(vec![told(1, Position::End, Trigger::Signal, r#"<details signalRef="One"/>"#, &[("One", 0)])]);
    file.roots = vec![signal("One", 1), signal("Two", 0)];
    let (text, told) = kept(&file);
    assert_eq!([text.matches("<bpmn:signal ").count(), text.matches("<bpmn:signal id=\"One\"/>").count()], [1, 1]);
    assert_eq!(told, Details { written: 2, left_out: Vec::new() });
    // Two types that name each other by a word that may name something outside.
    let item = |id: &str, other: &str, place| {
        let retrieval = "<bpmn:correlationPropertyRetrievalExpression messageRef=\"M\"><bpmn:messagePath>x</bpmn:messagePath></bpmn:correlationPropertyRetrievalExpression>";
        rooted(&format!("<bpmn:correlationProperty id=\"{id}\" type=\"{other}\">{retrieval}</bpmn:correlationProperty>"), &[(other, place), ("M", 2)])
    };
    file.roots = vec![item("One", "Two", 1), item("Two", "One", 0), rooted("<bpmn:message id=\"M\"/>", &[])];
    file.pages[0].settings = held(vec![details(Of::Process, CORRELATED)], &[("One", 0)]);
    let (text, _) = kept(&file);
    assert!(text.matches("<bpmn:correlationProperty ").count() <= 2);
}

#[test]
fn a_name_that_leads_nowhere_and_an_id_with_a_quote_give_nothing() {
    let hostile = "x\" y=\"";
    let mut step = with(task(1, ""), Of::Element, r#"<details startQuantity="3"/>"#, &[("Gone", 99), (hostile, 0), (hostile, usize::MAX)]);
    let mut settings = (*step.common.settings).clone();
    settings.parts[0].was = Some(text(&"s3cret".repeat(200_000)));
    let mut property = El { name: "bpmn:property".to_owned(), ..El::default() };
    property.set_attr("id", hostile);
    settings.parts[0].details.as_mut().unwrap().children.push(Child::El(property));
    step.common.settings = Arc::new(settings);
    let mut file = nodes(vec![step]);
    let mut root = of_document("<bpmn:message/>", &[]);
    root.id = text(hostile);
    root.settings.parts[0].details = Some(El {
        name: "details".to_owned(),
        children: vec![Child::El(El { name: "bpmn:message".to_owned(), attrs: vec![("id".to_owned(), hostile.to_owned())], ..El::default() })],
        ..El::default()
    });
    file.roots = vec![root];
    let (text, told) = kept(&file);
    assert!(!text.contains("s3cret") && !text.contains("y=\"\"") && !text.contains("&quot;") && text.contains("startQuantity=\"3\""));
    assert_eq!(told, Details { written: 1, left_out: vec![Key::Definitions, key(1)] });
}

#[test]
fn one_name_twice_and_two_elements_of_one_place_are_written_once() {
    let mut step = with(task(1, ""), Of::Element, "<details><bpmn:auditing id=\"One\"/><bpmn:auditing id=\"Two\"/></details>", &[]);
    let mut settings = (*step.common.settings).clone();
    let twice = [("startQuantity", "3"), ("startQuantity", "4")].map(|(name, value)| (name.to_owned(), value.to_owned()));
    settings.parts[0].details.as_mut().unwrap().attrs = twice.to_vec();
    step.common.settings = Arc::new(settings);
    let (text, told) = kept(&nodes(vec![step]));
    assert!(text.contains(" startQuantity=\"3\"") && text.contains("<bpmn:auditing id=\"One\"/>") && !text.contains("Two"));
    assert_eq!(told, Details { written: 2, left_out: vec![key(1)] });
}

/// Changes something of `el` or of an element in it, as no reader would.
fn spoil(el: &mut El, rng: &mut SplitMix) {
    if rng.below(3) > 0 {
        let mut children: Vec<&mut El> =
            el.children.iter_mut().filter_map(|child| if let Child::El(child) = child { Some(child) } else { None }).collect();
        let count = children.len();
        if count > 0 {
            return spoil(children.swap_remove(rng.below(count)), rng);
        }
    }
    let names = ["bpmn:task", "bpmn:message", "bpmn:process", "message", "x:y", "bpmn:", "bpmn:script", "a b", ""];
    let words = ["", "gone:s3cret", "K20", "Root_message", "x\" y=\"", "bpmn:x", "ty:Flag", "\u{1}", "a:b:c", "Made1"];
    let attributes = ["id", "name", "xmlns", "xmlns:bpmn", "xmlns:ty", "xsi:type", "messageRef", "bpmn:id", "a b", "calledElement", "itemSubjectRef"];
    let at = rng.below(el.attrs.len());
    match rng.below(8) {
        0 => el.name = names[rng.below(names.len())].to_owned(),
        1 => el.attrs.push((attributes[rng.below(attributes.len())].to_owned(), words[rng.below(words.len())].to_owned())),
        2 if !el.attrs.is_empty() => el.attrs[at].1 = words[rng.below(words.len())].to_owned(),
        3 if !el.attrs.is_empty() => {
            el.attrs.remove(at);
        }
        4 => el.children.push(Child::Text(words[rng.below(words.len())].to_owned())),
        5 => el.children.extend(el.children.first().cloned()),
        6 => el.children.reverse(),
        _ => {
            el.children.pop();
        }
    }
}

/// Whether a reference in `el`, which is `kind` in the schema, has the prefix `gone`, which nothing declares. In a text that is a word like any other.
fn names_gone(el: &El, kind: &'static Element) -> bool {
    let is_gone = |form: Form, value: &str| matches!(form, Form::Open(_) | Form::Closed(_) | Form::Bare(_)) && value.trim().starts_with("gone:");
    let has_gone = el.attrs.iter().any(|(name, value)| kind.attribute(name).is_some_and(|known| is_gone(known.form, value)));
    has_gone
        || el.elements().filter(|child| child.prefix() == "bpmn").any(|child| {
            let (_, place) = kind.child(child.local()).unwrap();
            match (kind_of(child, place), place.holds) {
                (Some(kind), _) => names_gone(child, kind),
                (None, Holds::Value(form)) => is_gone(form, &child.text()),
                (None, _) => false,
            }
        })
}

#[test]
fn whatever_the_details_say_the_file_opens_and_no_reference_of_it_leads_nowhere() {
    let file = whole();
    let plain = root(&file);
    let mut written = 0;
    for seed in 0..CASES {
        let mut maker = Maker::new(seed);
        let mut full = file.clone();
        full.roots = maker.roots();
        for _ in 0..maker.rng.below(4) {
            let at = maker.rng.below(full.roots.len());
            spoil(full.roots[at].settings.parts[0].details.as_mut().unwrap(), &mut maker.rng);
        }
        let mut parts: Vec<(Holder, Part)> = Vec::new();
        for place in places(&plain, &file) {
            let mut details = maker.details(place.el, true);
            (0..maker.rng.below(3)).for_each(|_| spoil(&mut details, &mut maker.rng));
            parts.push((place.holder, Part { details: Some(details), ..Part::new(place.of) }));
        }
        // The writer refuses a file in which a reference names nothing.
        let (text, told) = kept(&put(&full, parts));
        assert!(!told.left_out.is_empty(), "seed {seed}");
        assert!(!names_gone(&parse(text.as_bytes()).unwrap(), element("definitions").unwrap()), "seed {seed}: {text}");
        written += told.written;
    }
    assert!(written > 10 * CASES, "{written}");
}
