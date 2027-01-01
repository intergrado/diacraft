use std::collections::{BTreeSet, HashMap};

use diacraft_container::xml::{El, parse};

use super::*;
use crate::bpsim;
use crate::kept::{Kept, Says, Unless};
use crate::names::{MODEL, Names};
use crate::raw::Raw;

/// A detail that is found: its name, and what it says or `None` when it is left out.
type Found = (String, Option<String>);

/// The element called `id` under `el`, with all that is round it, the outermost first.
fn path<'a>(el: &'a El, id: &str) -> Option<Vec<&'a El>> {
    if el.attr("id") == Some(id) {
        return Some(vec![el]);
    }
    let mut found = el.elements().find_map(|child| path(child, id))?;
    found.insert(0, el);
    Some(found)
}

/// The reader of the file under `root`, before it reads anything.
fn reader<'a>(root: &'a El, target: Option<&'a str>) -> Reader<'a> {
    let raw = Raw { kept: Kept::new(root, 1 << 30, false, bpsim::Found::default()), ..Raw::default() };
    let (names, ids, repeated, text_sizes) = (Names::default(), Ids::new(root), BTreeSet::new(), HashMap::new());
    Reader { names, target, ids, raw, repeated, waypoints: 0, text_sizes, rows: 0 }
}

