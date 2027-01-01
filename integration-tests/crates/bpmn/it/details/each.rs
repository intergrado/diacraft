//! One file for each detail that the table of the schema has, made from the table: an element with that one detail, and what holds it.

use diacraft_bpmn::Drawing;
use diacraft_bpmn::model::{Of, Settings, Trigger};
use diacraft_bpmn::notes::class;
use diacraft_bpmn::schema::{Child, Content, Element, Form, Holds, Kind, element};

use super::{file, kept, link, names, node, noted, only, read};

/// An element of each kind that a reference may lead to, called after the kind, and in the file behind what is looked at.
const KINDS: &str = r#"<itemDefinition id="Item" structureRef="xsd:int"/><message id="Message" name="m"/><error id="Error" name="e"/>
    <signal id="Signal" name="s"/><escalation id="Escalation" name="e"/><endPoint id="EndPoint"><documentation>d</documentation></endPoint>
    <interface id="Interface" name="i"><operation id="Operation" name="o"><inMessageRef>Message</inMessageRef></operation></interface>
    <correlationProperty id="CorrelationProperty"><correlationPropertyRetrievalExpression messageRef="Message"><messagePath>m</messagePath>
    </correlationPropertyRetrievalExpression></correlationProperty><timerEventDefinition id="EventDefinition"><timeDate>d</timeDate></timerEventDefinition>
    <linkEventDefinition id="LinkDefinition" name="l"/><resource id="Resource" name="r"><resourceParameter id="ResourceParameter" name="p"/></resource>
    <collaboration id="Collaboration"><participant id="Participant"/><messageFlow id="MessageFlow" sourceRef="Participant" targetRef="Activity"/>
    <correlationKey id="CorrelationKey" name="k"/></collaboration>
    <process id="Process"><task id="Activity"/><property id="Data" name="d"/></process>"#;

const ACTIVITIES: [&str; 12] = [
    "adHocSubProcess",
    "businessRuleTask",
    "callActivity",
    "manualTask",
    "receiveTask",
    "scriptTask",
    "sendTask",
    "serviceTask",
    "subProcess",
    "task",
    "transaction",
    "userTask",
];

const NODES: [&str; 11] = [
    "complexGateway",
    "dataObjectReference",
    "dataStoreReference",
    "endEvent",
    "eventBasedGateway",
    "exclusiveGateway",
    "inclusiveGateway",
    "intermediateCatchEvent",
    "intermediateThrowEvent",
    "parallelGateway",
    "startEvent",
];

const GLOBAL_TASKS: [&str; 5] = ["globalBusinessRuleTask", "globalManualTask", "globalScriptTask", "globalTask", "globalUserTask"];

const DEFINITIONS: [(&str, Trigger); 10] = [
    ("cancelEventDefinition", Trigger::Cancel),
    ("compensateEventDefinition", Trigger::Compensation),
    ("conditionalEventDefinition", Trigger::Conditional),
    ("errorEventDefinition", Trigger::Error),
    ("escalationEventDefinition", Trigger::Escalation),
    ("linkEventDefinition", Trigger::Link),
    ("messageEventDefinition", Trigger::Message),
    ("signalEventDefinition", Trigger::Signal),
    ("terminateEventDefinition", Trigger::Terminate),
    ("timerEventDefinition", Trigger::Timer),
];

/// What of a drawing holds the details of an element.
#[derive(Clone, Copy, Debug)]
enum Holder {
    Page,
    /// The pool of the participant `x`.
    Pool,
    /// The pool round the lanes of the process `P`.
    Lanes,
    Lane,
    Node,
    Link,
    Resource,
    Document,
}

/// An element that has details, and where in a drawing they are.
struct Place {
    element: &'static str,
    /// What stands round it in the file, with `@` for its own attributes and `#` for its children.
    file: String,
    holder: Holder,
    of: Of,
}

impl Place {
    /// The drawing of the file in which the element has the attributes `attributes` and holds `children`.
    fn read(&self, attributes: &str, children: &str) -> Drawing {
        read(&file(&format!("{}{KINDS}", self.file.replace('@', attributes).replace('#', children))))
    }

