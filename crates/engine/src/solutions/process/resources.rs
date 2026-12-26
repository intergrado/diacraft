//! The roles and entities of a drawing, and what each activity says of them: who does the work, who answers for it, who is asked before and who is told after.
//!
//! The list belongs to the drawing. It is kept in User-defined Cells of the document's sheet ([`List`]), and an activity names its resources in four Shape Data rows ([`Roles`]), whose lists
//! read the drawing's. A change of the list that reaches the activities is one edit with it.

mod edit;
mod kind;
mod list;
mod lock;
mod name_fault;
mod names;
mod numbers;
mod raci;
mod resource;
mod role;
mod role_change;
mod roles;
mod store;
mod usage;
mod write;

pub(crate) use edit::{add, delete, set};
pub(crate) use kind::Kind;
pub(crate) use list::List;
pub(crate) use names::{joined, split};
pub(crate) use raci::{change, read};
pub(crate) use role::Role;
pub(crate) use role_change::RoleChange;
pub(crate) use usage::Usage;

/// The most resources a list holds.
pub(crate) const MAX_RESOURCES: usize = 256;

/// The highest number a resource has.
pub(crate) const MAX_NUMBER: u32 = 1_000_000;

/// The most names one role of an activity holds.
pub(crate) const MAX_NAMES: usize = 32;

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/solutions/process/resources/fixtures.rs"]
mod fixtures;