/// Hands the reader of a file of `body` to `look`, with the element called `x` in it, whose declarations are in scope.
fn with_reader<T>(body: &str, look: impl for<'a> FnOnce(&mut Reader<'a>, &'a El) -> T) -> T {
    let more = r#"targetNamespace="urn:t" xmlns:t="urn:t" xmlns:o="urn:o" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance""#;
    let root = parse(format!(r#"<definitions xmlns="{MODEL}" {more}>{body}</definitions>"#).as_bytes()).unwrap();
    let mut reader = reader(&root, Some("urn:t"));
    reader.names.enter(&root);
    reader.root_elements(&root).unwrap();
    let path = path(&root, "x").unwrap();
    for el in path.iter().skip(1) {
        reader.names.enter(el);
    }
    look(&mut reader, path.last().unwrap())
}

/// What each detail of the element `x`, a part `of` what holds it, says: the value of an attribute, or the name and the text of a child.
fn found_of(body: &str, of: Of) -> Vec<Found> {
    with_reader(body, |reader, el| {
        let said = |says: &Says| match says {
            Says::Attribute { value, .. } => value.clone(),
            Says::Child(el) => format!("{}={}", el.name, el.text()),
        };
        reader.details(el, of, "").unwrap().iter().map(|detail| (detail.name.to_owned(), detail.says.as_ref().map(said))).collect()
    })
}

fn found(body: &str) -> Vec<Found> {
    found_of(body, Of::Element)
}

/// The names of the details of the element `x`.
fn names(body: &str) -> Vec<String> {
    found(body).into_iter().map(|(name, _)| name).collect()
}

fn kept(name: &str, says: &str) -> Found {
    (name.to_owned(), Some(says.to_owned()))
}

#[test]
fn what_says_no_more_than_the_element_does_is_no_detail() {
    for body in [
        r#"<process id="x" isExecutable="false" isClosed="0" processType="None"/>"#,
        r#"<task id="x" startQuantity="1" completionQuantity=" "/>"#,
        r###"<serviceTask id="x" implementation="##WebService"/>"###,
        r#"<task id="x"><property/><auditing> </auditing><monitoring><!-- see --></monitoring></task>"#,
        r#"<task id="x"><ioSpecification/></task>"#,
        r#"<task id="x"><incoming>f</incoming><outgoing>g</outgoing><documentation>So</documentation></task>"#,
        r#"<scriptTask id="x"><script>go()</script></scriptTask>"#,
        r#"<textAnnotation id="x" textFormat="text/plain"><text>So</text></textAnnotation>"#,
        r#"<dataObjectReference id="x" dataObjectRef="y"/>"#,
    ] {
        assert_eq!(found(body), Vec::new(), "{body}");
    }
}

/// One whose only word is an id is one while something names it, which is known when the drawing is made.
#[test]
fn a_child_with_no_more_than_an_id_waits_for_a_name() {
    let body = r#"<task id="x"><property id="p"/><property id="q" name="Total"/></task>"#;
    let waits = with_reader(body, |reader, el| {
        let details = reader.details(el, Of::Element, "").unwrap();
        details.iter().map(|detail| if let Unless::Unnamed(id) = detail.unless { Some(id.to_owned()) } else { None }).collect::<Vec<_>>()
    });
    assert_eq!(waits, [Some("p".to_owned()), None]);
}

#[test]
fn details_stand_in_the_order_of_the_file_with_the_attributes_first() {
    let body = r#"<userTask id="x" completionQuantity="3" startQuantity="2"><monitoring><documentation>So</documentation></monitoring><property id="p" name="Total"/></userTask>"#;
    assert_eq!(names(body), ["completionQuantity", "startQuantity", "monitoring", "property"]);
}

/// The names of the details of the element `x` that are none while a line stands for each of its data associations, for the writer makes them.
fn made(body: &str) -> Vec<String> {
    with_reader(body, |reader, el| {
        let details = reader.details(el, Of::Element, "").unwrap();
        details.iter().filter(|detail| matches!(detail.unless, Unless::Made)).map(|detail| detail.name.to_owned()).collect()
    })
}

/// What becomes of the data on its way holds only while both ends are there, and so the ends come along, and what the association ends on with them.
#[test]
fn the_ends_of_a_data_association_are_details_when_it_says_more() {
    let step = |task: &str, line: &str, more: &str| {
        let io = format!(r#"<dataInput id="{line}_port"/><inputSet><dataInputRefs>{line}_port</dataInputRefs></inputSet><outputSet/>"#);
        let ends = format!("<sourceRef>D</sourceRef><targetRef>{line}_port</targetRef>");
        format!(
            r#"<process id="p"><dataObjectReference id="D"/><task id="{task}"><ioSpecification>{io}</ioSpecification><dataInputAssociation id="{line}">{ends}{more}</dataInputAssociation></task></process>"#
        )
    };
    let changed = "<transformation>upper(.)</transformation>";
    assert_eq!(names(&step("T", "x", "")), Vec::<String>::new());
    assert_eq!(names(&step("T", "x", changed)), ["sourceRef", "targetRef", "transformation"]);
    assert_eq!(made(&step("x", "A", "")), ["ioSpecification"]);
    assert_eq!(made(&step("x", "A", changed)), Vec::<String>::new());
}

/// An event has one set, so what the writer makes of it is all of it or nothing.
#[test]
fn the_set_of_an_event_is_the_writers_only_with_all_that_is_in_it() {
    let start = |more: &str, name: &str| {
        let association = r#"<dataOutputAssociation id="A"><sourceRef>A_port</sourceRef><targetRef>D</targetRef></dataOutputAssociation>"#;
        let set = format!("<outputSet><dataOutputRefs>A_port</dataOutputRefs>{name}</outputSet>");
        format!(
            r#"<process id="p"><dataObjectReference id="D"/><startEvent id="x"><dataOutput id="A_port"/>{more}{association}{set}</startEvent></process>"#
        )
    };
    assert_eq!(made(&start("", "")), ["dataOutput", "outputSet"]);
    assert_eq!(made(&start(r#"<dataOutput id="Body" name="body"/>"#, "")), Vec::<String>::new());
    assert_eq!(made(&start(r#"<dataOutput id="Body" name="body"/>"#, "<dataOutputRefs>Body</dataOutputRefs>")), Vec::<String>::new());
}

/// A closed reference is a bare id and names an element of its kind, an open one is a word.
#[test]
fn a_closed_reference_names_an_element_and_an_open_one_need_not() {
    let task = |reference: &str| format!(r#"<message id="M" name="Paid"/><sendTask id="x" messageRef="{reference}"/>"#);
    assert_eq!(found(&task("M")), [kept("messageRef", "M")]);
    assert_eq!(found(&task(" t:M ")), [kept("messageRef", "M")], "the file's own prefix goes");
    assert_eq!(found(&task("o:M")), [kept("messageRef", "o:M")], "one of another file is a word");
    for nothing in ["Nope", "x", "unbound:M"] {
        assert_eq!(found(&task(nothing)), [("messageRef".to_owned(), None)], "{nothing}");
    }
    let calls = |called: &str| format!(r#"<process id="p"><callActivity id="x" calledElement="{called}"/></process>"#);
    assert_eq!(found(&calls("Elsewhere")), [kept("calledElement", "Elsewhere")]);
    assert_eq!(found(&calls("t:p")), [kept("calledElement", "p")]);
}

/// The writer makes a global task again for a call whose type of task has one. Nothing but what the call keeps says that it calls a plain one.
#[test]
fn a_call_names_a_plain_global_task_whoever_made_it() {
    let made = |name: &str| format!(r#"<{name} id="x_called"/><process id="p"><callActivity id="x" calledElement="x_called"/></process>"#);
    assert_eq!(found(&made("globalUserTask")), Vec::new());
    assert_eq!(found(&made("globalTask")), [kept("calledElement", "x_called")]);
}

/// Ids of what the writer makes one for are kept when something names them, and any other is none.
#[test]
fn an_id_that_the_writer_makes_anew_waits_for_a_name() {
    let timer = r#"<startEvent id="s"><timerEventDefinition id="x"/></startEvent>"#;
    assert_eq!(found_of(timer, Of::Definition { n: 1, kind: crate::model::Trigger::Timer }), [kept("id", "x")]);
    assert_eq!(found(r#"<task id="x"/>"#), Vec::new());
    assert_eq!(found_of(r#"<globalTask id="x"/>"#, Of::Behind), [kept("id", "x")]);
}

/// A value of another form is left out, and so is a child that the schema lets stand once and that stands twice.
#[test]
fn what_the_schema_does_not_know_is_left_out_alone() {
    let body = r#"<task id="x" startQuantity="two" completionQuantity="2"/>"#;
    assert_eq!(found(body), [("startQuantity".to_owned(), None), kept("completionQuantity", "2")]);
    let timer = r#"<timerEventDefinition id="x"><timeDate>one</timeDate><timeCycle>two</timeCycle></timerEventDefinition>"#;
    let found = found_of(timer, Of::Definition { n: 1, kind: crate::model::Trigger::Timer });
    assert_eq!(found[1..], [kept("timeDate", "bpmn:timeDate=one"), ("timeCycle".to_owned(), None)]);
}

/// A word in a default namespace that is neither the model's nor the file's gets a prefix.
#[test]
fn a_word_of_the_default_namespace_gets_a_prefix() {
    let root = r#"<b:definitions xmlns:b="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns="urn:words"><b:conditionExpression id="x" evaluatesToTypeRef="flag">so</b:conditionExpression></b:definitions>"#;
    let root = parse(root.as_bytes()).unwrap();
    let mut reader = reader(&root, None);
    reader.names.enter(&root);
    let el = root.elements().next().unwrap();
    reader.names.enter(el);
    let details = reader.details(el, Of::Condition, "").unwrap();
    let said = details.iter().find(|detail| detail.name == "evaluatesToTypeRef").and_then(|detail| detail.says.as_ref());
    let Some(Says::Attribute { value, declarations }) = said else { panic!("the word is kept") };
    assert_eq!((value.as_str(), declarations.as_slice()), ("ns1:flag", [("xmlns:ns1".to_owned(), "urn:words".to_owned())].as_slice()));
}

/// The prefix `bpmn` is that of the model in every detail, so one that needs it for something else is left out.
#[test]
fn a_detail_that_needs_the_prefix_of_the_model_for_another_namespace_is_left_out() {
    let body = |word: &str| format!(r#"<task id="x" xmlns:bpmn="urn:other"><property id="p" name="{word}"/></task>"#);
    assert_eq!(found(&body("bpmn:so")), [("property".to_owned(), None)]);
    assert_eq!(found(&body("so")).len(), 1);
    assert!(found(&body("so"))[0].1.is_some());
}

/// A role, an input and a set that the writer makes from the drawing are no details, and any other is.
#[test]
fn what_the_writer_makes_by_itself_is_no_detail() {
    let role = |kind: &str, name: &str, more: &str| {
        format!(r#"<resource id="r" name="Clerk"/><task id="x"><{kind} id="o" name="{name}"><resourceRef>r</resourceRef>{more}</{kind}></task>"#)
    };
    assert_eq!(names(&role("performer", "Responsible", "")), Vec::<String>::new());
    assert_eq!(names(&role("resourceRole", "Consulted", "")), Vec::<String>::new());
    assert_eq!(names(&role("potentialOwner", "team", "")), ["potentialOwner"]);
    assert_eq!(names(&role("performer", "Clerks", "")), ["performer"]);
    let input = |port: &str| {
        format!(
            r#"<task id="x"><ioSpecification id="io"><dataInput id="{port}"/><inputSet><dataInputRefs>{port}</dataInputRefs></inputSet><outputSet/>
            </ioSpecification><dataInputAssociation id="A"><sourceRef>d</sourceRef><targetRef>{port}</targetRef></dataInputAssociation></task>
            <dataObjectReference id="d"/>"#
        )
    };
    let unless = |port: &str| {
        with_reader(&input(port), |reader, el| {
            reader.details(el, Of::Element, "").unwrap().iter().map(|detail| detail.unless).next() == Some(Unless::Made)
        })
    };
    assert_eq!([unless("A_port"), unless("A_port_1"), unless("In1")], [true, true, false]);
}

/// A text whose plain form loses something of it is kept in its own.
#[test]
fn a_rich_text_is_a_detail_and_a_plain_one_is_none() {
    let rich = r#"<documentation textFormat="text/html"><p xmlns="http://www.w3.org/1999/xhtml">Call</p></documentation>"#;
    let two = "<documentation>One</documentation><documentation>Two</documentation>";
    assert_eq!(names(&format!(r#"<task id="x">{rich}</task>"#)), ["documentation"]);
    assert_eq!(names(&format!(r#"<task id="x">{two}</task>"#)), ["documentation", "documentation"]);
    assert_eq!(names(r#"<textAnnotation id="x" textFormat="text/html"><text>So</text></textAnnotation>"#), ["textFormat", "text"]);
}

/// A data object is a detail of its process while no reference and no shape names it.
#[test]
fn a_data_object_that_nothing_shows_is_a_detail_of_its_process() {
    let body = |of: &str| format!(r#"<process id="x"><dataObject id="d" name="Sum"/><dataObjectReference id="r" dataObjectRef="{of}"/></process>"#);
    assert_eq!(names(&body("e")), ["dataObject"]);
    assert_eq!(names(&body("d")), Vec::<String>::new());
}

/// A lane of lanes has no figure, so what stands on it is counted and not kept.
#[test]
fn what_has_no_figure_is_counted_in_silence() {
    let count = |body: &str| {
        with_reader(body, |reader, el| {
            reader.pass_over(el, el.local()).unwrap();
            reader.raw.passed_over
        })
    };
    assert_eq!(count(r#"<laneSet id="x" name="Outer"/>"#), 1);
    assert_eq!(count(r#"<lane id="x" name="Sales"/>"#), 0);
}

/// A value leaves the `xsi:type` out of its copy, for its place already says what type it is.
#[test]
fn a_value_does_not_keep_a_type_of_its_own() {
    let body = r#"<resource id="r" name="Clerk"/><task id="x"><potentialOwner id="o" name="team"><resourceRef xsi:type="xsd:QName">r</resourceRef></potentialOwner></task>"#;
    let attrs = with_reader(body, |reader, el| {
        let details = reader.details(el, Of::Element, "").unwrap();
        let owner = details.iter().find(|detail| detail.name == "potentialOwner").unwrap_or_else(|| panic!("the role is a detail"));
        let Some(Says::Child(child)) = &owner.says else { panic!("the role is kept") };
        let reference = child.elements().find(|inner| inner.local() == "resourceRef").unwrap_or_else(|| panic!("the reference is kept"));
        reference.attrs.clone()
    });
    assert!(!attrs.iter().any(|(name, _)| name == "xsi:type"), "{attrs:?}");
}