    /// The entry in `drawing` that has the details of the element.
    fn settings<'d>(&self, drawing: &'d Drawing) -> &'d Settings {
        let pools = || drawing.pages.iter().flat_map(|page| &page.pools);
        match self.holder {
            Holder::Page => &only(drawing).settings,
            Holder::Pool => &pools().find(|pool| pool.label.id.as_ref() == "x").unwrap().settings,
            Holder::Lanes => &pools().find(|pool| pool.process.as_ref() == "P").unwrap().settings,
            Holder::Lane => &pools().flat_map(|pool| &pool.lanes).find(|lane| lane.label.id.as_ref() == "x").unwrap().settings,
            Holder::Node => &node(drawing, "x").settings,
            Holder::Link => &link(drawing, "x").settings,
            Holder::Resource => &drawing.resources[0].settings,
            Holder::Document => &drawing.settings,
        }
    }
}

/// The place of the element called `element` in the process `P`, which `holder` holds.
fn inside(element: &'static str, round: &str, holder: Holder, of: Of) -> Place {
    Place { element, file: format!(r#"<process id="P">{}</process>"#, round.replace('$', element)), holder, of }
}

/// Every element of the list of technical details but the root of the file, whose children are looked at apart.
#[expect(clippy::too_many_lines, reason = "a table of test cases")]
fn places() -> Vec<Place> {
    let place = |element, file: &str, holder, of| Place { element, file: file.to_owned(), holder, of };
    let own = |element| inside(element, r#"<$ id="x" @>#</$>"#, Holder::Node, Of::Element);
    let mut places: Vec<Place> = ACTIVITIES.into_iter().chain(NODES).chain(["textAnnotation"]).map(own).collect();
    places.extend(GLOBAL_TASKS.map(|element| {
        let called = format!(r#"<{element} id="g" @>#</{element}><process id="P"><callActivity id="x" calledElement="g"/></process>"#);
        place(element, &called, Holder::Node, Of::Behind)
    }));
    let event = r#"<intermediateCatchEvent id="x"><$ @>#</$></intermediateCatchEvent>"#;
    places.extend(DEFINITIONS.map(|(element, kind)| inside(element, event, Holder::Node, Of::Definition { n: 1, kind })));
    let shown = r#"<ioSpecification><$ id="x" name="so" @>#</$></ioSpecification>"#;
    places.extend(["dataInput", "dataOutput"].map(|element| {
        let place = inside(element, shown, Holder::Node, Of::Element);
        Place { file: format!("{}{}", place.file, super::diagram("", "P", &["x"])), ..place }
    }));
    let drawn = super::diagram("", "P", &["x"]);
    places.extend([
        place("collaboration", r#"<collaboration id="x" @>#<participant id="y"/></collaboration>"#, Holder::Page, Of::Collaboration),
        place("participant", r#"<collaboration id="C"><participant id="x" @>#</participant></collaboration>"#, Holder::Pool, Of::Element),
        place(
            "participantMultiplicity",
            r#"<collaboration id="C"><participant id="x"><participantMultiplicity @>#</participantMultiplicity></participant></collaboration>"#,
            Holder::Pool,
            Of::Multiplicity,
        ),
        place("process", r#"<process id="P" @>#<task id="y"/></process>"#, Holder::Page, Of::Process),
        inside("laneSet", r#"<$ @>#<lane id="y"/></$>"#, Holder::Lanes, Of::Lanes),
        inside("lane", r#"<laneSet><$ id="x" @>#</$></laneSet>"#, Holder::Lane, Of::Element),
        inside("boundaryEvent", r#"<task id="y"/><$ id="x" attachedToRef="y" @>#</$>"#, Holder::Node, Of::Element),
        inside("standardLoopCharacteristics", r#"<task id="x"><$ @>#</$></task>"#, Holder::Node, Of::Loop),
        inside("multiInstanceLoopCharacteristics", r#"<task id="x"><$ @>#</$></task>"#, Holder::Node, Of::Loop),
        inside("sequenceFlow", r#"<task id="y"/><task id="z"/><$ id="x" sourceRef="y" targetRef="z" @>#</$>"#, Holder::Link, Of::Element),
        inside(
            "conditionExpression",
            r#"<task id="y"/><task id="z"/><sequenceFlow id="x" sourceRef="y" targetRef="z"><$ xsi:type="tFormalExpression" @>#so</$></sequenceFlow>"#,
            Holder::Link,
            Of::Condition,
        ),
        place(
            "messageFlow",
            r#"<collaboration id="C"><participant id="y"/><participant id="z"/><messageFlow id="x" sourceRef="y" targetRef="z" @>#</messageFlow></collaboration>"#,
            Holder::Link,
            Of::Element,
        ),
        inside(
            "dataInputAssociation",
            r#"<dataObjectReference id="y"/><task id="z"><$ id="x"><sourceRef>y</sourceRef><targetRef>x_port</targetRef>#</$></task>"#,
            Holder::Link,
            Of::Element,
        ),
        inside(
            "dataOutputAssociation",
            r#"<dataObjectReference id="y"/><task id="z"><$ id="x"><sourceRef>x_port</sourceRef><targetRef>y</targetRef>#</$></task>"#,
            Holder::Link,
            Of::Element,
        ),
        // The reference has a state of its own, so that of the object is no more than a detail.
        inside(
            "dataObject",
            r#"<dataObjectReference id="x" dataObjectRef="y"><dataState name="new"/></dataObjectReference><$ id="y" @>#</$>"#,
            Holder::Node,
            Of::Behind,
        ),
        place(
            "dataStore",
            r#"<dataStore id="y" @>#</dataStore><process id="P"><dataStoreReference id="x" name="Stock" dataStoreRef="y"/></process>"#,
            Holder::Node,
            Of::Behind,
        ),
        place(
            "message",
            &format!(r#"<message id="x" @>#</message><process id="P"><task id="y"/></process>{drawn}"#),
            Holder::Node,
            Of::Element,
        ),
        place("resource", r#"<resource id="x" name="Clerk" @>#</resource>"#, Holder::Resource, Of::Element),
        place(
            "BPMNDiagram",
            r#"<process id="P"><task id="y"/></process><d:BPMNDiagram @><d:BPMNPlane bpmnElement="P"/></d:BPMNDiagram>"#,
            Holder::Page,
            Of::Diagram,
        ),
    ]);
    places
}

/// A value of the form `form` that is not `usual`.
fn value(form: Form, usual: Option<&str>) -> String {
    let id = |kind: Kind| if kind == Kind::Any { "Activity".to_owned() } else { format!("{kind:?}") };
    match form {
        Form::Text => "words".to_owned(),
        Form::Address => "urn:words".to_owned(),
        Form::Yes => if usual == Some("true") { "false" } else { "true" }.to_owned(),
        Form::Whole | Form::Int => "7".to_owned(),
        Form::Word(words) => words.iter().copied().find(|word| Some(*word) != usual && *word != "None").unwrap().to_owned(),
        Form::Id => "own".to_owned(),
        Form::Bare(kind) | Form::Closed(kind) | Form::Open(Some(kind)) => id(kind),
        Form::Open(None) => "Elsewhere".to_owned(),
    }
}

/// The least that a child called `name` at the place `child` says, with all that the schema asks of it.
fn least(name: &str, child: &Child) -> String {
    let Some(held) = child.element(name) else {
        let Holds::Value(form) = child.holds else { panic!("{name} is a value") };
        return format!("<{name}>{}</{name}>", value(form, None));
    };
    if name == "partitionElement" {
        // It is of a type that nothing is of itself.
        return r#"<partitionElement xsi:type="tPartnerEntity" name="words"/>"#.to_owned();
    }
    let required = held.attributes().filter(|attribute| attribute.is_required);
    let mut attributes: String = required.map(|attribute| format!(r#" {}="{}""#, attribute.name, value(attribute.form, attribute.usual))).collect();
    let mut inside: String = held.children().filter(|child| child.is_required).map(|child| least(child.names[0], child)).collect();
    if matches!(held.content, Content::Texts | Content::Words) {
        inside.push_str("words");
    }
    if attributes.is_empty() && inside.is_empty() {
        match held.attributes().find(|attribute| attribute.name != "id") {
            Some(attribute) => attributes = format!(r#" {}="{}""#, attribute.name, value(attribute.form, attribute.usual)),
            None => inside = "<documentation>words</documentation>".to_owned(),
        }
    }
    format!("<{name}{attributes}>{inside}</{name}>")
}

/// Each detail of `held` by its name, as its attribute or its child.
fn each(held: &'static Element) -> Vec<(&'static str, String, String)> {
    let attributes = held.attributes().filter(|attribute| held.detail(attribute.name).is_some()).map(|attribute| {
        // A participant that names a process of the file is the pool of it.
        let value = if attribute.name == "processRef" { "o:Elsewhere".to_owned() } else { value(attribute.form, attribute.usual) };
        (attribute.name, format!(r#"{}="{value}""#, attribute.name), String::new())
    });
    let children = held.children().flat_map(|child| child.names.iter().map(move |name| (*name, child)));
    let children = children.filter(|(name, _)| held.detail_child(name).is_some());
    attributes.chain(children.map(|(name, child)| (name, String::new(), least(name, child)))).collect()
}

/// `names` without one of each of `others`.
fn without(names: Vec<String>, others: &[String]) -> Vec<String> {
    let mut others = others.to_vec();
    let mut left = names;
    left.retain(|name| others.iter().position(|other| other == name).map(|at| others.remove(at)).is_none());
    left
}

#[test]
fn bpmndet_r3_each_detail_of_the_table_is_on_the_right_holder() {
    let mut count = 0;
    for place in places() {
        let plain = place.read("", "");
        let usual = names(place.settings(&plain), place.of);
        assert_eq!(noted(&plain, class::DETAILS_LEFT_OUT), (0, Vec::new()), "{}", place.element);
        for (name, attributes, children) in each(element(place.element).unwrap()) {
            // The two ends of a data association are in its line already.
            if matches!(name, "sourceRef" | "targetRef") {
                continue;
            }
            let what = format!("{name} of {}", place.element);
            let drawing = place.read(&attributes, &children);
            assert_eq!(without(names(place.settings(&drawing), place.of), &usual), [name], "{what}");
            assert_eq!(noted(&drawing, class::DETAILS_LEFT_OUT), (0, Vec::new()), "{what}");
            assert_eq!((kept(&drawing), drawing.passed_over), (kept(&plain) + 1, plain.passed_over), "{what}");
            count += 1;
        }
    }
    assert!(count > 250, "{count}: the table is walked");
}

/// A value whose form is not that of its type is left out, and the case names the element and the attribute.
#[test]
fn bpmndet_r24_a_value_of_another_form_is_left_out() {
    for place in places() {
        let held = element(place.element).unwrap();
        let plain = place.read("", "");
        for attribute in held.attributes().filter(|attribute| held.detail(attribute.name).is_some()) {
            if matches!(attribute.form, Form::Text | Form::Address) || attribute.name == "processRef" {
                continue;
            }
            let what = format!("{} of {}", attribute.name, place.element);
            let drawing = place.read(&format!(r#"{}="s3cret!""#, attribute.name), "");
            let (count, cases) = noted(&drawing, class::DETAILS_LEFT_OUT);
            assert_eq!((count, kept(&drawing)), (1, kept(&plain)), "{what}");
            assert!(cases.len() == 1 && cases[0].ends_with(&format!(": {}", attribute.name)), "{what}: {cases:?}");
            assert!(!super::all_words(&drawing).contains("s3cret"), "{what}");
        }
    }
}

/// The children of the root: the root elements stand apart, each once, and what is no root element is the document's.
#[test]
fn bpmndet_r3_the_root_of_the_file_gives_its_details_to_the_document() {
    let place = Place { element: "definitions", file: String::new(), holder: Holder::Document, of: Of::Element };
    let body = |inside: &str| read(&file(&format!("{inside}{KINDS}")));
    let plain = body("");
    for (name, attributes, child) in each(element("definitions").unwrap()) {
        let drawing = if child.is_empty() { read(&super::file_with(&attributes, KINDS)) } else { body(&child) };
        let found = names(place.settings(&drawing), place.of);
        if ["name", "expressionLanguage", "typeLanguage", "import", "extension", "relationship"].contains(&name) {
            assert_eq!((found, drawing.roots.len()), (vec![name.to_owned()], plain.roots.len()));
        } else {
            assert_eq!((found, drawing.roots.len()), (Vec::new(), plain.roots.len() + 1), "{name}");
            let names = names(&drawing.roots.iter().find(|root| root.id.is_empty()).unwrap().settings, Of::Root);
            assert_eq!(names, [name]);
        }
        assert_eq!((kept(&drawing), noted(&drawing, class::DETAILS_LEFT_OUT).0), (kept(&plain) + 1, 0), "{name}");
    }
}
