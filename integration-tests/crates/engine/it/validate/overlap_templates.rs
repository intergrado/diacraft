//! A template and a sample of DiaCraft raise no overlapping shapes. The finished BPMN processes are templates too.

use std::sync::Arc;

use diacraft_doc::{Document, Owner, Validation};
use diacraft_engine::template;
use diacraft_engine::validate::{self, rule_sets};
use diacraft_engine::{Session, stencil::Units};
use serde_json::{Value as Json, json};

use crate::run;

/// What the check of overlapping shapes finds in `drawing`, each shape in words.
fn found(drawing: &Document) -> Vec<String> {
    let mut held = Validation::default();
    held.import_rule_set(rule_sets::diacraft()).unwrap();
    let mut drawing = drawing.clone();
    drawing.validation = Arc::new(held);
    let checked = validate::run(&drawing, None);
    let rule = checked.validation.rule_sets.iter().flat_map(|set| &set.rules).find(|rule| &*rule.name_u == "OverlappingShapes").unwrap().id;
    checked
        .validation
        .issues
        .iter()
        .filter(|issue| issue.rule == rule)
        .map(|issue| describe(&drawing, issue.page.unwrap(), issue.shape.unwrap()))
        .collect()
}

/// The shape `id` of page `page`: its page, its `ID`, its name and its words.
fn describe(drawing: &Document, page: u32, id: u32) -> String {
    let shape = drawing.find_shape(Owner::Page(page), id).and_then(|at| drawing.shape(&at));
    let name = shape.and_then(|s| s.name_u.clone().or_else(|| s.name.clone())).unwrap_or_default();
    let words: String = shape.and_then(|s| s.text.as_ref()).map(|text| format!("{text:?}")).unwrap_or_default().chars().take(60).collect();
    format!("page {page} shape {id} {name} {words}")
}

fn made(params: Json) -> Option<Document> {
    let mut s = Session::new();
    run(&mut s, "file.new", params);
    s.document().cloned()
}

#[test]
fn no_template_raises_an_overlap() {
    let mut found_in = Vec::new();
    for spec in template::templates() {
        for start in spec.variants() {
            let units = if start.units == Units::Us { "us" } else { "metric" };
            let drawing = made(json!({"template": spec.id, "units": units})).expect("a drawing");
            let shapes = found(&drawing);
            if !shapes.is_empty() {
                found_in.push(format!("{} {units}: {shapes:#?}", spec.id));
            }
        }
    }
    assert!(found_in.is_empty(), "{} templates:\n{}", found_in.len(), found_in.join("\n"));
}

/// The floor plan is not in the list: its rooms tie nothing that stands in them, so the rooms and what is in them are found.
#[test]
fn no_sample_but_the_floor_plan_raises_an_overlap() {
    let mut found_in = Vec::new();
    for sample in ["order_process", "organization_chart", "system_overview", "office_network"] {
        for units in ["us", "metric"] {
            let drawing = made(json!({"sample": sample, "units": units})).expect("a drawing");
            let shapes = found(&drawing);
            if !shapes.is_empty() {
                found_in.push(format!("{sample} {units}: {shapes:#?}"));
            }
        }
    }
    assert!(found_in.is_empty(), "{} samples:\n{}", found_in.len(), found_in.join("\n"));
}
