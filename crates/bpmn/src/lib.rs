//! Read BPMN 2.0 semantics and diagram interchange from the published OMG vocabulary.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet, btree_map::Entry};

use std::sync::Arc;

use diacraft_container::xml::{El, XmlLimits};

const MODEL: &str = "http://www.omg.org/spec/BPMN/20100524/MODEL";
const BPMNDI: &str = "http://www.omg.org/spec/BPMN/20100524/DI";
const DC: &str = "http://www.omg.org/spec/DD/20100524/DC";
const DI: &str = "http://www.omg.org/spec/DD/20100524/DI";

pub const MAX_BYTES: u64 = 4 * 1024 * 1024;
const MAX_TREE_ITEMS: usize = 32_000;
const MAX_DEPTH: usize = 32;
const MAX_NODE: usize = 1024;
const MAX_FLOW: usize = 2048;
const MAX_WAYPOINTS: usize = 16_384;
const MAX_WORDS: usize = 2_048;

pub type Point = (f64, f64);

/// A DI rectangle with its origin at the top left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug)]
pub struct Element {
    pub id: String,
    pub name: String,
    pub doc: String,
    pub kind: String,
    pub event: Option<String>,
    event_ref: Option<String>,
    pub default_flow: Option<String>,
    pub non_interrupting: bool,
    pub trigger: bool,
    pub expanded: bool,
    pub horizontal: bool,
    pub bounds: Option<Bounds>,
}

#[derive(Debug)]
pub struct Flow {
    pub id: String,
    pub name: String,
    pub doc: String,
    pub kind: String,
    pub source: String,
    pub target: String,
    pub condition: Option<String>,
    pub direction: String,
    pub waypoints: Vec<Point>,
}

#[derive(Debug, Default)]
pub struct Process {
    pub elements: Vec<Element>,
    pub flows: Vec<Flow>,
    /// Semantics or drawing items left out because they do not have a supported representation.
    pub omitted: usize,
}

#[derive(Debug)]
pub struct Error(String);

impl std::fmt::Display for Error {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(out, "BPMN: {}", self.0)
    }
}

impl std::error::Error for Error {}

fn fail(words: &str) -> Error {
    Error(words.to_owned())
}

/// Read a process diagram. All data is read locally within the size and item caps.
pub fn read(bytes: &[u8], room: u64) -> Result<Process, Error> {
    if bytes.len() as u64 > MAX_BYTES {
        return Err(fail("the file exceeds the 4 MiB XML limit"));
    }
    let size = diacraft_container::xml::parse_size(bytes);
    // Include decoding, the XML tree's character data, and the strings copied into imported records.
    let text = (bytes.len() as u64).saturating_add(size.copy_bytes).saturating_add(size.text_bytes.saturating_mul(2));
    let remaining = room.checked_sub(text).ok_or_else(|| fail("the BPMN memory budget was exceeded"))?;
    let nodes = usize::try_from(remaining / 4_096).unwrap_or(usize::MAX).min(MAX_TREE_ITEMS);
    let limits = XmlLimits { max_depth: MAX_DEPTH, max_nodes: nodes, max_attr_bytes: MAX_WORDS };
    let root = diacraft_container::xml::parse_with(bytes, &limits).map_err(|why| Error(format!("invalid or oversized XML: {why}")))?;
    let mut names = Names::default();
    names.enter(&root);
    if names.uri(&root) != MODEL || !root.is("definitions") {
        return Err(fail("expected BPMN definitions in the BPMN model namespace"));
    }
    let mut reader = Reader { target_namespace: root.attr("targetNamespace").map(str::to_owned), ..Reader::default() };
    for child in root.elements() {
        reader.visit(child, &mut names)?;
    }
    Ok(reader.finish())
}

#[derive(Default)]
struct Names<'a>(Vec<(&'a str, &'a str)>);

