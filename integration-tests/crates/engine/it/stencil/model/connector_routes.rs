//! **A connector master writes its own route style and follows the page's line appearance, apart from the centre-to-centre style**, which alone writes the straight-lined
//! appearance: every connector master of the catalogue is dropped and held against its two values, and no master of any stencil writes the straight-lined
//! appearance without the centre-to-centre style.

use std::collections::BTreeMap;

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SheetRef};
use diacraft_engine::draw::drop_shape;
use diacraft_engine::stencil::{MasterSpec, all_masters, ensure_master};

/// Every connector master that a route lays: its stencil, its master id, its `ShapeRouteStyle` and its `ConLineRouteExt` (0 where it holds none).
const CONNECTORS: [(&str, &str, u32, u32); 146] = [
    ("bpmn", "bpmn.association", 0, 0),
    ("bpmn", "bpmn.data-association", 0, 0),
    ("bpmn", "bpmn.message-flow", 0, 0),
    ("bpmn", "bpmn.sequence-flow", 0, 0),
    ("brainstorming", "brainstorming.association-line", 0, 0),
    ("brainstorming", "brainstorming.dynamic-connector", 0, 0),
    ("c4", "c4.relationship", 0, 0),
    ("chen", "chen.link", 2, 0),
    ("chen", "chen.total-participation", 2, 0),
    ("computers", "computers.dynamic-connector", 0, 0),
    ("computers-3d", "computers-3d.dynamic-connector", 0, 0),
    ("conceptual-web-site", "conceptual-web-site.dynamic-connector", 0, 0),
    ("connectors", "connectors.dynamic-connector", 0, 0),
    ("crows-foot", "crows-foot.many-to-many", 1, 0),
    ("crows-foot", "crows-foot.note-link", 2, 0),
    ("crows-foot", "crows-foot.one-to-many", 1, 0),
    ("crows-foot", "crows-foot.one-to-one", 1, 0),
    ("crows-foot", "crows-foot.relationship", 0, 0),
    ("data-flow", "data-flow.dynamic-connector", 0, 0),
    ("data-flow", "data-flow.object-callout", 0, 0),
    ("detailed-network-3d", "detailed-network-3d.dynamic-connector", 0, 0),
    ("drill-down", "drill-down.pivot-connector", 1, 0),
    ("enterprise-application", "enterprise-application.communication-link", 0, 0),
    ("entity-relationship", "entity-relationship.category-to-child", 5, 0),
    ("entity-relationship", "entity-relationship.dynamic-connector", 5, 0),
    ("entity-relationship", "entity-relationship.parent-to-category", 5, 0),
    ("entity-relationship", "entity-relationship.relationship", 0, 0),
    ("gane-sarson", "gane-sarson.data-flow", 0, 0),
    ("gantt", "gantt.dynamic-connector", 0, 0),
    ("idef0", "idef0.idef0-connector", 0, 0),
    ("idef1x", "idef1x.relationship", 0, 0),
    ("ldap", "ldap.directory-connector", 5, 0),
    ("marketing", "marketing.dynamic-connector", 0, 0),
    ("network", "network.dynamic-connector", 0, 0),
    ("network", "network.link", 1, 0),
    ("network-3d", "network-3d.dynamic-connector", 0, 0),
    ("network-locations-3d", "network-locations-3d.dynamic-connector", 0, 0),
    ("network-symbols-3d", "network-symbols-3d.dynamic-connector", 0, 0),
    ("object-relational", "object-relational.category-to-child", 5, 0),
    ("object-relational", "object-relational.dynamic-connector", 5, 0),
    ("object-relational", "object-relational.parent-to-category", 5, 0),
    ("object-relational", "object-relational.relationship", 0, 0),
    ("object-relational", "object-relational.table-inheritance", 2, 0),
    ("object-relational", "object-relational.type-inheritance", 2, 0),
    ("orgchart", "orgchart.direct-additional-manager", 3, 0),
    ("orgchart", "orgchart.dotted-line-report", 3, 0),
    ("orgchart", "orgchart.dynamic-connector", 3, 0),
    ("orgchart-raised", "orgchart-raised.direct-additional-manager", 3, 0),
    ("orgchart-raised", "orgchart-raised.dotted-line-report", 3, 0),
    ("orgchart-raised", "orgchart-raised.dynamic-connector", 3, 0),
    ("orgchart-round", "orgchart-round.direct-additional-manager", 3, 0),
    ("orgchart-round", "orgchart-round.dotted-line-report", 3, 0),
    ("orgchart-round", "orgchart-round.dynamic-connector", 3, 0),
    ("orgchart-shaded", "orgchart-shaded.direct-additional-manager", 3, 0),
    ("orgchart-shaded", "orgchart-shaded.dotted-line-report", 3, 0),
    ("orgchart-shaded", "orgchart-shaded.dynamic-connector", 3, 0),
    ("orgchart-side-bar", "orgchart-side-bar.direct-additional-manager", 3, 0),
    ("orgchart-side-bar", "orgchart-side-bar.dotted-line-report", 3, 0),
    ("orgchart-side-bar", "orgchart-side-bar.dynamic-connector", 3, 0),
    ("orgchart-spacious", "orgchart-spacious.direct-additional-manager", 3, 0),
    ("orgchart-spacious", "orgchart-spacious.dotted-line-report", 3, 0),
    ("orgchart-spacious", "orgchart-spacious.dynamic-connector", 3, 0),
    ("orgchart-split", "orgchart-split.direct-additional-manager", 3, 0),
    ("orgchart-split", "orgchart-split.dotted-line-report", 3, 0),
    ("orgchart-split", "orgchart-split.dynamic-connector", 3, 0),
    ("orgchart-stack", "orgchart-stack.direct-additional-manager", 3, 0),
    ("orgchart-stack", "orgchart-stack.dotted-line-report", 3, 0),
    ("orgchart-stack", "orgchart-stack.dynamic-connector", 3, 0),
    ("orgchart-tab", "orgchart-tab.direct-additional-manager", 3, 0),
    ("orgchart-tab", "orgchart-tab.dotted-line-report", 3, 0),
    ("orgchart-tab", "orgchart-tab.dynamic-connector", 3, 0),
    ("orgchart-underline", "orgchart-underline.direct-additional-manager", 3, 0),
    ("orgchart-underline", "orgchart-underline.dotted-line-report", 3, 0),
    ("orgchart-underline", "orgchart-underline.dynamic-connector", 3, 0),
    ("pe-instruments", "pe-instruments.capillary-tube", 0, 0),
    ("pe-instruments", "pe-instruments.data", 0, 0),
    ("pe-instruments", "pe-instruments.electric", 0, 0),
    ("pe-instruments", "pe-instruments.electric-2", 0, 0),
    ("pe-instruments", "pe-instruments.electric-3", 0, 0),
    ("pe-instruments", "pe-instruments.electric-binary", 0, 0),
    ("pe-instruments", "pe-instruments.electric-binary-2", 0, 0),
    ("pe-instruments", "pe-instruments.electromagnetic", 0, 0),
    ("pe-instruments", "pe-instruments.electromagnetic-2", 0, 0),
    ("pe-instruments", "pe-instruments.heat-trace", 0, 0),
    ("pe-instruments", "pe-instruments.heated-cooled", 0, 0),
    ("pe-instruments", "pe-instruments.hydraulic", 0, 0),
    ("pe-instruments", "pe-instruments.hydraulic-2", 0, 0),
    ("pe-instruments", "pe-instruments.mechanical", 0, 0),
    ("pe-instruments", "pe-instruments.mechanical-2", 0, 0),
    ("pe-instruments", "pe-instruments.pneumatic", 0, 0),
    ("pe-instruments", "pe-instruments.pneumatic-2", 0, 0),
    ("pe-instruments", "pe-instruments.pneumatic-binary", 0, 0),
    ("pe-instruments", "pe-instruments.signal", 0, 0),
    ("pe-pipelines", "pe-pipelines.major-pipeline", 0, 0),
    ("pe-pipelines", "pe-pipelines.major-pipeline-l", 0, 0),
    ("pe-pipelines", "pe-pipelines.major-pipeline-r", 0, 0),
    ("pe-pipelines", "pe-pipelines.minor-pipeline", 0, 0),
    ("pe-pipelines", "pe-pipelines.minor-pipeline-l", 0, 0),
    ("pe-pipelines", "pe-pipelines.minor-pipeline-r", 0, 0),
    ("pert", "pert.dynamic-connector", 0, 0),
    ("process-improvement", "process-improvement.dynamic-connector", 0, 0),
    ("rack-servers-3d", "rack-servers-3d.dynamic-connector", 0, 0),
    ("servers-3d", "servers-3d.dynamic-connector", 0, 0),
    ("timeline", "timeline.dynamic-connector", 0, 0),
    ("tqm", "tqm.dynamic-connector", 0, 0),
    ("tqm", "tqm.no-result", 5, 0),
    ("tqm", "tqm.result", 5, 0),
    ("uml-class", "uml-class.aggregation", 0, 0),
    ("uml-class", "uml-class.association", 0, 0),
    ("uml-class", "uml-class.composition", 0, 0),
    ("uml-class", "uml-class.dependency", 0, 0),
    ("uml-class", "uml-class.directed-association", 0, 0),
    ("uml-class", "uml-class.generalization", 0, 0),
    ("uml-class", "uml-class.note-link", 2, 0),
    ("uml-class", "uml-class.realization", 0, 0),
    ("uml-communication", "uml-communication.message", 16, 1),
    ("uml-communication", "uml-communication.return-message", 16, 1),
    ("uml-component", "uml-component.aggregation", 0, 0),
    ("uml-component", "uml-component.association", 0, 0),
    ("uml-component", "uml-component.composition", 0, 0),
    ("uml-component", "uml-component.dependency", 0, 0),
    ("uml-component", "uml-component.directed-association", 0, 0),
    ("uml-database", "uml-database.relationship", 0, 0),
    ("uml-deployment", "uml-deployment.aggregation", 0, 0),
    ("uml-deployment", "uml-deployment.association", 0, 0),
    ("uml-deployment", "uml-deployment.composition", 0, 0),
    ("uml-deployment", "uml-deployment.dependency", 0, 0),
    ("uml-deployment", "uml-deployment.deploy", 16, 1),
    ("uml-deployment", "uml-deployment.directed-association", 0, 0),
    ("uml-deployment", "uml-deployment.manifest", 16, 1),
    ("uml-sequence", "uml-sequence.async-message", 16, 1),
    ("uml-sequence", "uml-sequence.create-message", 2, 0),
    ("uml-sequence", "uml-sequence.message", 16, 1),
    ("uml-sequence", "uml-sequence.note-link", 2, 0),
    ("uml-sequence", "uml-sequence.reply-message", 16, 1),
    ("uml-usecase", "uml-usecase.association", 16, 1),
    ("uml-usecase", "uml-usecase.dependency", 16, 1),
    ("uml-usecase", "uml-usecase.extend", 16, 1),
    ("uml-usecase", "uml-usecase.generalization", 16, 1),
    ("uml-usecase", "uml-usecase.include", 16, 1),
    ("uml-usecase", "uml-usecase.note-link", 2, 0),
    ("web-site-map", "web-site-map.dynamic-connector", 0, 0),
    ("work-flow-diagram", "work-flow-diagram.dynamic-connector", 0, 0),
    ("workflow-departments-3d", "workflow-departments-3d.dynamic-connector", 0, 0),
    ("workflow-objects-3d", "workflow-objects-3d.dynamic-connector", 0, 0),
    ("workflow-steps-3d", "workflow-steps-3d.dynamic-connector", 0, 0),
];

