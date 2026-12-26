//! A BPMN file opened with the simulation that another program put in it: the vectors. Where the data stands in a file and how it is joined is
//! for the tests of `crates/bpmn` and `crates/bpsim`.

mod names;
mod refused;
mod resources;

use diacraft_bpsim::{Name, Reading, Simulation, Value, read};
use diacraft_container::xml::parse;
use diacraft_doc::{CellAddr, Document, Owner, RawElement, RawNode, Resolver, RowKey, SheetRef};
use diacraft_engine::Session;
use diacraft_sheetxml::passthrough::raw_element;
use diacraft_sim::{Distribution, Level, Span, TimeUnit};
use serde_json::{Value as Json, json};

use crate::run;
use crate::support::native_common::Dir;
use crate::support::simulation::{element, named};

const DEFS: &str = r#"<bpmn:definitions xmlns:bpmn="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:bpmndi="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:dc="http://www.omg.org/spec/DD/20100524/DC" xmlns:di="http://www.omg.org/spec/DD/20100524/DI" xmlns:bpsim="http://www.bpsim.org/schemas/2.0" xmlns:acme="urn:example:acme" id="defs" targetNamespace="urn:t">"#;

/// The process that the simulation data is about: a start event, two tasks and an end event.
const PROCESS: &str = r#"<bpmn:process id="p"><bpmn:startEvent id="s"/><bpmn:task id="t2" name="Check"/><bpmn:endEvent id="e"/><bpmn:sequenceFlow id="f1" sourceRef="s" targetRef="t2"/><bpmn:sequenceFlow id="f2" sourceRef="t2" targetRef="e"/></bpmn:process>"#;

/// What the scenario holds, for the task `element`.
const V13: &str = concat!(
    r#"<bpsim:Scenario id="base" name="Base" modified="2026-01-05T08:00:00Z"><bpsim:ScenarioParameters baseTimeUnit="hour">"#,
    r#"<bpsim:Duration><bpsim:DurationParameter value="P5D"/></bpsim:Duration><bpsim:Warmup><bpsim:DurationParameter value="PT4H"/></bpsim:Warmup>"#,
    r#"</bpsim:ScenarioParameters><bpsim:ElementParameters elementRef="{element}"><bpsim:TimeParameters><bpsim:ProcessingTime>"#,
    r#"<bpsim:ResultRequest>mean</bpsim:ResultRequest><bpsim:FloatingParameter value="0.5"/><bpsim:FloatingParameter value="0.75" validFor="night"/>"#,
    r#"</bpsim:ProcessingTime></bpsim:TimeParameters><bpsim:PriorityParameters><bpsim:Priority><bpsim:NumericParameter value="2"/></bpsim:Priority>"#,
    r#"</bpsim:PriorityParameters></bpsim:ElementParameters><bpsim:Calendar id="night" name="Night">BEGIN:VCALENDAR&#10;VERSION:2.0&#10;END:VCALENDAR</bpsim:Calendar>"#,
    r#"<bpsim:VendorExtension name="acme"><acme:colour rgb="112233"/></bpsim:VendorExtension></bpsim:Scenario>"#
);

/// A drawing opened from a file, and what the open told.
struct Opened {
    s: Session,
    told: Json,
    dir: Dir,
}

impl Opened {
    fn doc(&self) -> &Document {
        self.s.document().unwrap()
    }

    /// The simulation of the drawing.
    fn simulation(&self) -> Simulation {
        simulation_of(self.doc()).unwrap_or_else(|| panic!("no simulation: {}", self.told))
    }

    /// The key of the shape that is the element `id` of the file, on the page with the tab `tab`.
    fn key(&self, tab: usize, id: &str) -> String {
        let (doc, row) = (self.doc(), CellAddr::in_row("Property", None, RowKey::name("BpmnId"), "Value"));
        let page = doc.pages.get(tab).unwrap();
        let is_of = |shape: &u32| {
            let found = Resolver::new(doc).resolve(&SheetRef::Shape(doc.find_shape(Owner::Page(page.id), *shape).unwrap()), &row);
            found.and_then(|found| found.value.cell.and_then(|cell| cell.value.clone())).is_some_and(|value| value.text() == id)
        };
        let shape = page.shapes.iter().map(|shape| shape.id).find(is_of).unwrap_or_else(|| panic!("no shape is {id}"));
        format!("p{}.s{shape}", page.id)
    }

    /// The count and the first cases of `class`.
    fn noted(&self, class: &str) -> (u64, Vec<&str>) {
        let notes = self.told["imported"]["notes"].as_array().unwrap();
        let note = notes.iter().find(|note| note["class"] == class);
        note.map_or((0, Vec::new()), |note| {
            (note["count"].as_u64().unwrap(), note["cases"].as_array().unwrap().iter().map(|case| case.as_str().unwrap()).collect())
        })
    }