impl<'a> Names<'a> {
    fn enter(&mut self, el: &'a El) -> usize {
        let mark = self.0.len();
        for (key, uri) in &el.attrs {
            if key == "xmlns" {
                self.0.push(("", uri));
            } else if let Some(prefix) = key.strip_prefix("xmlns:") {
                self.0.push((prefix, uri));
            }
        }
        mark
    }

    fn uri(&self, el: &El) -> &str {
        self.binding(el.prefix()).unwrap_or_default()
    }

    fn binding(&self, sought: &str) -> Option<&str> {
        self.0.iter().rev().find(|(prefix, _)| *prefix == sought).map(|(_, uri)| *uri)
    }

    fn child_matches(&self, el: &El, uri: &str, local: &str) -> bool {
        if !el.is(local) {
            return false;
        }
        let prefix = el.prefix();
        let local = el.attrs.iter().rev().find_map(|(name, value)| {
            (if prefix.is_empty() { name == "xmlns" } else { name.strip_prefix("xmlns:") == Some(prefix) }).then_some(value.as_str())
        });
        local.unwrap_or_else(|| self.uri(el)) == uri
    }
}

#[derive(Default)]
struct Reader {
    result: Process,
    ids: BTreeSet<String>,
    shapes: BTreeMap<String, (Bounds, bool, bool)>,
    edges: BTreeMap<String, Vec<Point>>,
    points: usize,
    target_namespace: Option<String>,
    definitions: BTreeMap<String, String>,
    ports: BTreeMap<String, Arc<str>>,
}

