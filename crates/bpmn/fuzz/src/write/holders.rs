//! Everything in a file to write that can hold settings of other programs.

use std::sync::Arc;

use diacraft_bpmn::write::model::{Artifact, Collaboration, File, Node, NodeKind, Page, Scope, Settings, Work};

/// The settings of everything in `file`, the root's first.
pub(super) fn holders(file: &mut File) -> Vec<&mut Arc<Settings>> {
    let mut found = vec![&mut file.settings];
    found.extend(file.resources.iter_mut().map(|resource| &mut resource.settings));
    found.extend(file.messages.iter_mut().map(|message| &mut message.settings));
    for Page { collaboration, processes, settings, .. } in &mut file.pages {
        found.push(settings);
        if let Some(Collaboration { common, participants, flows, artifacts, .. }) = collaboration {
            found.push(&mut common.settings);
            found.extend(participants.iter_mut().map(|participant| &mut participant.common.settings));
            found.extend(flows.iter_mut().map(|flow| &mut flow.common.settings));
            found.extend(artifacts.iter_mut().map(of_artifact));
        }
        for process in processes {
            found.push(&mut process.common.settings);
            in_scope(&mut process.content, &mut found);
        }
    }
    found
}

/// `file` without a setting, a detail and a root element.
pub(super) fn without_settings(file: &File) -> File {
    let mut file = file.clone();
    holders(&mut file).into_iter().for_each(|settings| *settings = Arc::default());
    file.roots.clear();
    file
}

fn in_scope<'f>(scope: &'f mut Scope, found: &mut Vec<&'f mut Arc<Settings>>) {
    for set in &mut scope.lanes {
        found.push(&mut set.settings);
        found.extend(set.lanes.iter_mut().map(|lane| &mut lane.common.settings));
    }
    for Node { common, kind, inputs, outputs, .. } in &mut scope.nodes {
        found.push(&mut common.settings);
        found.extend(inputs.iter_mut().chain(outputs).map(|flow| &mut flow.common.settings));
        if let NodeKind::Activity { work: Work::SubProcess { content, .. }, .. } = kind {
            in_scope(content, found);
        }
    }
    found.extend(scope.data.iter_mut().map(|data| &mut data.common.settings));
    found.extend(scope.flows.iter_mut().map(|flow| &mut flow.common.settings));
    found.extend(scope.artifacts.iter_mut().map(of_artifact));
}

fn of_artifact(artifact: &mut Artifact) -> &mut Arc<Settings> {
    let (Artifact::Annotation { common, .. } | Artifact::Group { common, .. } | Artifact::Association { common, .. }) = artifact;
    &mut common.settings
}
