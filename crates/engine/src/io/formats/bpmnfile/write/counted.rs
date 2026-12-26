//! What a file of plain values holds, and the check that the file read back holds as much.

use std::collections::HashSet;

use diacraft_bpmn::model::Drawing;
use diacraft_bpmn::write::Ids;
use diacraft_bpmn::write::model::{Artifact, File, Key, NodeKind, Scope, Work};

use crate::draw::Problem;

/// The elements and the flows of a file, by their keys: what is drawn as a shape, and what is drawn as a line.
#[derive(Debug, Default)]
pub(super) struct Expected {
    pub elements: HashSet<Key>,
    pub flows: HashSet<Key>,
}

impl Expected {
    pub(super) fn is_empty(&self) -> bool {
        self.elements.is_empty() && self.flows.is_empty()
    }
}

/// Everything the reader is to find in the file made of `file`. The lanes of a sub-process are not counted, for a reader draws no lanes in one.
pub(super) fn expected(file: &File) -> Expected {
    let mut found = Expected::default();
    for page in &file.pages {
        if let Some(collaboration) = &page.collaboration {
            found.elements.extend(collaboration.participants.iter().map(|participant| participant.common.key));
            found.flows.extend(collaboration.flows.iter().map(|flow| flow.common.key));
            add_artifacts(&collaboration.artifacts, &mut found);
        }
        for process in &page.processes {
            let lanes = process.content.lanes.iter().flat_map(|set| &set.lanes);
            found.elements.extend(lanes.map(|lane| lane.common.key));
            add_scope(&process.content, &mut found);
        }
    }
    // A message has a shape only where the diagram gives it one: an envelope on a flow has none.
    let drawn: HashSet<Key> = file.pages.iter().flat_map(|page| &page.diagram.shapes).map(|shape| shape.of).collect();
    found.elements.extend(file.messages.iter().map(|message| message.key).filter(|key| drawn.contains(key)));
    found
}

/// Refuses a file that the reader refuses, or in which it finds fewer elements or flows than were written. → the reading of the file.
pub(super) fn check(expected: &Expected, ids: &Ids, bytes: &[u8]) -> Result<Drawing, Problem> {
    let room = crate::memory::reserve_read_brief();
    let allowance = usize::try_from(room.bytes()).unwrap_or(usize::MAX);
    let read = diacraft_bpmn::read(bytes, allowance).map_err(|error| fault(&error.to_string()))?;
    let (elements, flows) = {
        let held = held_ids(&read);
        let found = |keys: &HashSet<Key>| keys.iter().filter(|key| ids.id(**key).is_some_and(|id| held.contains(id))).count();
        (found(&expected.elements), found(&expected.flows))
    };
    if elements != expected.elements.len() || flows != expected.flows.len() {
        return Err(fault(&format!(
            "the file read back holds {elements} of its {} elements and {flows} of its {} flows",
            expected.elements.len(),
            expected.flows.len()
        )));
    }
    Ok(read)
}

/// A fault of the program, in the words.
fn fault(what: &str) -> Problem {
    Problem::failed(diacraft_bpmn::write::Refusal::Fault(what.to_owned()).to_string())
}

/// The ids of everything the reading draws.
fn held_ids(read: &Drawing) -> HashSet<&str> {
    let mut held = HashSet::new();
    for page in &read.pages {
        for pool in &page.pools {
            held.insert(pool.label.id.as_ref());
            held.extend(pool.lanes.iter().map(|lane| lane.label.id.as_ref()));
        }
        held.extend(page.nodes.iter().map(|node| node.label.id.as_ref()));
        held.extend(page.links.iter().map(|link| link.label.id.as_ref()));
    }
    held
}

/// Adds what `scope` holds, and what every sub-process in it holds, with a list of what is still to come and no call into itself.
fn add_scope(scope: &Scope, found: &mut Expected) {
    let mut open = vec![scope];
    while let Some(scope) = open.pop() {
        for node in &scope.nodes {
            found.elements.insert(node.common.key);
            found.flows.extend(node.inputs.iter().chain(&node.outputs).filter(|data| !data.is_half).map(|data| data.common.key));
            if let NodeKind::Activity { work: Work::SubProcess { content, .. }, .. } = &node.kind {
                open.push(content);
            }
        }
        found.elements.extend(scope.data.iter().map(|data| data.common.key));
        found.flows.extend(scope.flows.iter().map(|flow| flow.common.key));
        add_artifacts(&scope.artifacts, found);
    }
}

fn add_artifacts(artifacts: &[Artifact], found: &mut Expected) {
    for artifact in artifacts {
        match artifact {
            Artifact::Annotation { common, .. } | Artifact::Group { common, .. } => found.elements.insert(common.key),
            Artifact::Association { common, .. } => found.flows.insert(common.key),
        };
    }
}
