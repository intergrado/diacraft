use std::sync::Arc;

use diacraft_bpmn::model::{NamedRoot, Of, Part, RootRef, Settings};
use diacraft_bpmn::write::model::{File, Key, Resource};
use diacraft_container::xml::{El, Node, parse};

use super::holders;
use super::part::{self, Shown, Texts};

/// What of `part` stays where `shown` says it stands.
fn fit(part: &Part, shown: &Shown<'_>, settings: bool) -> Option<(Part, bool)> {
    part::fit(part, part::facts(&Texts::of(part), shown), settings)
}

/// The details that the attributes and the elements of `text`, an element called `details`, are.
fn details(text: &str) -> El {
    parse(text.as_bytes()).unwrap()
}

/// A part `of` an element read from `was`, with the details of `text`.
fn part(of: Of, was: Option<&str>, text: &str) -> Part {
    Part { details: Some(details(text)), was: was.map(Into::into), ..Part::new(of) }
}

fn on(activity: &'static str) -> Shown<'static> {
    Shown { activity: Some(activity), ..Shown::default() }
}

/// The names of the attributes of the details that `part` keeps on an element that `shown` tells of, and whether one is told to be left out.
fn kept(part: &Part, shown: &Shown<'_>) -> (Vec<String>, bool) {
    let (less, told) = fit(part, shown, true).unwrap_or_else(|| (part.clone(), false));
    let names = less.details.iter().flat_map(|details| details.attrs.iter().map(|(name, _)| name.clone())).collect();
    (names, told)
}

/// The names of the children of the details that stay, and whether one is told.
fn children(part: &Part, shown: &Shown<'_>) -> (Vec<String>, bool) {
    let (less, told) = fit(part, shown, true).unwrap_or_else(|| (part.clone(), false));
    let names = less.details.iter().flat_map(|details| details.elements().map(|child| child.local().to_owned())).collect();
    (names, told)
}

/// What a call of a service says means the same on the tasks that call, and on no other.
#[test]
fn an_implementation_stays_among_the_activities_that_mean_it_the_same() {
    let service = part(Of::Element, Some("serviceTask"), r#"<details implementation="urn:x" operationRef="Op"/>"#);
    for now in ["serviceTask", "sendTask", "receiveTask"] {
        assert_eq!(kept(&service, &on(now)), (vec!["implementation".to_owned(), "operationRef".to_owned()], false), "{now}");
    }
    for now in ["userTask", "businessRuleTask", "callActivity"] {
        assert_eq!(kept(&service, &on(now)), (Vec::new(), true), "{now}");
    }
    let user = part(Of::Element, Some("userTask"), r#"<details implementation="urn:x"/>"#);
    assert!(!kept(&user, &on("userTask")).1);
    assert!(kept(&user, &on("businessRuleTask")).1);
    let receive = part(Of::Element, Some("receiveTask"), r#"<details messageRef="M"/>"#);
    assert!(!kept(&receive, &on("sendTask")).1);
    assert!(kept(&receive, &on("serviceTask")).1);
}

#[test]
fn a_word_that_is_no_element_is_as_if_it_were_not_there() {
    for was in [Some("acme"), None] {
        let script = part(Of::Element, was, r#"<details scriptFormat="text/x" isForCompensation="true"/>"#);
        assert_eq!(kept(&script, &on("scriptTask")), (vec!["isForCompensation".to_owned()], true), "{was:?}");
    }
}

/// The name that the file gave beside the drawing's gives way when the drawing says another one, without a word.
#[test]
fn a_name_gives_way_to_another_of_the_drawing_in_silence() {
    let mut process = part(Of::Process, None, r#"<details name="Ship an order" isExecutable="true"/>"#);
    process.beside = Some("Page-1".into());
    let as_before = Shown { name: "Page-1", ..Shown::default() };
    assert_eq!(fit(&process, &as_before, true), None);
    let renamed = Shown { name: "Returns", ..Shown::default() };
    assert_eq!(kept(&process, &renamed), (vec!["isExecutable".to_owned()], false));
}

/// The form of the notes with markup stays while its text is the drawing's.
#[test]
fn a_rich_note_stays_while_its_text_is_the_drawings() {
    let text = r#"<details><bpmn:documentation textFormat="text/html"><p>Call <b>first</b></p></bpmn:documentation></details>"#;
    let task = part(Of::Element, Some("task"), text);
    let unchanged = Shown { documentation: "Call first", ..on("task") };
    assert_eq!(fit(&task, &unchanged, true), None);
    for documentation in ["Call later", ""] {
        let changed = Shown { documentation, ..on("task") };
        assert_eq!(children(&task, &changed), (Vec::new(), true), "{documentation:?}");
    }
}

#[test]
fn two_notes_are_one_text_with_a_line_end() {
    let text = "<details><bpmn:documentation>One</bpmn:documentation><bpmn:documentation>Two</bpmn:documentation></details>";
    let task = part(Of::Element, Some("task"), text);
    assert_eq!(fit(&task, &Shown { documentation: "One\nTwo", ..on("task") }, true), None);
    assert!(children(&task, &Shown { documentation: "One", ..on("task") }).1);
}

#[test]
fn a_script_goes_when_the_drawing_says_another() {
    let script = part(Of::Element, Some("scriptTask"), "<details><bpmn:script><a>x()</a></bpmn:script></details>");
    assert_eq!(fit(&script, &Shown { words: Some("x()"), ..on("scriptTask") }, true), None);
    assert_eq!(children(&script, &Shown { words: Some("y()"), ..on("scriptTask") }), (Vec::new(), true));
}

/// Who does the work and what goes in and out mean the same on every kind of activity, and so does what a line says of its data.
#[test]
fn roles_and_data_stay_whatever_the_activity_becomes() {
    let text = "<details><bpmn:ioSpecification/><bpmn:property/><bpmn:dataInputAssociation/><bpmn:potentialOwner/></details>";
    let task = part(Of::Element, Some("task"), text);
    for now in ["task", "userTask", "callActivity", "subProcess"] {
        assert_eq!(fit(&task, &on(now), true), None, "{now}");
    }
    let line = "<details><bpmn:sourceRef>In</bpmn:sourceRef><bpmn:transformation/><bpmn:assignment/></details>";
    assert_eq!(fit(&part(Of::Element, Some("dataInputAssociation"), line), &Shown::default(), true), None);
}

/// What an entry holds of a global task goes back while the activity calls one of that type. Else it is left out and told, and so is what the activity called.
#[test]
fn a_global_task_stays_while_the_activity_calls_one_of_its_type() {
    let held = Some("globalUserTask");
    let task = part(Of::Behind, held, r#"<details id="G" name="Check"><bpmn:ioSpecification/></details>"#);
    let call = part(Of::Element, Some("callActivity"), r#"<details calledElement="G" startQuantity="2"/>"#);
    let calling = |called| Shown { called, held, ..on("callActivity") };
    assert_eq!((fit(&task, &calling(held), true), fit(&call, &calling(held), true)), (None, None));
    for called in [Some("globalScriptTask"), Some("globalTask"), None] {
        let (less, told) = fit(&task, &calling(called), true).unwrap();
        assert_eq!((less, told), (Part::new(Of::Behind), true), "{called:?}");
        assert_eq!(kept(&call, &calling(called)), (vec!["startQuantity".to_owned()], true), "{called:?}");
    }
    // What a call of another file's element says has no global task beside it.
    assert_eq!(fit(&call, &Shown { called: None, ..on("callActivity") }, true), None);
    // The object behind a reference is no global task.
    let object = part(Of::Behind, Some("dataObject"), r#"<details name="Order"/>"#);
    assert_eq!(fit(&object, &calling(None), true), None);
}

/// What other programs have on a global task that the activity no longer calls stays with the writer, which tells of it.
#[test]
fn the_settings_of_a_global_task_that_is_not_called_are_the_writers_to_tell_of() {
    let mut task = part(Of::Behind, Some("globalUserTask"), r#"<details id="G"/>"#);
    task.attributes = vec![("acme:on".to_owned(), "x".to_owned())];
    let shown = Shown { held: Some("globalUserTask"), ..on("callActivity") };
    let (less, told) = fit(&task, &shown, true).unwrap();
    assert_eq!((less.attributes.len(), less.details, less.was, told), (1, None, None, true));
    let (less, told) = fit(&task, &shown, false).unwrap();
    assert_eq!((less, told), (Part::new(Of::Behind), true));
}

/// Without the settings the details stay, and what other programs wrote inside them goes.
#[test]
fn without_settings_a_detail_loses_what_another_program_has_in_it() {
    let text = concat!(
        r#"<details acme:a="1" xsi:type="t"><bpmn:timerEventDefinition><bpmn:timeDate acme:zone="UTC" id="d">"#,
        r#"<bpmn:extensionElements><acme:x/></bpmn:extensionElements>now</bpmn:timeDate></bpmn:timerEventDefinition></details>"#
    );
    let mut timer = part(Of::Element, None, text);
    timer.attributes = vec![("acme:on".to_owned(), "x".to_owned())];
    let (less, told) = fit(&timer, &Shown::default(), false).unwrap();
    assert!(!told && less.attributes.is_empty());
    let details = less.details.unwrap();
    assert_eq!(details.attrs, vec![("xsi:type".to_owned(), "t".to_owned())]);
    let Some(Node::El(definition)) = details.children.first() else { panic!("{details:?}") };
    let date = definition.elements().next().unwrap();
    assert_eq!(date.attrs, vec![("id".to_owned(), "d".to_owned())]);
    assert_eq!(date.children, vec![Node::Text("now".to_owned())]);
}

#[test]
fn a_part_that_says_nothing_and_needs_no_change_is_left_as_it_is() {
    let empty = Part::new(Of::Element);
    assert_eq!(fit(&empty, &Shown::default(), true), None);
    assert_eq!(fit(&empty, &Shown::default(), false), None);
}

/// An entry of `count` parts, each with a name that was kept beside another one.
fn entry_of(count: usize) -> Arc<Settings> {
    let named = |at: usize| Part { beside: Some(format!("n{at}").into()), ..part(Of::Element, None, r#"<details name="x" isClosed="true"/>"#) };
    Arc::new(Settings { parts: (0..count).map(named).collect(), ..Settings::default() })
}

/// Fits a file whose resources, numbered from 0 and called `names`, all name `entry`. → what each of them has after, and those that are told of.
fn fitted(names: &[String], entry: &Arc<Settings>) -> (Vec<Arc<Settings>>, Vec<Key>) {
    let resource = |(number, name): (u32, &String)| Resource {
        key: Key::Resource(number),
        name: name.as_str().into(),
        is_entity: false,
        settings: Arc::clone(entry),
    };
    let mut file = File { resources: (0..).zip(names).map(resource).collect(), ..File::default() };
    let mut lost = Vec::new();
    holders::fit(&mut file, true, &mut lost).unwrap();
    (file.resources.into_iter().map(|resource| resource.settings).collect(), lost)
}

/// Many shapes may name one entry. They share what is made of it, and no more forms of it are made than shapes of BPMN can differ in: those past them lose their details, which is told.
#[test]
fn holders_of_one_entry_share_what_is_made_of_it() {
    // As many parts as an entry is fitted with: each of the first resources has the name beside one of them, the next stands like none, and the last two like the first.
    let names: Vec<String> = (0..64).map(|at| format!("n{at}")).chain(["other", "n0", "n0"].map(str::to_owned)).collect();
    let (made, lost) = fitted(&names, &entry_of(64));
    assert_eq!(lost, [Key::Resource(64)]);
    assert!(Arc::ptr_eq(&made[0], &made[65]) && Arc::ptr_eq(&made[0], &made[66]));
    assert!(made[64].parts.is_empty());
    assert_eq!(made[0].parts.len(), 64);
}

#[test]
fn an_entry_of_more_parts_than_a_holder_has_gives_no_detail() {
    let (made, lost) = fitted(&["n0".to_owned(), "n1".to_owned()], &entry_of(65));
    assert_eq!(lost, [Key::Resource(0), Key::Resource(1)]);
    assert!(Arc::ptr_eq(&made[0], &made[1]) && made[0].parts.is_empty());
}

/// What a copy takes counts the names too, so an entry of very many is copied no further than the most that is copied.
#[test]
fn an_entry_of_many_names_is_copied_no_further_than_the_most_that_is_copied() {
    let names = (0..20_000).map(|at| NamedRoot { id: format!("R{at}").into(), root: RootRef::Place(at) }).collect();
    let entry = Arc::new(Settings { names, ..Settings::clone(&entry_of(40)) });
    let called: Vec<String> = (0..40).map(|at| format!("n{at}")).collect();
    let (made, lost) = fitted(&called, &entry);
    assert!(!lost.is_empty() && lost.len() < 40, "{}", lost.len());
    assert_eq!(lost.last(), Some(&Key::Resource(39)));
    assert!(made[0].parts.len() == 40 && made[39].parts.is_empty());
}

/// A part of one element that holds settings of other programs and no detail.
fn setting(at: usize) -> Part {
    let attributes = vec![("xmlns:acme".to_owned(), "urn:example:acme".to_owned()), ("acme:on".to_owned(), at.to_string())];
    Part { attributes, ..Part::new(Of::Element) }
}

/// An entry of `count` parts of settings of other programs, and no detail.
fn settings_entry_of(count: usize) -> Arc<Settings> {
    Arc::new(Settings { parts: (0..count).map(setting).collect(), ..Settings::default() })
}

#[test]
fn an_entry_of_more_parts_with_no_detail_tells_of_none() {
    let entry = settings_entry_of(65);
    let (made, lost) = fitted(&["n0".to_owned()], &entry);
    assert_eq!(lost, []);
    assert!(Arc::ptr_eq(&made[0], &entry));
    assert_eq!(made[0].parts.len(), 65);
}

#[test]
fn an_entry_of_more_parts_tells_of_a_detail_in_the_last_one() {
    let mut parts: Vec<Part> = (0..64).map(setting).collect();
    parts.push(part(Of::Element, None, r#"<details name="x"/>"#));
    let entry = Arc::new(Settings { parts, ..Settings::default() });
    let (made, lost) = fitted(&["n0".to_owned()], &entry);
    assert_eq!(lost, [Key::Resource(0)]);
    assert!(made[0].parts.iter().all(|one| one.details.is_none()));
}

#[test]
fn an_entry_with_no_detail_past_the_most_forms_tells_of_none() {
    let parts = (0..64).map(|at| Part { beside: Some(format!("n{at}").into()), ..setting(at) }).collect();
    let entry = Arc::new(Settings { parts, ..Settings::default() });
    let names: Vec<String> = (0..64).map(|at| format!("n{at}")).chain(["other".to_owned()]).collect();
    let (made, lost) = fitted(&names, &entry);
    assert_eq!(lost, []);
    assert!(made.iter().all(|one| Arc::ptr_eq(one, &entry)));
}

#[test]
fn an_entry_of_as_many_parts_as_are_fitted_with_no_detail_stands_as_it_is() {
    let entry = settings_entry_of(64);
    let (made, lost) = fitted(&["n0".to_owned(), "other".to_owned()], &entry);
    assert_eq!(lost, []);
    assert!(Arc::ptr_eq(&made[0], &entry) && Arc::ptr_eq(&made[1], &entry));
    assert_eq!(made[0].parts.len(), 64);
}
