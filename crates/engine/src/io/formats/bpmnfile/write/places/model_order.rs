//! The order of the lists of the model. Things of one kind stand in drawing order, and drawing order is what the planes have: a sub-process before what it holds, an activity before its
//! attached events, and the lines after everything else. A drawing that is made of the file has that order, so that its own file is the same one.

use std::collections::HashMap;

use diacraft_bpmn::write::model::{Artifact, File, Key, NodeKind, Scope, Work};
use diacraft_sort::SharedSort as _;

/// The place of each thing that a plane shows: its page, and its place there with the shapes before the edges.
struct Shown {
    places: HashMap<Key, (usize, usize)>,
}

impl Shown {
    fn of(file: &File) -> Shown {
        let mut places = HashMap::new();
        for (page, held) in file.pages.iter().enumerate() {
            let shapes = held.diagram.shapes.iter().map(|shape| shape.of);
            let edges = held.diagram.edges.iter().map(|edge| edge.key);
            for (place, key) in shapes.chain(edges).enumerate() {
                places.entry(key).or_insert((page, place));
            }
        }
        Shown { places }
    }

    /// The place of the thing `key`, after all others for one that no plane shows.
    fn place(&self, key: Key) -> (usize, usize) {
        self.places.get(&key).copied().unwrap_or((usize::MAX, usize::MAX))
    }

    /// The place of an artifact.
    fn artifact(&self, artifact: &Artifact) -> (usize, usize) {
        match artifact {
            Artifact::Annotation { common, .. } | Artifact::Group { common, .. } | Artifact::Association { common, .. } => self.place(common.key),
        }
    }
}

/// Puts the lists of the model of `file` in the order of its planes, which are made.
pub(super) fn follow_the_planes(file: &mut File) {
    let shown = Shown::of(file);
    messages(file, &shown);
    for collaboration in file.pages.iter_mut().filter_map(|page| page.collaboration.as_mut()) {
        collaboration.participants.shared_sort_by_key(|pool| shown.place(pool.common.key));
        collaboration.flows.shared_sort_by_key(|flow| shown.place(flow.common.key));
        collaboration.artifacts.shared_sort_by_key(|artifact| shown.artifact(artifact));
    }
    let mut scopes: Vec<&mut Scope> = file.pages.iter_mut().flat_map(|page| &mut page.processes).map(|process| &mut process.content).collect();
    while let Some(scope) = scopes.pop() {
        for lane in scope.lanes.iter_mut().flat_map(|set| &mut set.lanes) {
            lane.members.shared_sort_by_key(|member| shown.place(*member));
        }
        scope.data.shared_sort_by_key(|data| shown.place(data.common.key));
        scope.flows.shared_sort_by_key(|flow| shown.place(flow.common.key));
        scope.artifacts.shared_sort_by_key(|artifact| shown.artifact(artifact));
        scope.nodes.shared_sort_by_key(|node| shown.place(node.common.key));
        for node in &mut scope.nodes {
            node.inputs.shared_sort_by_key(|flow| shown.place(flow.common.key));
            node.outputs.shared_sort_by_key(|flow| shown.place(flow.common.key));
            if let NodeKind::Activity { work: Work::SubProcess { content, .. }, .. } = &mut node.kind {
                scopes.push(content);
            }
        }
    }
}

/// Puts the messages of each page in order: the envelopes as their flows stand, for an envelope has no shape, and then those with a shape.
fn messages(file: &mut File, shown: &Shown) {
    let mut envelopes: HashMap<Key, (usize, usize)> = HashMap::new();
    for flow in file.pages.iter().filter_map(|page| page.collaboration.as_ref()).flat_map(|collaboration| &collaboration.flows) {
        if let Some(message) = flow.message {
            envelopes.entry(message).or_insert_with(|| shown.place(flow.common.key));
        }
    }
    file.messages.shared_sort_by_key(|message| match envelopes.get(&message.key) {
        Some((page, place)) => (*page, false, *place),
        None => {
            let (page, place) = shown.place(message.key);
            (page, true, place)
        }
    });
}
