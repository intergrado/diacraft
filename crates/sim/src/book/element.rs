//! What the book keeps of one element.

use super::tally::Tally;
use crate::ids::{Position as _, ProcessId};
use crate::model::Model;
use crate::results::NodeResult;
use crate::run::Counts;
use crate::time::{Ticks, exact};

/// The figures of one element: who is at it now, told of the whole run, and what counts for the results, which begins at the end of the warm-up.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ElementRecord {
    process: ProcessId,
    role: Role,
    /// What an activity costs each time its work begins.
    price: f64,
    /// The tokens that came and those of them that wait no more, of the whole run.
    came: u64,
    began: u64,
    started: u64,
    completed: u64,
    /// The times work began here, which the fixed cost of an activity counts.
    starts: u64,
    time: Tally,
    wait: Tally,
}

/// What an element is to the book.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Role {
    /// An activity without content: it asks for resources, and its times are work of its process.
    Task,
    /// A sub-process with content: an activity with a price, which asks for nothing and whose time is no work of its own.
    Holder,
    /// An event or a gateway.
    Other,
}

impl ElementRecord {
    /// The record of an element of `process` that no token has come to. Only an activity has a price.
    pub(crate) fn new(process: ProcessId, role: Role, price: Option<f64>) -> Self {
        let price = price.filter(|price| role != Role::Other && price.is_finite() && *price > 0.0).unwrap_or(0.0);
        let (time, wait) = (Tally::default(), Tally::default());
        Self { process, role, price, came: 0, began: 0, started: 0, completed: 0, starts: 0, time, wait }
    }

    /// A token came. `counted` says that the warm-up is over.
    pub(crate) fn entered(&mut self, counted: bool) {
        self.came += 1;
        self.started += u64::from(counted);
    }

    /// A token waits no more: its work begins, `waited` after it came.
    pub(crate) fn started(&mut self, waited: Ticks, counted: bool) {
        self.began += 1;
        if counted {
            self.starts += 1;
            // Only an activity without content waits for resources.
            if self.role == Role::Task {
                self.wait.add(waited);
            }
        }
    }

    /// A token is done, `spent` after it came.
    pub(crate) fn left(&mut self, spent: Ticks, counted: bool) {
        if counted {
            self.completed += 1;
            self.time.add(spent);
        }
    }

    /// The tokens that came and that were done since the warm-up, and those that are here now and whose work has not begun.
    pub(crate) fn counts(&self) -> Counts {
        Counts { started: self.started, completed: self.completed, waiting: self.came.saturating_sub(self.began) }
    }

    /// Its results with every figure, whatever the level.
    pub(crate) fn result(&self) -> NodeResult {
        let (time, wait, fixed_cost) = (self.time.spread(), self.wait.spread(), self.price * exact(self.starts));
        NodeResult { started: self.started, completed: self.completed, time, wait, fixed_cost }
    }

    /// The process whose work its times are, with their sum, if it is an activity without content.
    pub(crate) fn work(&self) -> Option<(ProcessId, u128)> {
        (self.role == Role::Task).then(|| (self.process, self.time.spread().total))
    }
}

/// The role of each element of `model`.
pub(crate) fn roles(model: &Model) -> Vec<Role> {
    let mut roles: Vec<Role> = model.nodes.iter().map(|node| if node.kind.is_work() { Role::Task } else { Role::Other }).collect();
    for parent in model.nodes.iter().filter_map(|node| node.parent) {
        if let Some(role) = roles.get_mut(parent.at()).filter(|role| **role == Role::Task) {
            *role = Role::Holder;
        }
    }
    roles
}
