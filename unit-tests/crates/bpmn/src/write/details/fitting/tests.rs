use diacraft_container::xml::parse;

use super::*;
use crate::limits::KEEP_LIMITS;

fn el(text: &str) -> El {
    parse(text.as_bytes()).unwrap()
}

/// The names of the details in `details` that may stand on `name`, its id, and whether something is left out.
fn fitting(name: &'static str, details: &str) -> (Vec<String>, Option<String>, bool) {
    within(name, details, &KEEP_LIMITS)
}

fn within(name: &'static str, details: &str, limits: &KeepLimits) -> (Vec<String>, Option<String>, bool) {
    let details = el(details);
    let element = element(name).unwrap();
    let fitting = Fitting::of(&details, &Spot { name: element.name, element, target: "urn:file", limits });
    let names = fitting.details.iter().map(|detail| match detail.what {
        What::Attribute { name, value, .. } => format!("{name}={value}"),
        What::Child { el, .. } => el.local().to_owned(),
    });
    (names.collect(), fitting.id.map(str::to_owned), fitting.lacks)
}

fn names(of: &[&str]) -> Vec<String> {
    of.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn what_the_drawing_makes_is_no_detail_whoever_says_so() {
    let hostile = r#"<details name="x" id="T" startQuantity="3"><bpmn:task id="No"/><bpmn:laneSet/><bpmn:incoming>F</bpmn:incoming></details>"#;
    assert_eq!(fitting("userTask", hostile), (names(&["startQuantity=3"]), Some("T".to_owned()), true));
    for (round, child) in
        [("process", "userTask"), ("process", "sequenceFlow"), ("laneSet", "lane"), ("definitions", "process"), ("definitions", "message")]
    {
        assert_eq!(fitting(round, &format!("<details><bpmn:{child} id=\"No\"/></details>")), (Vec::new(), None, true), "{child} in {round}");
    }
}

#[test]
fn a_detail_that_the_schema_does_not_allow_is_left_out_alone() {
    for (bad, name) in [
        (r#"<details completionQuantity="2" startQuantity="many"/>"#, "a number"),
        (r#"<details completionQuantity="2" unknown="1"/>"#, "a name"),
        (r#"<details completionQuantity="2" acme:k="1" xmlns:acme="urn:acme"/>"#, "a prefix"),
        (r#"<details completionQuantity="2" xsi:type="bpmn:tExpression"/>"#, "a type"),
        (r#"<details completionQuantity="2">words</details>"#, "a text"),
        (r#"<details completionQuantity="2"><bpmn:property id="a:b"/></details>"#, "an id"),
        (r#"<details completionQuantity="2"><bpmn:property itemSubjectRef="gone:Item"/></details>"#, "a word"),
        (r#"<details completionQuantity="2"><bpmn:property><bpmn:task/></bpmn:property></details>"#, "a task further in"),
        (r#"<details completionQuantity="2"><property/></details>"#, "no prefix"),
        (r#"<details completionQuantity="2"><bpmn:ioSpecification/></details>"#, "nothing in it"),
    ] {
        assert_eq!(fitting("userTask", bad), (names(&["completionQuantity=2"]), None, true), "{name}");
    }
    assert_eq!(fitting("userTask", "<details completionQuantity=\"2\">\n  <!--c--></details>"), (names(&["completionQuantity=2"]), None, false));
}

#[test]
fn an_attribute_that_counts_on_a_declaration_no_file_may_have_is_left_out() {
    let named = |uri: &str| {
        let mut details = el("<details structureRef=\"ty:Order\"/>");
        details.attrs.insert(0, ("xmlns:ty".to_owned(), uri.to_owned()));
        let element = element("itemDefinition").unwrap();
        let fitting = Fitting::of(&details, &Spot { name: element.name, element, target: "urn:file", limits: &KEEP_LIMITS });
        (fitting.details.iter().map(|detail| detail.needs.len()).collect::<Vec<_>>(), fitting.lacks)
    };
    assert_eq!(named("urn:types"), (vec![1], false));
    for uri in ["urn:\u{1}", "", "http://www.w3.org/2000/xmlns/", "http://www.w3.org/XML/1998/namespace"] {
        assert_eq!(named(uri), (Vec::new(), true), "{uri:?}");
    }
    assert_eq!(named(&"u".repeat(crate::limits::MAX_ATTRIBUTE_BYTES + 1)), (Vec::new(), true));
}

#[test]
fn a_condition_keeps_the_plain_type_and_no_other() {
    let typed = |kind: &str, more: &str| fitting("conditionExpression", &format!("<details xsi:type=\"{kind}\"{more}/>"));
    let model = " xmlns=\"http://www.omg.org/spec/BPMN/20100524/MODEL\"";
    assert_eq!(typed("bpmn:tExpression", ""), (names(&["xsi:type=bpmn:tExpression"]), None, false));
    assert_eq!(typed("tExpression", model), (names(&["xsi:type=bpmn:tExpression"]), None, false));
    assert_eq!(typed("bpmn:tFormalExpression", ""), (Vec::new(), None, true));
    assert_eq!(typed("tExpression", ""), (Vec::new(), None, true));
    // One that names the type of what it gives is a formal one.
    assert_eq!(typed("bpmn:tExpression", " evaluatesToTypeRef=\"Flag\""), (names(&["evaluatesToTypeRef=Flag"]), None, true));
}

#[test]
fn a_detail_past_a_limit_is_left_out_before_anybody_walks_through_it() {
    let deep = format!("<details startQuantity=\"2\"><bpmn:property>{}{}</bpmn:property></details>", "<x>".repeat(90), "</x>".repeat(90));
    assert_eq!(fitting("task", &deep), (names(&["startQuantity=2"]), None, true));
    let long = format!("<details startQuantity=\"2\"><bpmn:property name=\"{}\"/></details>", "n".repeat(100));
    assert_eq!(within("task", &long, &KEEP_LIMITS), (names(&["startQuantity=2", "property"]), None, false));
    assert_eq!(within("task", &long, &KeepLimits { bytes_each: 50, ..KEEP_LIMITS }), (names(&["startQuantity=2"]), None, true));
}

#[test]
fn a_root_element_is_one_of_a_kind_that_a_detail_may_lead_to() {
    let fits = |text: &str| {
        let el = el(text);
        let node = Node::El(el.clone());
        root(&el, &node, 0, "urn:file", &KEEP_LIMITS).is_some()
    };
    for kind in ["itemDefinition", "message", "error", "signal", "escalation", "endPoint", "partnerEntity", "partnerRole", "timerEventDefinition"] {
        assert!(fits(&format!("<bpmn:{kind} id=\"R\"/>")), "{kind}");
    }
    for kind in ["process", "collaboration", "category", "resource", "dataStore", "globalUserTask", "import", "relationship", "task", "unknown"] {
        assert!(!fits(&format!("<bpmn:{kind} id=\"R\"/>")), "{kind}");
    }
    assert!(!fits("<message id=\"R\"/>") && !fits("<bpmn:interface id=\"R\" name=\"n\"/>"));
}

#[test]
fn the_words_of_a_detail_are_found_by_the_element_that_has_them() {
    let text = r#"<bpmn:interface name="n"><bpmn:operation name="o" implementationRef="x"><bpmn:inMessageRef>A</bpmn:inMessageRef><bpmn:errorRef>B</bpmn:errorRef></bpmn:operation></bpmn:interface>"#;
    let el = el(text);
    let node = Node::El(el.clone());
    let detail = root(&el, &node, 0, "urn:file", &KEEP_LIMITS).unwrap();
    let words = |inner: Option<usize>| detail.words_of(inner).map(|(at, word)| (at, word.says.to_string())).collect::<Vec<_>>();
    assert_eq!([words(None), words(Some(0))], [Vec::new(), Vec::new()]);
    assert_eq!([words(Some(1)), words(Some(2)), words(Some(3))], [vec![(0, "x".to_owned())], vec![(1, "A".to_owned())], vec![(2, "B".to_owned())]]);
}
