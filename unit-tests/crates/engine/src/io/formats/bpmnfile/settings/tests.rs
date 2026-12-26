use diacraft_bpmn::model::{NamedRoot, Of, Part, Root, RootRef};
use diacraft_container::xml::El;

use super::*;
use crate::bpmnfile::{Imported, drawing};
use crate::solutions::process::settings::key_of;

/// A model with a pool of two lanes, a task in the first, a start event outside the pool with a message flow to it that shows its envelope, and three resources, of which the first two are
/// one.
const MODEL: &str = r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:di="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:dc="http://www.omg.org/spec/DD/20100524/DC" xmlns:d="http://www.omg.org/spec/DD/20100524/DI" id="Defs">
<resource id="R1" name="Clerk"/><resource id="R2" name="clerk"/><resource id="R3" name="Finance"/><message id="M" name="Order"/>
<collaboration id="C"><participant id="P" name="Shop" processRef="Proc"/><participant id="Q" name="Buyer"/><messageFlow id="MF" sourceRef="Q" targetRef="T" messageRef="M"/></collaboration>
<process id="Proc"><laneSet id="LS"><lane id="L1" name="Sales"><flowNodeRef>S</flowNodeRef><flowNodeRef>T</flowNodeRef></lane><lane id="L2" name="Store"/></laneSet>
<startEvent id="S"/><task id="T" name="Pay"/><sequenceFlow id="F" sourceRef="S" targetRef="T"/></process>
<di:BPMNDiagram id="Dia"><di:BPMNPlane id="Pla" bpmnElement="C">
<di:BPMNShape id="P1" bpmnElement="P" isHorizontal="true"><dc:Bounds x="0" y="200" width="600" height="200"/></di:BPMNShape>
<di:BPMNShape id="Q1" bpmnElement="Q" isHorizontal="true"><dc:Bounds x="0" y="0" width="600" height="100"/></di:BPMNShape>
<di:BPMNShape id="LA" bpmnElement="L1" isHorizontal="true"><dc:Bounds x="30" y="200" width="570" height="100"/></di:BPMNShape>
<di:BPMNShape id="LB" bpmnElement="L2" isHorizontal="true"><dc:Bounds x="30" y="300" width="570" height="100"/></di:BPMNShape>
<di:BPMNShape id="S1" bpmnElement="S"><dc:Bounds x="80" y="232" width="36" height="36"/></di:BPMNShape>
<di:BPMNShape id="T1" bpmnElement="T"><dc:Bounds x="200" y="210" width="100" height="80"/></di:BPMNShape>
<di:BPMNEdge id="F1" bpmnElement="F"><d:waypoint x="116" y="250"/><d:waypoint x="200" y="250"/></di:BPMNEdge>
<di:BPMNEdge id="MF1" bpmnElement="MF" messageVisibleKind="initiating"><d:waypoint x="250" y="100"/><d:waypoint x="250" y="210"/></di:BPMNEdge>
</di:BPMNPlane></di:BPMNDiagram></definitions>"#;

/// Settings that say `of` in an attribute.
fn saying(of: &str) -> Settings {
    let attributes = vec![("xmlns:acme".to_owned(), "urn:example:acme".to_owned()), ("acme:on".to_owned(), of.to_owned())];
    Settings { parts: vec![Part { attributes, content: Vec::new(), ..Part::new(Of::Element) }], ..Settings::default() }
}

/// What the reader says of [`MODEL`], where `give` puts settings on what it is asked for.
fn read(give: impl Fn(&str) -> Settings) -> diacraft_bpmn::Drawing {
    let mut read = diacraft_bpmn::read(MODEL.as_bytes(), 1 << 30).unwrap();
    read.settings = give("root");
    for (at, resource) in read.resources.iter_mut().enumerate() {
        resource.settings = give(&format!("resource {at}"));
    }
    for page in &mut read.pages {
        page.settings = give("page");
        for pool in &mut page.pools {
            pool.settings = give(&format!("pool {}", pool.label.name));
            for lane in &mut pool.lanes {
                lane.settings = give(&format!("lane {}", lane.label.name));
            }
        }
        for node in &mut page.nodes {
            node.settings = give(&format!("node {}", node.label.id));
        }
        for link in &mut page.links {
            link.settings = give(&format!("link {}", link.label.id));
            if let Some(envelope) = &mut link.envelope {
                envelope.settings = give("envelope");
            }
        }
    }
    read
}