/// What the cell `name` of `sheet` reads through its master, or `None` where neither holds it.
fn reads(doc: &Document, sheet: &SheetRef, name: &str) -> Option<f64> {
    let found = Resolver::new(doc).resolve(sheet, &CellAddr::direct(name))?;
    found.value.cell.and_then(|cell| cell.value.as_ref()).and_then(diacraft_doc::Value::number)
}

/// Drops `spec` on a blank page and returns the values its connector holds.
fn dropped_values(spec: &MasterSpec) -> (f64, f64) {
    let mut doc = Document::new_blank();
    let page = doc.pages.get(0).expect("a page").id;
    let info = drop_shape(&mut doc, page, spec, 4.0, 4.0).unwrap_or_else(|e| panic!("{}: {e:?}", spec.id));
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page), info.id).expect("the dropped shape"));
    (reads(&doc, &sheet, "ShapeRouteStyle").unwrap_or(0.0), reads(&doc, &sheet, "ConLineRouteExt").unwrap_or(0.0))
}

#[test]
fn every_connector_master_drops_with_its_route_style_and_line_route_extension() {
    let specs: BTreeMap<&str, &MasterSpec> =
        all_masters().filter(|spec| spec.is_connector() && !spec.is_fixed_1d()).map(|spec| (spec.id, spec)).collect();
    assert_eq!(specs.len(), CONNECTORS.len(), "the table names every connector master of the catalogue");
    for (stencil, master, style, extension) in CONNECTORS {
        let spec = specs.get(master).unwrap_or_else(|| panic!("{stencil} {master}: no connector master of that id"));
        let (got_style, got_extension) = dropped_values(spec);
        assert_eq!((got_style, got_extension), (f64::from(style), f64::from(extension)), "{stencil} {master}: ShapeRouteStyle and ConLineRouteExt");
    }
}

#[test]
fn a_master_writes_the_straight_appearance_only_with_the_centre_to_centre_style() {
    for spec in all_masters() {
        let mut doc = Document::empty();
        let id = ensure_master(&mut doc, spec).unwrap_or_else(|e| panic!("{}: {e:?}", spec.id));
        let shape = doc.master(id).expect("the master").shapes.get(0).expect("its shape");
        let number = |name: &str| shape.sheet.cell(name).and_then(|cell| cell.value.as_ref()?.number());
        let style = number("ShapeRouteStyle").unwrap_or(0.0);
        let extension = number("ConLineRouteExt").unwrap_or(0.0);
        if extension == 1.0 {
            assert_eq!(style, 16.0, "{}: ConLineRouteExt 1 with ShapeRouteStyle {style}", spec.id);
        }
    }
}
