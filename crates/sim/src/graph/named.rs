//! Signals and links: events that find each other by a name.

use std::collections::BTreeMap;

use super::lists::Lists;
use crate::ids::{NodeId, Position as _};
use crate::model::{Kind, Model, Node, Trigger};
use crate::tally;

/// Who catches what each element throws.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Named {
    /// The catching events of each name.
    catchers: Lists<NodeId>,
    /// The number of the name that each element throws, if anything catches that name.
    thrown: Vec<Option<usize>>,
}

impl Named {
    /// The links of `model`: a name counts inside one scope.
    pub(super) fn links(model: &Model) -> Self {
        Self::by(
            model,
            |node| node.kind.thrown().and_then(Trigger::link).map(|name| (node.scope(), name)),
            |node| if let Kind::Catch(trigger) = &node.kind { trigger.link().map(|name| (node.scope(), name)) } else { None },
        )
    }

    /// The signals of `model`: a name counts in all processes.
    pub(super) fn signals(model: &Model) -> Self {
        Self::by(
            model,
            |node| node.kind.thrown().and_then(Trigger::signal),
            |node| match &node.kind {
                Kind::Start(trigger) | Kind::Catch(trigger) | Kind::Boundary { trigger, .. } => trigger.signal(),
                _ => None,
            },
        )
    }

    /// The events that catch what `node` throws.
    pub(super) fn of(&self, node: NodeId) -> &[NodeId] {
        self.name_of(node).map_or(&[], |name| self.catchers.of(name))
    }

    /// The number of the name that `node` throws, if anything catches that name.
    pub(super) fn name_of(&self, node: NodeId) -> Option<usize> {
        self.thrown.get(node.at()).copied().flatten()
    }

    /// The catching events by the number of their name.
    pub(super) fn catchers(&self) -> &Lists<NodeId> {
        &self.catchers
    }

    /// Every event whose name something throws, as marks beside the elements.
    pub(super) fn caught(&self) -> Vec<bool> {
        let mut names = vec![false; self.thrown.len()];
        for name in self.thrown.iter().flatten() {
            if let Some(thrown) = names.get_mut(*name) {
                *thrown = true;
            }
        }
        let mut caught = vec![false; self.thrown.len()];
        for (name, _) in names.iter().enumerate().filter(|(_, thrown)| **thrown) {
            for catcher in self.catchers.of(name) {
                tally::step();
                if let Some(mark) = caught.get_mut(catcher.at()) {
                    *mark = true;
                }
            }
        }
        caught
    }

    /// Joins the elements of which `throws` and `catches` give the same key.
    fn by<'a, K: Ord>(model: &'a Model, throws: impl Fn(&'a Node) -> Option<K>, catches: impl Fn(&'a Node) -> Option<K>) -> Self {
        let mut names = BTreeMap::new();
        let mut caught = Vec::new();
        for (id, node) in model.each_node() {
            tally::step();
            if let Some(key) = catches(node) {
                let next = names.len();
                caught.push((*names.entry(key).or_insert(next), id));
            }
        }
        let thrown = model.nodes.iter().map(|node| throws(node).and_then(|key| names.get(&key).copied())).collect();
        Self { catchers: Lists::new(names.len(), caught.iter().copied()), thrown }
    }
}
