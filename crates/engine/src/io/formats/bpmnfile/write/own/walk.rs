//! Every element of a file of plain values that a shape of the drawing stands for, in the order of the file, each with what it holds rows as.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_bpmn::write::model::{Artifact, Called, Collaboration, Common, DataFlow, File, Key, Node, NodeKind, Role, Row, Scope, Text, Work};

use super::holder::Holder;
use crate::draw::Problem;

/// An element of the file that may keep something of a shape, and where its roles and the rows of its own page go.
pub(in super::super) struct Element<'a> {
    pub(in super::super) common: &'a mut Common,
    pub(super) holder: Holder,
    /// Who works on it, on an activity.
    pub roles: Option<&'a mut Vec<Role>>,
    /// The rows of its own page, on a sub-process.
    pub page_rows: Option<&'a mut Vec<Row>>,
    /// The element of an activity.
    pub activity: Option<&'static str>,
    /// The text of a text annotation or the script of a task.
    pub words: Option<Text>,
    /// The element of the global task that a call activity calls.
    pub called: Option<&'static str>,
}

/// Gives `visit` every such element of `file`. A sub-process is visited before what it holds, and no depth of them is recursed.
pub(in super::super) fn each(file: &mut File, mut visit: impl FnMut(Element<'_>) -> Result<(), Problem>) -> Result<(), Problem> {
    let File { messages, pages, .. } = file;
    let flows = pages.iter().filter_map(|page| page.collaboration.as_ref()).flat_map(|collaboration| &collaboration.flows);
    let on_a_flow: HashSet<Key> = flows.filter_map(|flow| flow.message).collect();
    for message in messages {
        let holder = Holder::Message { on_a_flow: on_a_flow.contains(&message.key) };
        visit(plain(message, holder))?;
    }
    for page in pages {
        if let Some(collaboration) = &mut page.collaboration {
            each_of_collaboration(collaboration, &mut visit)?;
        }
        for process in &mut page.processes {
            each_of_scope(&mut process.content, &mut visit)?;
        }
    }
    Ok(())
}

fn each_of_collaboration(collaboration: &mut Collaboration, visit: &mut impl FnMut(Element<'_>) -> Result<(), Problem>) -> Result<(), Problem> {
    let Collaboration { participants, flows, artifacts, .. } = collaboration;
    for participant in participants {
        visit(plain(&mut participant.common, Holder::Pool))?;
    }
    for flow in flows {
        visit(plain(&mut flow.common, Holder::Line))?;
    }
    artifacts.iter_mut().try_for_each(|artifact| visit_artifact(artifact, visit))
}

fn each_of_scope(scope: &mut Scope, visit: &mut impl FnMut(Element<'_>) -> Result<(), Problem>) -> Result<(), Problem> {
    let mut left = vec![scope];
    while let Some(scope) = left.pop() {
        let Scope { lanes, nodes, data, flows, artifacts } = scope;
        for lane in lanes.iter_mut().flat_map(|set| &mut set.lanes) {
            visit(plain(&mut lane.common, Holder::Lane))?;
        }
        for node in nodes {
            visit_node(node, visit, &mut left)?;
        }
        for data in data {
            let holder = Holder::of_data(&data.kind);
            visit(plain(&mut data.common, holder))?;
        }
        for flow in flows {
            visit(plain(&mut flow.common, Holder::Flow))?;
        }
        artifacts.iter_mut().try_for_each(|artifact| visit_artifact(artifact, visit))?;
    }
    Ok(())
}

/// Visits a flow node and its data associations, and puts what a sub-process holds among the scopes left to walk.
fn visit_node<'a>(
    node: &'a mut Node,
    visit: &mut impl FnMut(Element<'_>) -> Result<(), Problem>,
    left: &mut Vec<&'a mut Scope>,
) -> Result<(), Problem> {
    let Node { common, kind, roles, inputs, outputs, .. } = node;
    let holder = Holder::of_node(kind);
    let (activity, words) = match kind {
        NodeKind::Activity { work, .. } => (Some(work.element_name()), script_of(work)),
        NodeKind::Event { .. } | NodeKind::Gateway(_) => (None, None),
    };
    let called = match kind {
        NodeKind::Activity { work: Work::Call(Called::GlobalTask(task)), .. } => Some(task.global_name()),
        NodeKind::Activity { .. } | NodeKind::Event { .. } | NodeKind::Gateway(_) => None,
    };
    let (page_rows, content) = match kind {
        NodeKind::Activity { work: Work::SubProcess { content, page_rows, .. }, .. } => (Some(page_rows), Some(content)),
        NodeKind::Activity { .. } | NodeKind::Event { .. } | NodeKind::Gateway(_) => (None, None),
    };
    visit(Element { roles: Some(roles), page_rows, activity, words, called, ..plain(common, holder) })?;
    for DataFlow { common, .. } in inputs.iter_mut().chain(outputs) {
        visit(plain(common, Holder::Line))?;
    }
    left.extend(content);
    Ok(())
}

/// The script of a task that has one.
fn script_of(work: &Work) -> Option<Text> {
    let Work::Task { script, .. } = work else { return None };
    Some(Arc::clone(script))
}

fn visit_artifact(artifact: &mut Artifact, visit: &mut impl FnMut(Element<'_>) -> Result<(), Problem>) -> Result<(), Problem> {
    let (common, holder, words) = match artifact {
        Artifact::Annotation { common, text } => (common, Holder::Annotation, Some(Arc::clone(text))),
        Artifact::Group { common, .. } => (common, Holder::Group, None),
        Artifact::Association { common, .. } => (common, Holder::Line, None),
    };
    visit(Element { words, ..plain(common, holder) })
}

/// An element that has no roles and no page.
fn plain(common: &mut Common, holder: Holder) -> Element<'_> {
    Element { common, holder, roles: None, page_rows: None, activity: None, words: None, called: None }
}