impl Reader {
    fn visit<'a>(&mut self, el: &'a El, names: &mut Names<'a>) -> Result<(), Error> {
        let mark = names.enter(el);
        let modeled = names.uri(el) == MODEL && is_element(el.local());
        let traverse = matches!(
            (names.uri(el), el.local()),
            (MODEL, "process" | "collaboration" | "subProcess" | "adHocSubProcess" | "transaction" | "laneSet" | "childLaneSet" | "lane")
                | (BPMNDI, "BPMNDiagram" | "BPMNPlane")
        );
        match (names.uri(el), el.local()) {
            (BPMNDI, "BPMNShape") => self.shape_bounds(el, names)?,
            (BPMNDI, "BPMNEdge") => self.edge_route(el, names)?,
            (MODEL, kind) if is_element(kind) => self.element(el, names, kind)?,
            (MODEL, kind) if is_flow(kind) => self.flow(el, names, kind)?,
            (MODEL, kind) if kind.ends_with("EventDefinition") => {
                if let Some(id) = self.unique(el)? {
                    self.definitions.insert(id, kind.to_owned());
                }
            }
            (MODEL, local) if !infrastructure(local) && el.attr("id").is_some() => self.result.omitted += 1,
            _ => {}
        }
        if traverse {
            for child in el.elements() {
                if modeled && is_owned_data(child.local()) && names.child_matches(child, MODEL, child.local()) {
                    continue; // Element reading already handled the visible owner's data.
                }
                self.visit(child, names)?;
            }
        }
        names.0.truncate(mark);
        Ok(())
    }

    fn unique(&mut self, el: &El) -> Result<Option<String>, Error> {
        let Some(id) = el.attr("id").filter(|id| !id.is_empty()) else {
            self.result.omitted += 1;
            return Ok(None);
        };
        if !self.ids.insert(id.to_owned()) {
            return Err(fail("an element identifier appears more than once"));
        }
        Ok(Some(id.to_owned()))
    }

    fn element<'a>(&mut self, el: &'a El, names: &mut Names<'a>, kind: &str) -> Result<(), Error> {
        if self.result.elements.len() >= MAX_NODE {
            return Err(fail("the model has more than 1024 elements"));
        }
        let Some(id) = self.unique(el)? else { return Ok(()) };
        let documentation = self.documentation(el, names);
        let name = if kind == "textAnnotation" { child_text(el, names, "text").unwrap_or_default() } else { word(el.attr("name")) };
        let inline: Vec<_> =
            el.elements().filter(|child| child.local().ends_with("EventDefinition") && names.child_matches(child, MODEL, child.local())).collect();
        let references: Vec<_> = el.elements().filter(|child| names.child_matches(child, MODEL, "eventDefinitionRef")).collect();
        let total = inline.len() + references.len();
        let event = if total > 1 {
            Some(if el.attr("parallelMultiple") == Some("true") { "parallelMultipleEventDefinition" } else { "multipleEventDefinition" }.to_owned())
        } else {
            inline.first().map(|child| child.local().to_owned())
        };
        let event_ref = if total == 1 && event.is_none() {
            let reference = references.first().and_then(|child| self.child_reference(child, names));
            self.result.omitted += usize::from(reference.is_none());
            reference
        } else {
            None
        };
        self.owned_data(el, names, &id)?;
        self.result.elements.push(Element {
            id,
            name,
            doc: documentation,
            kind: kind.to_owned(),
            event,
            event_ref,
            default_flow: self.reference(el.attr("default"), names),
            non_interrupting: el.attr("cancelActivity") == Some("false") || el.attr("isInterrupting") == Some("false"),
            trigger: el.attr("triggeredByEvent") == Some("true") || el.attr("instantiate") == Some("true"),
            expanded: false,
            horizontal: true,
            bounds: None,
        });
        Ok(())
    }

    /// Activity/event ports are logical references; drawn associations attach to their visible owner.
    fn owned_data<'a>(&mut self, el: &'a El, names: &mut Names<'a>, id: &str) -> Result<(), Error> {
        let mut owner = None;
        for child in el.elements() {
            if !is_owned_data(child.local()) || !names.child_matches(child, MODEL, child.local()) {
                continue;
            }
            let mark = names.enter(child);
            match child.local() {
                "dataInputAssociation" | "dataOutputAssociation" => self.flow(child, names, child.local())?,
                "ioSpecification" => {
                    for port in child.elements() {
                        if is_port(port.local()) && names.child_matches(port, MODEL, port.local()) {
                            self.remember_port(port, id, &mut owner)?;
                        }
                    }
                }
                _ => self.remember_port(child, id, &mut owner)?,
            }
            names.0.truncate(mark);
        }
        Ok(())
    }

    fn remember_port(&mut self, port: &El, id: &str, owner: &mut Option<Arc<str>>) -> Result<(), Error> {
        if let Some(port_id) = self.unique(port)? {
            self.ports.insert(port_id, Arc::clone(owner.get_or_insert_with(|| Arc::from(id))));
        }
        Ok(())
    }

    fn flow<'a>(&mut self, el: &'a El, names: &mut Names<'a>, kind: &str) -> Result<(), Error> {
        if self.result.flows.len() >= MAX_FLOW {
            return Err(fail("the model has more than 2048 flows"));
        }
        let Some(id) = self.unique(el)? else { return Ok(()) };
        let mut refs = el.elements().filter(|child| names.child_matches(child, MODEL, "sourceRef"));
        let source_ref = refs.next();
        self.result.omitted += refs.count();
        let target_ref = el.elements().find(|child| names.child_matches(child, MODEL, "targetRef"));
        self.result.omitted += el
            .elements()
            .filter(|child| names.child_matches(child, MODEL, "transformation") || names.child_matches(child, MODEL, "assignment"))
            .count();
        let source = self.reference(el.attr("sourceRef"), names).or_else(|| source_ref.and_then(|child| self.child_reference(child, names)));
        let target = self.reference(el.attr("targetRef"), names).or_else(|| target_ref.and_then(|child| self.child_reference(child, names)));
        let (Some(source), Some(target)) = (source, target) else {
            self.result.omitted += 1;
            return Ok(());
        };
        let documentation = self.documentation(el, names);
        self.result.flows.push(Flow {
            id,
            name: word(el.attr("name")),
            doc: documentation,
            kind: kind.to_owned(),
            source,
            target,
            condition: child_text(el, names, "conditionExpression"),
            direction: word(el.attr("associationDirection")),
            waypoints: Vec::new(),
        });
        Ok(())
    }

    fn shape_bounds(&mut self, el: &El, names: &Names<'_>) -> Result<(), Error> {
        let Some(key) = self.reference(el.attr("bpmnElement"), names) else {
            self.result.omitted += 1;
            return Ok(());
        };
        if let Some(bounds) = el.elements().find(|child| names.child_matches(child, DC, "Bounds")).and_then(bounds) {
            if self.shapes.len() >= MAX_NODE {
                return Err(fail("the diagram has more than 1024 shape bounds"));
            }
            match self.shapes.entry(key) {
                Entry::Vacant(slot) => {
                    slot.insert((bounds, el.attr("isExpanded") == Some("true"), el.attr("isHorizontal") != Some("false")));
                }
                Entry::Occupied(_) => self.result.omitted += 1,
            }
        } else {
            self.result.omitted += 1;
        }
        Ok(())
    }

    fn edge_route(&mut self, el: &El, names: &Names<'_>) -> Result<(), Error> {
        let Some(key) = self.reference(el.attr("bpmnElement"), names) else {
            self.result.omitted += 1;
            return Ok(());
        };
        let mut points = Vec::new();
        for waypoint in el.elements().filter(|child| names.child_matches(child, DI, "waypoint")) {
            self.points += 1;
            if self.points > MAX_WAYPOINTS {
                return Err(fail("the diagram has too many waypoints"));
            }
            let Some(point) = point(waypoint) else {
                self.result.omitted += 1;
                return Ok(());
            };
            points.push(point);
        }
        if points.len() >= 2 && !self.edges.contains_key(&key) {
            self.edges.insert(key, points);
        } else {
            self.result.omitted += 1;
        }
        Ok(())
    }

    fn finish(mut self) -> Process {
        for element in &mut self.result.elements {
            if let Some(reference) = element.event_ref.take() {
                element.event = self.definitions.get(&reference).cloned();
                if element.event.is_none() {
                    self.result.omitted += 1;
                }
            }
            if let Some((bounds, expanded, horizontal)) = self.shapes.remove(&element.id) {
                element.bounds = Some(bounds);
                element.expanded = expanded;
                element.horizontal = horizontal;
            }
        }
        for flow in &mut self.result.flows {
            if is_data_association(&flow.kind) {
                for endpoint in [&mut flow.source, &mut flow.target] {
                    if let Some(owner) = self.ports.get(endpoint.as_str()) {
                        *endpoint = owner.to_string();
                    }
                }
            }
            if let Some(waypoints) = self.edges.remove(&flow.id) {
                flow.waypoints = waypoints;
            }
        }
        self.result.omitted += self.shapes.len() + self.edges.len();
        self.result
    }

    fn child_reference<'a>(&self, el: &'a El, names: &mut Names<'a>) -> Option<String> {
        let mark = names.enter(el);
        let reference = self.reference(Some(&el.text()), names);
        names.0.truncate(mark);
        reference
    }

    fn reference(&self, value: Option<&str>, names: &Names<'_>) -> Option<String> {
        let value = value?.trim();
        let token = if let Some((prefix, local)) = value.split_once(':') {
            let namespace = names.binding(prefix)?;
            if self.target_namespace.as_deref() != Some(namespace) {
                return None;
            }
            local
        } else {
            value
        };
        (!token.is_empty()).then(|| word(Some(token)))
    }

    fn documentation(&mut self, el: &El, names: &Names<'_>) -> String {
        let mut docs = el.elements().filter(|child| names.child_matches(child, MODEL, "documentation"));
        let Some(first) = docs.next() else { return String::new() };
        let text = first.text();
        let truncated = text.chars().take(MAX_WORDS + 1).count() > MAX_WORDS;
        self.result.omitted += docs.count() + usize::from(truncated);
        word(Some(&text))
    }
}