    /// The classes told that are of a simulation.
    fn classes(&self) -> Vec<&str> {
        let notes = self.told["imported"]["notes"].as_array().unwrap();
        notes.iter().map(|note| note["class"].as_str().unwrap()).filter(|class| class.starts_with("bpsim_")).collect()
    }
}

fn simulation_of(doc: &Document) -> Option<Simulation> {
    match read(doc.diacraft.as_deref()?) {
        Reading::Data(simulation) => Some(simulation),
        Reading::Nothing => None,
        Reading::Unreadable(limit) => panic!("{limit}"),
    }
}

/// The only node of the drawing's simulation: its `BPSimData`.
fn held(doc: &Document) -> RawElement {
    match &element(doc).unwrap().children[..] {
        [RawNode::Element(data)] => data.clone(),
        other => panic!("{other:?}"),
    }
}

/// `text` as a drawing would hold it.
fn expected(text: &str) -> RawElement {
    raw_element(&parse(text.as_bytes()).unwrap())
}

fn open(text: &str) -> Opened {
    diacraft_engine::measure::use_bundled_fonts();
    let dir = Dir::new();
    let file = dir.write("t.bpmn", text.as_bytes());
    let mut s = Session::isolated();
    let told = run(&mut s, "file.open", json!({"path": file}));
    Opened { s, told, dir }
}

fn defs(body: &str) -> String {
    format!("{DEFS}{body}</bpmn:definitions>")
}

/// A `relationship` that holds `data`.
fn related(data: &str) -> String {
    format!(
        r#"<bpmn:relationship type="BPSimData"><bpmn:extensionElements>{data}</bpmn:extensionElements><bpmn:source>defs</bpmn:source><bpmn:target>defs</bpmn:target></bpmn:relationship>"#
    )
}

/// A `BPSimData` that holds `scenarios`. The file declares the prefixes.
fn data(scenarios: &str) -> String {
    format!("<bpsim:BPSimData>{scenarios}</bpsim:BPSimData>")
}