/// What the settings under the key of `holder` say.
fn said(doc: &Document, holder: Holder) -> Option<String> {
    let settings = Store::of(doc).get(key_of(doc, holder)?)?;
    Some(settings.parts.first()?.attributes.last()?.1.clone())
}

/// The shape with the Shape Data `BpmnId` of `id`.
fn shape(doc: &Document, id: &str) -> Holder {
    let page = doc.pages.get(0).unwrap();
    let addr = diacraft_doc::CellAddr::in_row("Property", None, diacraft_doc::RowKey::name("BpmnId"), "Value");
    let is_it = |shape: &diacraft_doc::Shape| matches!(shape.sheet.lookup(&addr), diacraft_doc::Lookup::Found(cell) if cell.value.as_ref().is_some_and(|value| value.text() == id));
    Holder::Shape { page: page.id, id: page.shapes.walk().find(|(shape, _)| is_it(shape)).unwrap_or_else(|| panic!("no shape of {id}")).0.id }
}

#[test]
fn each_of_a_model_that_has_settings_gets_a_row_that_leads_to_them() {
    let (doc, _) = drawing(read(saying), "m.bpmn", 1 << 30).unwrap_or_else(|_| panic!("the model is drawn"));
    let page = doc.pages.get(0).unwrap().id;
    for (holder, says) in [
        (Holder::Document, "root"),
        (Holder::Resource(1), "resource 0"),
        (Holder::Resource(2), "resource 2"),
        (Holder::Page(page), "page"),
        (shape(&doc, "P"), "pool Shop"),
        (shape(&doc, "L1"), "lane Sales"),
        (shape(&doc, "L2"), "lane Store"),
        (shape(&doc, "S"), "node S"),
        (shape(&doc, "T"), "node T"),
        (shape(&doc, "F"), "link F"),
        (shape(&doc, "MF"), "link MF"),
        (shape(&doc, "M"), "envelope"),
    ] {
        assert_eq!(said(&doc, holder).as_deref(), Some(says), "{holder:?}");
    }
    assert_eq!(said(&doc, Holder::Resource(3)), None);
}

#[test]
fn a_model_without_settings_gives_no_row_and_no_data() {
    let (doc, _) = drawing(read(|_| Settings::default()), "m.bpmn", 1 << 30).unwrap_or_else(|_| panic!("the model is drawn"));
    assert!(doc.diacraft.is_none());
    let page = doc.pages.get(0).unwrap();
    let holders = page.shapes.walk().map(|(shape, _)| Holder::Shape { page: page.id, id: shape.id });
    let holders = holders.chain([Holder::Document, Holder::Page(page.id), Holder::Resource(1), Holder::Resource(2)]);
    assert_eq!(holders.filter(|holder| key_of(&doc, *holder).is_some()).count(), 0);
}

/// A technical detail that says `value` in an attribute, beside the settings of `part`.
fn detailed(value: &str, part: Part) -> Part {
    let details = El { name: "details".to_owned(), attrs: vec![("scriptFormat".to_owned(), value.to_owned())], children: Vec::new() };
    Part { details: Some(details), was: Some("scriptTask".into()), beside: Some("Page-1".into()), ..part }
}

/// A root element with the id `id` that names those at `names` among the roots.
fn root(id: &str, names: &[usize]) -> Root {
    let names = names.iter().map(|&place| NamedRoot { id: format!("R{place}").into(), root: RootRef::Place(place) }).collect();
    let details = El { name: "details".to_owned(), attrs: Vec::new(), children: vec![Node::Text(id.to_owned())] };
    Root { id: id.into(), settings: Settings { parts: vec![Part { details: Some(details), ..Part::new(Of::Root) }], names }, is_of_document: false }
}

/// The entry that the only name of `settings` leads to.
#[track_caller]
fn led_to(doc: &Document, settings: &Settings) -> Settings {
    let [NamedRoot { root: RootRef::Key(key), .. }] = &settings.names[..] else { panic!("{settings:?}") };
    Store::of(doc).get(key).unwrap_or_else(|| panic!("no entry {key}"))
}