fn coordinate(el: &El, name: &str) -> Option<f64> {
    el.attr(name)?.parse::<f64>().ok().filter(|n| n.is_finite() && n.abs() <= 2_000_000.0)
}

fn point(el: &El) -> Option<Point> {
    Some((coordinate(el, "x")?, coordinate(el, "y")?))
}

fn bounds(el: &El) -> Option<Bounds> {
    let (x, y) = point(el)?;
    let (width, height) = (coordinate(el, "width")?, coordinate(el, "height")?);
    (width > 0.0 && height > 0.0).then_some(Bounds { x, y, width, height })
}

fn child_text(el: &El, names: &Names<'_>, name: &str) -> Option<String> {
    el.elements().find(|child| names.child_matches(child, MODEL, name)).map(|child| word(Some(&child.text())))
}

fn word(value: Option<&str>) -> String {
    value.unwrap_or_default().chars().take(MAX_WORDS).collect()
}

fn is_data_association(name: &str) -> bool {
    matches!(name, "dataInputAssociation" | "dataOutputAssociation")
}

fn is_port(name: &str) -> bool {
    matches!(name, "dataInput" | "dataOutput" | "property")
}

fn is_owned_data(name: &str) -> bool {
    name == "ioSpecification" || is_port(name) || is_data_association(name)
}