/// The file of `model` with the one scenario "base", which holds `entries`.
fn with_entries(model: &str, entries: &str) -> String {
    defs(&format!("{model}{}", related(&data(&format!(r#"<bpsim:Scenario id="base" name="Base">{entries}</bpsim:Scenario>"#)))))
}

/// An entry of `of` with a fixed cost.
fn cost(of: &str, cost: u32) -> String {
    format!(
        r#"<bpsim:ElementParameters elementRef="{of}"><bpsim:CostParameters><bpsim:FixedCost><bpsim:NumericParameter value="{cost}"/></bpsim:FixedCost></bpsim:CostParameters></bpsim:ElementParameters>"#
    )
}

/// A diagram of the process `of` that shows each of `shown` in a box of its own.
fn diagram(of: &str, shown: &[&str]) -> String {
    let shapes: String = shown
        .iter()
        .enumerate()
        .map(|(at, id)| {
            format!(r#"<bpmndi:BPMNShape bpmnElement="{id}"><dc:Bounds x="{}" y="40" width="100" height="60"/></bpmndi:BPMNShape>"#, 40 + 150 * at)
        })
        .collect();
    format!(r#"<bpmndi:BPMNDiagram><bpmndi:BPMNPlane bpmnElement="{of}">{shapes}</bpmndi:BPMNPlane></bpmndi:BPMNDiagram>"#)
}

#[test]
fn v13_a_scenario_of_another_program_is_in_the_drawing_and_what_no_run_uses_is_told() {
    let o = open(&defs(&format!("{PROCESS}{}", related(&data(&V13.replace("{element}", "t2"))))));
    let key = o.key(0, "t2");
    let declared = r#"<bpsim:BPSimData xmlns:bpsim="http://www.bpsim.org/schemas/2.0" xmlns:acme="urn:example:acme">"#;
    let whole = format!("{declared}{}</bpsim:BPSimData>", V13.replace("{element}", &key));
    assert_eq!(held(o.doc()), expected(&whole), "only the name of the element is another");
    let simulation = o.simulation();
    let settings = simulation.settings("base").unwrap();
    assert_eq!((settings.name.as_str(), settings.level), ("Base", Level::Time));
    assert_eq!(settings.duration, Some(Span { value: 5.0, unit: TimeUnit::Day }));
    assert_eq!(settings.warm_up, Some(Span { value: 4.0, unit: TimeUnit::Hour }));
    let Some(Value::Time(time)) = simulation.value("base", &key, Name::Time).map(|found| found.value) else { panic!("no time") };
    assert_eq!((time.draw, time.unit), (Distribution::Constant(0.5), TimeUnit::Hour));
    assert_eq!(o.classes(), ["bpsim_scenarios_read", "bpsim_kept_unread"]);
    assert_eq!(o.noted("bpsim_scenarios_read"), (1, vec!["Base"]));
    assert_eq!(o.noted("bpsim_kept_unread"), (2, vec!["t2: ProcessingTime", "t2: Priority"]));
    // The data is no setting of another program that the drawing has no place for.
    assert_eq!(o.noted("bpmn_extension_ignored"), (0, vec![]));
}

#[test]
fn the_drawing_opens_clean_with_nothing_to_undo_and_a_command_reads_the_scenario() {
    let mut o = open(&defs(&format!("{PROCESS}{}", related(&data(&V13.replace("{element}", "t2"))))));
    assert_eq!((o.s.is_dirty(), o.s.history().unwrap().undo_len()), (false, 0));
    let listed = run(&mut o.s, "simulation.scenarios", json!({}));
    assert_eq!(listed["scenarios"][0]["name"], "Base", "{listed}");
    let said = diacraft_engine::import::what_changed(&diacraft_engine::import::Imported::from_json(&o.told["imported"]).unwrap());
    let all = said.join(" ");
    assert!(all.contains("1 scenario for a simulation was taken over with the values of the shapes (Base)."), "{all}");
    assert!(all.contains("2 values for a simulation are kept in the drawing, but no run uses them (t2: ProcessingTime, t2: Priority)."), "{all}");
}

#[test]
fn a_drawing_that_is_saved_and_opened_again_has_the_same_scenarios() {
    let mut o = open(&defs(&format!("{PROCESS}{}", related(&data(&V13.replace("{element}", "t2"))))));
    let before = held(o.doc());
    for name in ["again.diacraft", "again.vsdx"] {
        let path = o.dir.path(name);
        run(&mut o.s, "file.save_as", json!({"path": path}));
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({"path": path}));
        assert_eq!(held(s.document().unwrap()), before, "{name}");
    }
}

#[test]
fn v14_data_of_version_one_becomes_that_of_version_two_and_loses_what_that_has_no_place_for() {
    let cost =
        r#"<bpsim:CostParameters><bpsim:FixedCost><bpsim:FloatingParameter value="3" currencyUnit="EUR"/></bpsim:FixedCost></bpsim:CostParameters>"#;
    let without_warm_up = V13.replace(r#"<bpsim:Warmup><bpsim:DurationParameter value="PT4H"/></bpsim:Warmup>"#, "");
    let old = without_warm_up
        .replace("<bpsim:ProcessingTime>", r#"<bpsim:ProcessingTime kpi="true">"#)
        .replace("</bpsim:TimeParameters>", &format!("</bpsim:TimeParameters>{cost}"))
        .replace("{element}", "t2");
    let text = defs(&format!("{PROCESS}{}", related(&data(&old)))).replace("http://www.bpsim.org/schemas/2.0", "http://www.bpsim.org/schemas/1.0");
    let o = open(&text);
    let declared = r#"<bpsim:BPSimData xmlns:bpsim="http://www.bpsim.org/schemas/2.0" xmlns:acme="urn:example:acme">"#;
    let whole = format!("{declared}{}</bpsim:BPSimData>", without_warm_up.replace("{element}", &o.key(0, "t2")));
    assert_eq!(held(o.doc()), expected(&whole));
    assert_eq!(o.noted("bpsim_not_carried"), (2, vec!["t2: kpi", "t2: currencyUnit"]));
    assert_eq!(o.classes(), ["bpsim_scenarios_read", "bpsim_not_carried", "bpsim_kept_unread"]);
}

#[test]
fn v15_an_element_on_two_pages_has_the_values_on_both_and_what_is_not_drawn_is_told() {
    let model = r#"<bpmn:process id="p"><bpmn:laneSet><bpmn:lane id="lane"><bpmn:flowNodeRef>a</bpmn:flowNodeRef><bpmn:flowNodeRef>t</bpmn:flowNodeRef></bpmn:lane></bpmn:laneSet><bpmn:task id="a"/><bpmn:task id="t"/></bpmn:process>"#;
    let diagrams = format!("{}{}", diagram("p", &["t"]), diagram("p", &["a", "t"]));
    let entries = format!("{}{}{}", cost("lane", 1), cost("t", 7), cost("nowhere", 2));
    let o = open(&with_entries(&format!("{model}{diagrams}"), &entries));
    let keys = [o.key(0, "t"), o.key(1, "t")];
    assert_eq!(named(o.doc()), keys);
    let simulation = o.simulation();
    for key in &keys {
        assert_eq!(simulation.value("base", key, Name::Cost).map(|found| found.value), Some(Value::Cost(7.0)), "{key}");
    }
    assert_eq!(o.noted("bpsim_not_carried"), (2, vec!["lane", "nowhere"]));
}

/// A file without the data opens as it did: nothing of a simulation is made or told.
#[test]
fn a_file_without_the_data_has_no_simulation_and_no_word_of_one() {
    let o = open(&defs(PROCESS));
    assert!(element(o.doc()).is_none());
    assert!(o.classes().is_empty());
}
