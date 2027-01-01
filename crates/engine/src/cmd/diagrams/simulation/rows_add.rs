//! `simulation.rows_add`: the rows of Shape Data that a run reads from the shapes, added empty.

use std::collections::{HashMap, HashSet};

use diacraft_doc::Document;
use serde_json::{Value, json};

use super::ids_of;
use crate::Session;
use crate::cmd::params::target_page;
use crate::cmd::protect::free_of;
use crate::draw::protect::Lock;
use crate::draw::shapedata::{self, FieldSpec, Kind};
use crate::error::Result;
use crate::solutions::process::graph::{ElementKind, ProcessGraph};
use crate::solutions::process::simulation::rows;
use crate::solutions::process::simulation::takes::Takes;
use crate::undo_label;

const ID: &str = "simulation.rows_add";

/// The rows of an activity.
const ACTIVITY: &[Row] = &[(rows::TIME, "Processing Time", Kind::Duration), (rows::COST, "Fixed Cost", Kind::Number)];
/// The rows of a sequence flow.
const FLOW: &[Row] = &[(rows::PROBABILITY, "Probability (%)", Kind::Number)];

/// A row that is added: its name, its label and its type.
type Row = (&'static str, &'static str, Kind);

pub(super) fn rows_add(s: &mut Session, p: &Value) -> Result<Value> {
    let ids = ids_of(p, ID)?;
    let page = target_page(s, p, &ids, ID)?;
    let (free, locked) = free_of(s, page, &ids, Lock::CustProp, ID, "given other fields")?;
    s.edit_if(undo_label::SHAPE_DATA, |doc| {
        let wanted = rows_of(doc, page)?;
        let mut met = HashSet::new();
        let (mut added, mut skipped) = (0_usize, locked.len());
        for id in free.iter().copied().filter(|id| met.insert(*id)) {
            let Some(rows) = wanted.get(&id) else {
                skipped = skipped.saturating_add(1);
                continue;
            };
            added = added.saturating_add(add_to(doc, page, id, rows)?);
        }
        let answer = json!({ "page": page, "changed": added > 0, "added": added, "skipped": skipped });
        Ok((answer, added > 0))
    })
}

/// The rows of each activity and each sequence flow of the page.
fn rows_of(doc: &Document, page: u32) -> Result<HashMap<u32, &'static [Row]>> {
    let graph = ProcessGraph::read(doc, page).map_err(|problem| problem.into_engine(ID))?;
    let activities = graph.elements.iter().filter(|element| matches!(element.kind, ElementKind::Task { .. } | ElementKind::SubProcess { .. }));
    let mut found: HashMap<u32, &'static [Row]> = activities.map(|element| (element.shape, ACTIVITY)).collect();
    let flows = graph.flows.iter().filter(|flow| Takes::of_flow(flow) != Takes::default());
    found.extend(flows.map(|flow| (flow.shape, FLOW)));
    Ok(found)
}

/// Adds to the shape those of `rows` that it does not have. → how many.
fn add_to(doc: &mut Document, page: u32, id: u32, rows: &[Row]) -> Result<usize> {
    let refused = |problem: crate::draw::Problem| problem.into_engine(ID);
    let at = crate::draw::require_shape(doc, page, id).map_err(refused)?;
    let listed = shapedata::read_at(doc, &at).map_err(refused)?;
    let has = |name: &str| listed.fields.iter().any(|field| field.row.eq_ignore_ascii_case(name));
    let specs: Vec<FieldSpec> = rows.iter().filter(|(name, ..)| !has(name)).map(|row| spec_of(*row)).collect();
    if specs.is_empty() {
        return Ok(0);
    }
    shapedata::apply_at(doc, &at, &specs, false, true).map_err(refused)?;
    Ok(specs.len())
}

fn spec_of((name, label, kind): Row) -> FieldSpec {
    FieldSpec {
        row: None,
        name: Some(name.to_owned()),
        label: Some(label.to_owned()),
        kind: Some(kind),
        format: None,
        value: None,
        off_list: false,
        prompt: None,
        sort_key: None,
        invisible: None,
        ask: None,
        lang_id: None,
        calendar: None,
    }
}
