//! Each reference that may lead to a root element, once to one that is kept and once to none.

use super::*;

const CASES: &[Case] = &[
    Case {
        name: "itemSubjectRef",
        on: On::Process,
        details: r#"<bpmn:property id="P" itemSubjectRef="REF"/>"#,
        kind: "itemDefinition",
        is_all: false,
    },
    Case { name: "itemRef", on: On::Root, details: r#"<bpmn:message id="M" itemRef="REF"/>"#, kind: "itemDefinition", is_all: false },
    Case { name: "messageRef", on: On::Definition(Trigger::Message), details: r#"messageRef="REF""#, kind: "message", is_all: true },
    Case { name: "messageRef", on: On::Task(Task::Send), details: r#"messageRef="REF""#, kind: "message", is_all: true },
    Case { name: "signalRef", on: On::Definition(Trigger::Signal), details: r#"signalRef="REF""#, kind: "signal", is_all: true },
    Case { name: "errorRef", on: On::Definition(Trigger::Error), details: r#"errorRef="REF""#, kind: "error", is_all: true },
    Case { name: "escalationRef", on: On::Definition(Trigger::Escalation), details: r#"escalationRef="REF""#, kind: "escalation", is_all: true },
    Case { name: "endPointRef", on: On::Participant, details: "<bpmn:endPointRef>REF</bpmn:endPointRef>", kind: "endPoint", is_all: true },
    Case { name: "interfaceRef", on: On::Participant, details: "<bpmn:interfaceRef>REF</bpmn:interfaceRef>", kind: "interface", is_all: true },
    Case {
        name: "supportedInterfaceRef",
        on: On::Process,
        details: "<bpmn:supportedInterfaceRef>REF</bpmn:supportedInterfaceRef>",
        kind: "interface",
        is_all: true,
    },
    Case { name: "operationRef", on: On::Task(Task::Service), details: r#"operationRef="REF""#, kind: "operation", is_all: true },
    Case {
        name: "operationRef",
        on: On::Definition(Trigger::Message),
        details: "<bpmn:operationRef>REF</bpmn:operationRef>",
        kind: "operation",
        is_all: true,
    },
    Case {
        name: "correlationPropertyRef",
        on: On::Process,
        details: r#"<bpmn:correlationSubscription correlationKeyRef="Key"><bpmn:correlationPropertyBinding correlationPropertyRef="REF"><bpmn:dataPath>x</bpmn:dataPath></bpmn:correlationPropertyBinding></bpmn:correlationSubscription>"#,
        kind: "correlationProperty",
        is_all: false,
    },
    Case {
        name: "eventDefinitionRef",
        on: On::Event,
        details: "<bpmn:eventDefinitionRef>REF</bpmn:eventDefinitionRef>",
        kind: "timerEventDefinition",
        is_all: true,
    },
];

/// The words that may name a type of the file, and may name one of another.
const OPEN: &[(&str, On, &str)] = &[
    ("structureRef", On::Root, r#"<bpmn:signal id="M" structureRef="REF"/>"#),
    (
        "type",
        On::Root,
        r#"<bpmn:correlationProperty id="M" type="REF"><bpmn:correlationPropertyRetrievalExpression messageRef="Known"><bpmn:messagePath>x</bpmn:messagePath></bpmn:correlationPropertyRetrievalExpression></bpmn:correlationProperty>"#,
    ),
    (
        "evaluatesToTypeRef",
        On::Definition(Trigger::Conditional),
        r#"<bpmn:condition xsi:type="bpmn:tFormalExpression" evaluatesToTypeRef="REF">x</bpmn:condition>"#,
    ),
];

/// Where a reference stands: on what, and its details, in which `REF` stands for the word that names.
struct Case {
    name: &'static str,
    on: On,
    details: &'static str,
    /// The kind of root element that it names.
    kind: &'static str,
    /// Whether its holder has nothing else of it when it names nothing.
    is_all: bool,
}

/// The element that has the details.
#[derive(Clone, Copy)]
enum On {
    Definition(Trigger),
    Event,
    Task(Task),
    Process,
    Participant,
    /// Another root element, which the document has.
    Root,
}

/// The root element of the kind `kind` that `REF` names.
fn named(kind: &str) -> String {
    match kind {
        "interface" | "operation" => {
            let (interface, operation) = if kind == "interface" { ("Named", "Op") } else { ("I", "Named") };
            format!("<bpmn:interface id=\"{interface}\" name=\"i\"><bpmn:operation id=\"{operation}\" name=\"o\"><bpmn:inMessageRef>Known</bpmn:inMessageRef></bpmn:operation></bpmn:interface>")
        }
        "correlationProperty" => {
            r#"<bpmn:correlationProperty id="Named"><bpmn:correlationPropertyRetrievalExpression messageRef="Known"><bpmn:messagePath>x</bpmn:messagePath></bpmn:correlationPropertyRetrievalExpression></bpmn:correlationProperty>"#.to_owned()
        }
        kind => format!("<bpmn:{kind} id=\"Named\"/>"),
    }
}

/// A file with `text`, details that say `word` for `REF`, on what `on` says.
fn file_of(on: On, text: &str, word: &str, kind: &str) -> File {
    let text = text.replace("REF", word);
    let details = if text.starts_with('<') { format!("<details>{text}</details>") } else { format!("<details {text}/>") };
    let names = [(word, 0), ("Known", 1)];
    let known = rooted(r#"<bpmn:message id="Known"/>"#, &[]);
    let mut file = nodes(match on {
        On::Definition(trigger) => {
            vec![told(1, if trigger == Trigger::Conditional { Position::Intermediate } else { Position::End }, trigger, &details, &names)]
        }
        On::Event => vec![with(node(1, "", event(Position::Start, &[Trigger::Timer])), Of::Element, &details, &names)],
        On::Task(task) => vec![with(node(1, "", make::activity(Work::Task { task, script: super::text("") })), Of::Element, &details, &names)],
        On::Process | On::Participant | On::Root => vec![task(1, "")],
    });
    file.roots = vec![rooted(&named(kind), &[("Known", 1)]), known];
    match on {
        On::Process => file.pages[0].settings = held(vec![super::details(Of::Process, &details)], &names),
        On::Root => file.roots.push(of_document(&text, &names)),
        On::Participant => file = with_pool(file, held(vec![super::details(Of::Element, &details)], &names)),
        On::Definition(_) | On::Event | On::Task(_) => {}
    }
    file
}

/// `file` on a page with a pool that has `settings`, and with a key by which two messages of one talk are known.
fn with_pool(mut file: File, settings: Arc<Settings>) -> File {
    use super::super::model::{Collaboration, Participant, Plane};
    let pool = Participant { common: super::super::model::Common { settings, ..make::common(key(2), "Shop") }, process: None, is_many: false };
    let common = make::common(Key::Collaboration(1), "");
    let page = &mut file.pages[0];
    page.collaboration = Some(Collaboration { common, participants: vec![pool], flows: Vec::new(), artifacts: Vec::new(), page_rows: Vec::new() });
    page.plane = Plane::Collaboration;
    page.diagram.shapes.push(shape(key(2), (0.0, 300.0, 400.0, 60.0)));
    page.settings = held(vec![details(Of::Collaboration, r#"<details><bpmn:correlationKey id="Key"/></details>"#)], &[]);
    file
}

/// What every attribute and every element of the name `name` says in `el`.
fn said(el: &El, name: &str) -> Vec<String> {
    let mut found: Vec<String> = el.attr(name).map(str::to_owned).into_iter().collect();
    if el.is(name) {
        found.push(el.text());
    }
    found.extend(el.elements().flat_map(|child| said(child, name)));
    found
}

#[test]
fn a_reference_names_the_root_element_that_its_entry_leads_to() {
    for case in CASES {
        let mut file = file_of(case.on, case.details, "Named", case.kind);
        if case.name == "correlationPropertyRef" {
            // The key that its subscription names stands in the collaboration.
            let process = file.pages[0].settings.parts.clone();
            file = with_pool(file, Arc::default());
            let mut settings = (*file.pages[0].settings).clone();
            settings.parts.extend(process);
            settings.names = held(Vec::new(), &[("Named", 0)]).names.clone();
            file.pages[0].settings = Arc::new(settings);
        }
        let (text, told) = kept(&file);
        let root = parse(text.as_bytes()).unwrap();
        assert_eq!(said(&root, case.name).first().map(String::as_str), Some("Named"), "{}: {text}", case.name);
        assert!(by_id(&root, "Named").is(case.kind) && told.left_out.is_empty(), "{}: {told:?}", case.name);
    }
}

#[test]
fn a_reference_to_nothing_is_left_out_and_told() {
    for case in CASES {
        // The entry leads to a root element of the right kind, but not under the id that the reference says.
        let mut file = file_of(case.on, case.details, "s3cret", case.kind);
        let holder = match case.on {
            On::Definition(_) | On::Event | On::Task(_) => key(1),
            On::Process => Key::Diagram(1),
            On::Participant => key(2),
            On::Root => Key::Definitions,
        };
        let (text, told) = kept(&file);
        let root = parse(text.as_bytes()).unwrap();
        assert!(said(&root, case.name).iter().all(|word| word != "s3cret") && !text.contains("s3cret"), "{}: {text}", case.name);
        assert_eq!(told.left_out, [holder], "{}", case.name);
        assert!(!case.is_all || told.written == u64::from(matches!(case.on, On::Participant)), "{}: {told:?}", case.name);
        // One of another kind is none either.
        let other = if case.kind == "message" { "signal" } else { "message" };
        file = file_of(case.on, case.details, "Named", other);
        assert_eq!(kept(&file).1.left_out, [holder], "{} to a {other}", case.name);
    }
}

#[test]
fn a_word_that_may_name_a_type_names_one_of_the_file_or_stays_as_it_is() {
    for (name, on, text) in OPEN {
        for word in ["Named", "Elsewhere"] {
            let mut file = file_of(*on, text, word, "itemDefinition");
            if word == "Elsewhere" {
                file.roots[0] = rooted(r#"<bpmn:itemDefinition id="Named"/>"#, &[]);
            }
            let (text, told) = kept(&file);
            assert_eq!(said(&parse(text.as_bytes()).unwrap(), name), [word], "{name}: {text}");
            assert!(told.left_out.is_empty(), "{name}: {told:?}");
            assert_eq!(text.contains("<bpmn:itemDefinition id=\"Named\"/>"), word == "Named", "{name}: {text}");
        }
    }
}

#[test]
fn a_reference_with_the_prefix_of_another_namespace_is_kept_as_it_is() {
    let step = with(
        node(1, "", make::activity(Work::Task { task: Task::Send, script: text("") })),
        Of::Element,
        r#"<details xmlns:o="urn:other" messageRef="o:Msg"/>"#,
        &[],
    );
    let (text, told) = kept(&nodes(vec![step]));
    assert!(text.contains(" xmlns:o=\"urn:other\"") && text.contains(" messageRef=\"o:Msg\""));
    assert_eq!(told, Details { written: 1, left_out: Vec::new() });
}
