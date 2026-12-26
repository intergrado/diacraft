//! A thing of the file, as it is met in the order the file is written in.

use crate::write::model::{Artifact, Collaboration, Data, Key, Lane, LaneSet, MessageFlow, Node, Participant, Process, Sequence};

/// A thing of the file, as it is met in the order the file is written in.
#[derive(Clone, Copy)]
pub(in crate::write) enum Met<'a> {
    Collaboration(&'a Collaboration),
    Participant(&'a Participant),
    Message(&'a MessageFlow),
    Artifact(&'a Artifact),
    Process(&'a Process),
    /// The lane set at `at` of the process or sub-process `of`. Its lanes come after it.
    Lanes {
        of: Key,
        at: usize,
        set: &'a LaneSet,
    },
    Lane(&'a Lane),
    /// A flow node. What is in a sub-process comes after it.
    Node(&'a Node),
    /// A data element of the process `process`, in it or in the sub-process `scope`.
    Data {
        data: &'a Data,
        process: Key,
        scope: Key,
    },
    Flow(&'a Sequence),
}

impl Met<'_> {
    /// The key of the element. `None` for a lane set, which has none of its own.
    pub(in crate::write) fn key(self) -> Option<Key> {
        Some(match self {
            Met::Collaboration(collaboration) => collaboration.common.key,
            Met::Participant(participant) => participant.common.key,
            Met::Message(flow) => flow.common.key,
            Met::Artifact(artifact) => match artifact {
                Artifact::Annotation { common, .. } | Artifact::Group { common, .. } | Artifact::Association { common, .. } => common.key,
            },
            Met::Process(process) => process.common.key,
            Met::Lanes { .. } => return None,
            Met::Lane(lane) => lane.common.key,
            Met::Node(node) => node.common.key,
            Met::Data { data, .. } => data.common.key,
            Met::Flow(flow) => flow.common.key,
        })
    }
}