fn is_flow(name: &str) -> bool {
    matches!(name, "sequenceFlow" | "messageFlow" | "association") || is_data_association(name)
}

fn is_element(name: &str) -> bool {
    matches!(
        name,
        "task"
            | "userTask"
            | "serviceTask"
            | "scriptTask"
            | "manualTask"
            | "businessRuleTask"
            | "sendTask"
            | "receiveTask"
            | "subProcess"
            | "adHocSubProcess"
            | "transaction"
            | "callActivity"
            | "startEvent"
            | "endEvent"
            | "intermediateCatchEvent"
            | "intermediateThrowEvent"
            | "boundaryEvent"
            | "exclusiveGateway"
            | "inclusiveGateway"
            | "parallelGateway"
            | "complexGateway"
            | "eventBasedGateway"
            | "dataObject"
            | "dataObjectReference"
            | "dataStore"
            | "dataStoreReference"
            | "dataInput"
            | "dataOutput"
            | "textAnnotation"
            | "participant"
            | "lane"
            | "group"
    )
}

fn infrastructure(name: &str) -> bool {
    matches!(name, "process" | "collaboration" | "laneSet" | "childLaneSet" | "message" | "signal" | "error" | "escalation" | "extensionElements")
        || name.ends_with("EventDefinition")
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn model_and_di_match_across_namespace_aliases() {
        let input = br#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:d="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:c="http://www.omg.org/spec/DD/20100524/DC" xmlns:p="http://www.omg.org/spec/DD/20100524/DI">
          <process id="p"><startEvent id="start"><timerEventDefinition/></startEvent><userTask id="task" name="Inspect"><documentation>Original notes</documentation></userTask>
          <sequenceFlow id="go" sourceRef="start" targetRef="task" name="Continue"/></process>
          <d:BPMNDiagram><d:BPMNPlane bpmnElement="p">
          <d:BPMNShape bpmnElement="task"><c:Bounds x="96" y="12" width="72" height="48"/></d:BPMNShape>
          <d:BPMNEdge bpmnElement="go"><p:waypoint x="60" y="32"/><p:waypoint x="96" y="32"/></d:BPMNEdge>
          </d:BPMNPlane></d:BPMNDiagram></definitions>"#;
        let read = read(input, 16 * MAX_BYTES).unwrap();
        assert_eq!(read.omitted, 0);
        assert_eq!(read.elements[0].event.as_deref(), Some("timerEventDefinition"));
        assert_eq!(read.elements[1].doc, "Original notes");
        assert_eq!(read.elements[1].bounds.unwrap().x, 96.0);
        assert_eq!(read.flows[0].waypoints, [(60.0, 32.0), (96.0, 32.0)]);
    }

    #[test]
    fn invalid_namespace_duplicates_and_hostile_depth_are_refused() {
        assert!(read(b"<definitions xmlns=\"urn:not-bpmn\"/>", MAX_BYTES).unwrap_err().to_string().contains("expected BPMN definitions"));
        let duplicate = format!(r#"<definitions xmlns="{MODEL}"><process id="process"><task id="same"/><task id="same"/></process></definitions>"#);
        let error = read(duplicate.as_bytes(), MAX_BYTES).unwrap_err().to_string();
        assert!(error.contains("more than once"), "{error}");
        let deep = format!(r#"<definitions xmlns="{MODEL}">{}{} </definitions>"#, "<process>".repeat(100), "</process>".repeat(100));
        assert!(read(deep.as_bytes(), MAX_BYTES).unwrap_err().to_string().contains("XML"));
    }

    #[test]
    fn an_external_qname_cannot_bind_to_a_same_named_local_task() {
        let input = format!(
            r#"<definitions xmlns="{MODEL}" xmlns:v="urn:vendor" xmlns:mine="urn:mine" targetNamespace="urn:mine">
            <process id="p"><task id="a"/><task id="b"/><sequenceFlow id="good" sourceRef="mine:a" targetRef="b"/>
            <sequenceFlow id="external" sourceRef="v:a" targetRef="b"/>
            <extensionElements><task id="hidden"/></extensionElements>
            </process></definitions>"#,
        );
        let model = read(input.as_bytes(), MAX_BYTES).unwrap();
        assert_eq!(model.elements.len(), 2);
        assert_eq!(model.flows.len(), 1);
        assert_eq!(model.flows[0].id, "good");
        assert_eq!(model.omitted, 1);
    }

    #[test]
    fn activity_io_references_become_associations_to_the_visible_activity() {
        let input = format!(
            r#"<definitions xmlns="{MODEL}" targetNamespace="urn:inspection">
              <process id="p"><dataObjectReference id="sample"/><dataStoreReference id="archive"/>
              <userTask id="inspect">
                <ioSpecification><dataInput id="samplePort"/><dataOutput id="reportPort"/></ioSpecification>
                <dataInputAssociation id="take">
                  <sourceRef xmlns:q="urn:inspection">q:sample</sourceRef>
                  <targetRef>samplePort</targetRef>
                </dataInputAssociation>
                <dataOutputAssociation id="store">
                  <sourceRef>reportPort</sourceRef><sourceRef>secondReport</sourceRef><targetRef>archive</targetRef>
                </dataOutputAssociation>
              </userTask></process>
            </definitions>"#,
        );
        let model = read(input.as_bytes(), MAX_BYTES).unwrap();
        assert_eq!(model.elements.len(), 3, "activity ports are not separate shapes");
        let routes: Vec<_> = model.flows.iter().map(|flow| (flow.id.as_str(), flow.source.as_str(), flow.target.as_str())).collect();
        assert_eq!(routes, [("take", "sample", "inspect"), ("store", "inspect", "archive")]);
        assert_eq!(model.omitted, 1, "the additional source must not go unreported");
    }

    #[test]
    fn events_resolve_forward_references_and_recognize_parallel_markers() {
        let input = format!(
            r#"<definitions xmlns="{MODEL}"><process id="p"><startEvent id="single"><eventDefinitionRef>timer</eventDefinitionRef></startEvent>
            <intermediateCatchEvent id="parallel" parallelMultiple="true"><timerEventDefinition/><signalEventDefinition/></intermediateCatchEvent>
            </process><timerEventDefinition id="timer"/></definitions>"#,
        );
        let model = read(input.as_bytes(), MAX_BYTES).unwrap();
        assert_eq!(model.elements[0].event.as_deref(), Some("timerEventDefinition"));
        assert_eq!(model.elements[1].event.as_deref(), Some("parallelMultipleEventDefinition"));
        assert_eq!(model.omitted, 0);
    }
}
