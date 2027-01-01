//! `bpmn.may_join`, a query: whether BPMN allows a flow between two shapes, and why not (`docs/commands/diagrams.md`, "Whether BPMN allows a flow").

use serde_json::{Value, json};

use crate::Session;
use crate::cmd::params::{optional_whole, target_page};
use crate::cmd::{CommandSpec, has_document, optional_text};
use crate::error::{Result, bad, shown};
use crate::solutions::process::graph::ProcessGraph;
use crate::solutions::process::may_join::{FlowKind, Joined, first_allowed, may_join};

const ID: &str = "bpmn.may_join";

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![cmd!(
        query "bpmn.may_join",
        "BPMN Flow Check",
        [],
        None,
        "page: whole number, optional, the id of the page (default: the first page with both shapes, and without a shape the first page that is not a background); from: whole number, optional, \
         the shape the flow is to leave (default: none, the end is loose); to: whole number, optional, the shape it is to lead into (default: none, the end is loose); kind: text, optional, sequence \
         or message, the flow to ask about (default: the first of a sequence flow, a message flow and an association that BPMN allows). Answers {page, allowed, flow, reason, words} and changes nothing. Its flow \
         is sequence, message or association, and null when an end is at a shape that is no BPMN element, where every connector is allowed. A flow that BPMN forbids has allowed false, a reason that is a \
         fixed word, and the words a person reads",
        has_document,
        answer
    )]
}

fn answer(s: &mut Session, p: &Value) -> Result<Value> {
    let (from, to) = (optional_whole(p, "from", ID)?, optional_whole(p, "to", ID)?);
    let kind = asked_kind(p)?;
    let named: Vec<u32> = from.into_iter().chain(to).collect();
    let page = target_page(s, p, &named, ID)?;
    let doc = s.document_or(ID)?;
    let graph = ProcessGraph::read(doc, page).map_err(|e| e.into_engine(ID))?;
    let end = |id: Option<u32>| match id {
        None => Ok(Joined::Loose),
        Some(id) => Joined::of_shape(&graph, doc, page, id).map_err(|e| e.into_engine(ID)),
    };
    let (from, to) = (end(from)?, end(to)?);
    if [from, to].contains(&Joined::Plain) {
        return Ok(json!({"page": page, "allowed": true, "flow": null, "reason": null, "words": null}));
    }
    let found = match kind {
        Some(kind) => may_join(&graph, kind, from, to, None).map(|()| kind),
        None => first_allowed(&graph, from, to),
    };
    Ok(match found {
        Ok(kind) => json!({"page": page, "allowed": true, "flow": kind.word(), "reason": null, "words": null}),
        Err(refusal) => {
            json!({"page": page, "allowed": false, "flow": refusal.kind.word(), "reason": refusal.reason.word(), "words": refusal.reason.words()})
        }
    })
}

/// The kind of flow that `kind` names; `None` where it is left out.
fn asked_kind(p: &Value) -> Result<Option<FlowKind>> {
    match optional_text(p, "kind", ID)? {
        None => Ok(None),
        Some("sequence") => Ok(Some(FlowKind::Sequence)),
        Some("message") => Ok(Some(FlowKind::Message)),
        Some(other) => Err(bad(ID, format!("`kind` must be `sequence` or `message`, not `{}`", shown(other)))),
    }
}
