//! What the one button of an issue runs as the drawing stands. It is worked out when the issues are listed, not at the check: a drawing that has changed since then is offered no fix
//! that no longer fits it.

use std::collections::HashMap;

use diacraft_doc::{Document, Issue, Rule, RuleSet};
use serde_json::{Value, json};

use super::{Fix, fix_for};
use crate::draw::Reader;
use crate::solutions::process::flow_gate::may_become;
use crate::solutions::process::graph::ProcessGraph;
use crate::solutions::process::may_join::FlowKind;
use crate::validate::subprocess_rules::Findings;

/// The offers of one answer. A page is read as a process once, whatever the number of its issues, and the sub-processes without a page are looked for once.
pub(crate) struct Offers<'d> {
    doc: &'d Document,
    /// By the `ID` of the page; `None` for a page that cannot be read as a process.
    pages: HashMap<u32, Option<PageFlows>>,
    sub_processes: Findings,
}

/// A page as a process, with the place of each of its flows among them.
struct PageFlows {
    graph: ProcessGraph,
    places: HashMap<u32, usize>,
}

impl<'d> Offers<'d> {
    /// Nothing read yet of `doc`.
    pub(crate) fn new(doc: &'d Document) -> Offers<'d> {
        Offers { doc, pages: HashMap::new(), sub_processes: Findings::default() }
    }

    /// The fix that `issue`, of the rule `rule` of `set`, offers now, as `{action, command, params}`; `None` where the rule has no fix or the drawing no longer fits it.
    pub(crate) fn of(&mut self, set: &RuleSet, rule: &Rule, issue: &Issue) -> Option<Value> {
        let fix = fix_for(set, rule)?;
        let shape = issue.shape?;
        let (command, params) = match fix {
            Fix::DeleteConnector => ("shape.delete", json!({"ids": [shape], "page": issue.page?})),
            Fix::ChangeToMessageFlow => self.changed(issue.page?, shape, [FlowKind::Sequence, FlowKind::Message])?,
            Fix::ChangeToSequenceFlow => self.changed(issue.page?, shape, [FlowKind::Message, FlowKind::Sequence])?,
            Fix::SelectBoth | Fix::SelectAll => ("process.issue_shapes", json!({"issue": issue.id})),
            Fix::EditText => ("window.editText", json!({"id": shape})),
            Fix::CreatePage => self.created(issue.page?, shape)?,
        };
        Some(json!({"action": fix.action(), "command": command, "params": params}))
    }

    /// The command that makes the flow `shape` of the page `page` a flow of the kind `to`: while it is one of the kind `from` and BPMN allows the other between its ends.
    fn changed(&mut self, page: u32, shape: u32, [from, to]: [FlowKind; 2]) -> Option<(&'static str, Value)> {
        let doc = self.doc;
        let read = self.pages.entry(page).or_insert_with(|| page_flows(doc, page)).as_ref()?;
        let flow = read.places.get(&shape).and_then(|place| read.graph.flows.get(*place))?;
        let fits = FlowKind::from(flow.kind) == from && may_become(&read.graph, flow, to);
        fits.then(|| ("shapedata.set", json!({"id": shape, "page": page, "row": "BpmnConnectingObjectType", "value": to.row_word()})))
    }

    /// The command that makes the page of the sub-process `shape` of the page `page`, while the rule would still raise it.
    fn created(&mut self, page: u32, shape: u32) -> Option<(&'static str, Value)> {
        let without = self.sub_processes.without_page(self.doc, page).contains(&shape);
        without.then(|| ("process.create_subprocess", json!({"id": shape, "page": page})))
    }
}

/// The page `page` of `doc` read as a process, without its links: an offer needs none.
fn page_flows(doc: &Document, page: u32) -> Option<PageFlows> {
    crate::tally::core::graph_read();
    let graph = ProcessGraph::without_links(&Reader::new(doc), page).ok()?;
    // Of the flows of an ID that a hostile page repeats, the first counts.
    let places = graph.flows.iter().enumerate().rev().map(|(place, flow)| (flow.shape, place)).collect();
    Some(PageFlows { graph, places })
}
