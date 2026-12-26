//! What an edit makes of one role of an activity.

use std::collections::HashSet;

use super::MAX_NAMES;
use super::list::List;
use super::names::{joined, key, split};
use super::role::Role;
use super::roles::Roles;
use crate::draw::Problem;

/// The names of one role that a call gives, and what they are to those that an activity has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum RoleChange {
    /// They are the role from now on.
    Replace(Vec<String>),
    /// They join the role at its end.
    Add(Vec<String>),
    /// They are taken out of the role.
    Remove(Vec<String>),
}

impl RoleChange {
    /// The same with each name as `list` spells it. Refused, in words, for a name that `list` lacks, save one that is taken out: an activity may hold one from elsewhere.
    pub(super) fn spelled(self, list: &List) -> Result<RoleChange, Problem> {
        let spelled = |names: Vec<String>| names.iter().map(|name| list.spelled(name).map(str::to_owned)).collect::<Result<Vec<String>, Problem>>();
        Ok(match self {
            RoleChange::Replace(names) => RoleChange::Replace(spelled(names)?),
            RoleChange::Add(names) => RoleChange::Add(spelled(names)?),
            RoleChange::Remove(names) => RoleChange::Remove(names),
        })
    }

    /// What the row of `role` holds after it, on an activity that says `roles`. A role that it leaves as it was has the text it had, and `None` stands for no row, which an edit that sets nothing
    /// does not make. Refused, in words, for more names than a role holds.
    pub(super) fn made_of(&self, roles: &Roles, role: Role) -> Result<Option<String>, Problem> {
        let as_it_was = || roles.value(role).map(str::to_owned);
        let held: Vec<&str> = roles.all(role).collect();
        let known: HashSet<String> = held.iter().copied().map(key).collect();
        let value = match self {
            RoleChange::Replace(names) => {
                if held.iter().copied().eq(names.iter().map(String::as_str)) {
                    return Ok(as_it_was());
                }
                joined(names.iter().map(String::as_str))
            }
            RoleChange::Add(names) => {
                if names.iter().all(|name| known.contains(&key(name))) {
                    return Ok(as_it_was());
                }
                joined(held.into_iter().chain(names.iter().map(String::as_str)))
            }
            RoleChange::Remove(names) => {
                let gone: HashSet<String> = names.iter().map(|name| key(name)).collect();
                if known.is_disjoint(&gone) {
                    return Ok(as_it_was());
                }
                // A role of a file may hold more names than the most, and a name is taken out of it all the same.
                return Ok(Some(joined(held.into_iter().filter(|name| !gone.contains(&key(name))))));
            }
        };
        if split(&value).nth(MAX_NAMES).is_some() {
            return Err(Problem::bad(format!("One role of an activity holds at most {MAX_NAMES} names.")));
        }
        Ok(Some(value))
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/solutions/process/resources/role_change/tests.rs"]
mod tests;