/// The drawing holds the technical details beside what other programs say, and each name leads to the entry of its root element.
#[test]
fn the_technical_details_of_a_file_go_into_the_drawing_and_each_name_leads_to_its_root_element() {
    let alone = |_: &str| Settings {
        parts: vec![detailed("s3cret", Part::new(Of::Element))],
        names: vec![NamedRoot { id: "M".into(), root: RootRef::Place(0) }],
    };
    let mut given = read(alone);
    given.roots = vec![root("Msg", &[1]), root("Item", &[])];
    let (doc, _) = drawing(given, "m.bpmn", 1 << 30).unwrap_or_else(|_| panic!("the model is drawn"));
    let held = Store::of(&doc).get(key_of(&doc, shape(&doc, "T")).unwrap()).unwrap();
    assert_eq!(held.parts.len(), 1);
    assert!(held.parts[0].details.is_some() && held.parts[0].was.as_deref() == Some("scriptTask"));
    let message = led_to(&doc, &held);
    assert_eq!(message.parts[0].of, Of::Root);
    let item = led_to(&doc, &message);
    assert!(item.names.is_empty() && item.parts[0].of == Of::Root);
}

/// The root of a file is called after the Title, which is the name of the file. Any other name is kept beside it, whichever program wrote it.
#[test]
fn the_name_of_the_root_is_kept_unless_the_file_is_called_the_same() {
    let named = |name: &str, exporter: &str| {
        let text = MODEL.replacen(r#"id="Defs""#, &format!(r#"id="Defs" name="{name}" exporter="{exporter}""#), 1);
        diacraft_bpmn::read(text.as_bytes(), 1 << 30).unwrap()
    };
    let count = |imported: &Imported| imported.notes.iter().find(|note| note.class == class::DETAILS_KEPT).map_or(0, |note| note.count);
    for exporter in ["DiaCraft", "Another"] {
        let (doc, told) = drawing(named("Untitled", exporter), "Plan.bpmn", 1 << 30).unwrap_or_else(|_| panic!("the model is drawn"));
        let held = Store::of(&doc).get(key_of(&doc, Holder::Document).unwrap()).unwrap();
        assert_eq!((held.parts[0].details.as_ref().unwrap().attr("name"), held.parts[0].beside.as_deref()), (Some("Untitled"), Some("Plan")));
        let (doc, less) = drawing(named(" Plan", exporter), "Plan.bpmn", 1 << 30).unwrap_or_else(|_| panic!("the model is drawn"));
        assert_eq!(key_of(&doc, Holder::Document), None, "{exporter}");
        assert_eq!(count(&told), count(&less) + 1, "{exporter}");
    }
}

/// Root elements that name one another are each given an entry, and the pass ends.
#[test]
fn a_ring_of_root_elements_is_held_whole() {
    let mut given = read(|_| Settings::default());
    given.roots = vec![root("A", &[1]), root("B", &[0]), root("C", &[])];
    given.settings = Settings { parts: Vec::new(), names: vec![NamedRoot { id: "A".into(), root: RootRef::Place(0) }] };
    let (doc, _) = drawing(given, "m.bpmn", 1 << 30).unwrap_or_else(|_| panic!("the model is drawn"));
    let entries = doc.diacraft_child_as_given("bpmn_settings").map_or(0, |list| list.children.len());
    assert_eq!(entries, 4, "the document's, and one for each root");
}

#[test]
fn settings_that_the_memory_left_cannot_hold_refuse_the_file_before_a_shape_is_made() {
    let mut meter = Meter { left: 1 << 20 };
    assert!(charge_one(&Settings::default(), &mut meter).is_ok() && meter.left == 1 << 20, "nothing costs nothing");
    assert!(charge_one(&saying("x"), &mut meter).is_ok() && meter.left < 1 << 20);
    let mut meter = Meter { left: 1 << 20 };
    let detail = Settings { parts: vec![detailed("x", Part::new(Of::Element))], ..Settings::default() };
    assert!(charge_one(&detail, &mut meter).is_ok() && meter.left < 1 << 20, "a detail costs as a setting does");
    let el = El { name: "acme:big".to_owned(), attrs: Vec::new(), children: vec![Node::Text("x".repeat(1 << 20))] };
    let big = Settings { parts: vec![Part { attributes: Vec::new(), content: vec![Node::El(el)], ..Part::new(Of::Element) }], ..Settings::default() };
    assert!(charge_one(&big, &mut meter).is_err());
}
