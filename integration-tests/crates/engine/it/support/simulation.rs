//! The simulation of a drawing from text and back, for the tests of what keeps it and of what makes it follow the drawing.

use std::sync::Arc;

use diacraft_container::xml::{parse, write_element};
use diacraft_doc::{Cell, CellAddr, Document, RawElement, RawNode, RowKey, Value, local_name};
use diacraft_engine::Session;
use diacraft_sheetxml::passthrough::{raw_element, to_tree};

/// The resources of the drawing by the rows of the document's sheet: 1 is Clerk and 2 is Finance.
pub(crate) const RESOURCES: [(&str, &str); 5] = [
    ("BpmnResources", "Clerk;Finance"),
    ("BpmnResource_1", "Clerk"),
    ("BpmnResource_1_Kind", "Role"),
    ("BpmnResource_2", "Finance"),
    ("BpmnResource_2_Kind", "Role"),
];

/// The scenario, with the need of 3 Finance. Its drawing is page 0, with a start event 1 and a task 2.
pub(crate) const VECTOR: &str = concat!(
    r#"<bpsim:BPSimData xmlns:bpsim="http://www.bpsim.org/schemas/2.0"><bpsim:Scenario id="S1" name="Today" vendor="DiaCraft">"#,
    r#"<bpsim:ScenarioParameters seed="1" baseTimeUnit="min" baseCurrencyUnit="USD"/>"#,
    r#"<bpsim:ElementParameters elementRef="p0.s1"><bpsim:ControlParameters>"#,
    r#"<bpsim:InterTriggerTimer><bpsim:NumericParameter value="1" timeUnit="min"/></bpsim:InterTriggerTimer>"#,
    r#"<bpsim:TriggerCount><bpsim:NumericParameter value="2"/></bpsim:TriggerCount></bpsim:ControlParameters></bpsim:ElementParameters>"#,
    r#"<bpsim:ElementParameters elementRef="p0.s2"><bpsim:TimeParameters>"#,
    r#"<bpsim:ProcessingTime><bpsim:NumericParameter value="60" timeUnit="min"/></bpsim:ProcessingTime></bpsim:TimeParameters>"#,
    r#"<bpsim:CostParameters><bpsim:FixedCost><bpsim:NumericParameter value="3"/></bpsim:FixedCost></bpsim:CostParameters></bpsim:ElementParameters>"#,
    r#"<bpsim:ElementParameters elementRef="r1"><bpsim:ResourceParameters>"#,
    r#"<bpsim:Quantity><bpsim:NumericParameter value="1"/></bpsim:Quantity></bpsim:ResourceParameters>"#,
    r#"<bpsim:CostParameters><bpsim:FixedCost><bpsim:NumericParameter value="10"/></bpsim:FixedCost>"#,
    r#"<bpsim:UnitCost><bpsim:FloatingParameter value="0.1"/></bpsim:UnitCost></bpsim:CostParameters></bpsim:ElementParameters>"#,
    r#"<bpsim:ElementParameters elementRef="p0.s2.r2"><bpsim:ResourceParameters><bpsim:Selection>"#,
    r#"<bpsim:ExpressionParameter value="bpsim:getResource('r2',3)"/></bpsim:Selection></bpsim:ResourceParameters></bpsim:ElementParameters>"#,
    r#"<bpsim:VendorExtension name="app.diacraft"><dc:scenario level="3"/></bpsim:VendorExtension></bpsim:Scenario></bpsim:BPSimData>"#,
);

/// An entry of `element` with a cost of 1.
pub(crate) fn cost(element: &str) -> String {
    format!(
        r#"<bpsim:ElementParameters elementRef="{element}"><bpsim:CostParameters><bpsim:FixedCost><bpsim:NumericParameter value="1"/></bpsim:FixedCost></bpsim:CostParameters></bpsim:ElementParameters>"#
    )
}

/// What shape `id` of page `page` has: a cost, and the need of one of resource 1.
pub(crate) fn values(page: u32, id: u32) -> String {
    let need = format!(
        r#"<bpsim:ElementParameters elementRef="p{page}.s{id}.r1"><bpsim:ResourceParameters><bpsim:Selection><bpsim:ExpressionParameter value="bpsim:getResource('r1',1)"/></bpsim:Selection></bpsim:ResourceParameters></bpsim:ElementParameters>"#
    );
    cost(&format!("p{page}.s{id}")) + &need
}

/// The names of the two entries of [`values`].
pub(crate) fn valued(page: u32, id: u32) -> [String; 2] {
    [format!("p{page}.s{id}"), format!("p{page}.s{id}.r1")]
}

/// A simulation of one scenario that holds `entries`.
pub(crate) fn scenario(entries: &str) -> String {
    format!(
        r#"<bpsim:BPSimData xmlns:bpsim="http://www.bpsim.org/schemas/2.0"><bpsim:Scenario id="S1" name="Today">{entries}</bpsim:Scenario></bpsim:BPSimData>"#
    )
}

/// DiaCraft's data whose `simulation` element holds `inside`.
pub(crate) fn data(inside: &str) -> String {
    format!(r#"<dc:Data xmlns:dc="urn:app.diacraft:extension" dc:version="1"><dc:simulation>{inside}</dc:simulation></dc:Data>"#)
}

/// Makes `inside` what the `simulation` element of the drawing holds, in a step of its own.
pub(crate) fn simulate(s: &mut Session, inside: &str) {
    let data = raw_element(&parse(data(inside).as_bytes()).unwrap());
    let Some(RawNode::Element(simulation)) = data.children.into_iter().next() else { panic!("{inside}") };
    s.edit("test: a simulation", |doc| {
        assert!(doc.set_diacraft_child_as_given("simulation", Some(simulation.children)));
        Ok(())
    })
    .unwrap();
}

/// Gives the drawing the [`RESOURCES`], in a step of its own.
pub(crate) fn add_resources(s: &mut Session) {
    s.edit("test: resources", |doc| {
        for (row, value) in RESOURCES {
            let addr = CellAddr::in_row("User", None, RowKey::name(row), "Value");
            Arc::make_mut(&mut doc.sheet).set_cell(&addr, Cell::constant(Value::from_text(value)).with_unit("STR")).unwrap();
        }
        Ok(())
    })
    .unwrap();
}

/// The `simulation` element of `doc`.
pub(crate) fn element(doc: &Document) -> Option<&RawElement> {
    doc.diacraft_child("simulation")
}

/// The `simulation` element of `doc` as text, empty for none.
pub(crate) fn text(doc: &Document) -> String {
    let mut out = Vec::new();
    if let Some(simulation) = element(doc) {
        write_element(&mut out, &to_tree(simulation)).unwrap();
    }
    String::from_utf8(out).unwrap()
}

/// What the entries of the simulation of `doc` name, in their order.
pub(crate) fn named(doc: &Document) -> Vec<String> {
    let mut found = Vec::new();
    let mut open: Vec<&RawElement> = element(doc).into_iter().collect();
    while let Some(el) = open.pop() {
        if local_name(&el.name) == "ElementParameters" {
            found.push(el.attrs.get("elementRef").unwrap_or_default().to_owned());
        }
        open.extend(el.children.iter().rev().filter_map(|node| match node {
            RawNode::Element(el) => Some(el),
            _ => None,
        }));
    }
    found
}
