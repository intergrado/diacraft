//! The drawing's resources and the roles of each activity: the resources of the list, then the names that rows use and the list lacks, and on each activity who is
//! responsible, accountable, consulted and informed, and who the simulation asks for.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_bpmn::write::model::{Key, Resource, Role, RoleKind, Text};
use diacraft_doc::Document;

use crate::solutions::process::resources::{Kind, List, MAX_NAMES};

/// The kinds of the rows that name people, in their order.
const KINDS: [RoleKind; 4] = [RoleKind::Responsible, RoleKind::Accountable, RoleKind::Consulted, RoleKind::Informed];

/// The resources of the file, and the names they are known by.
pub(super) struct Roles {
    resources: Vec<Resource>,
    /// The resources of the drawing's list by their numbers.
    numbered: HashSet<u32>,
    /// The key of each name, without regard to letter case.
    named: HashMap<String, Key>,
    /// The names not in the list, which get the numbers after those of the list's names without a number.
    others: u32,
    /// The numbers of the resources that the simulation asks for on each shape.
    asked: HashMap<(u32, u32), Vec<u32>>,
}

impl Roles {
    /// The resources of the list of `doc`, with what the simulation asks, as `(page, shape, resource)`.
    pub(super) fn new(doc: &Document, asked: &[(u32, u32, u32)]) -> Roles {
        let mut roles = Roles { resources: Vec::new(), numbered: HashSet::new(), named: HashMap::new(), others: 0, asked: HashMap::new() };
        for resource in List::read(doc).items {
            // The number of one that no row holds may be given to another before the drawing keeps it.
            let key = if resource.has_row {
                roles.numbered.insert(resource.number);
                Key::Resource(resource.number)
            } else {
                roles.next_other()
            };
            roles.named.insert(resource.name.to_lowercase(), key);
            let is_entity = resource.kind == Kind::Entity;
            roles.resources.push(Resource { key, name: Text::from(resource.name), is_entity, settings: Arc::default() });
        }
        for (page, shape, resource) in asked {
            roles.asked.entry((*page, *shape)).or_default().push(*resource);
        }
        roles
    }

    /// The roles of the activity of the shape `shape` of the page `page`, whose rows of Responsible, Accountable, Consulted and Informed hold `who`.
    pub(super) fn of(&mut self, page: u32, shape: u32, who: &[String; 4]) -> Vec<Role> {
        let mut roles = Vec::new();
        for (kind, held) in KINDS.into_iter().zip(who) {
            let mut given = HashSet::new();
            for name in held.split(';').map(str::trim).filter(|name| !name.is_empty()).take(MAX_NAMES) {
                let resource = self.key_of(name);
                if given.insert(resource) {
                    roles.push(Role { kind, resource });
                }
            }
        }
        self.add_simulated(page, shape, &mut roles);
        roles
    }

    /// Every resource of the file, in the order of the list and then of the names it lacks.
    pub(super) fn resources(self) -> Vec<Resource> {
        self.resources
    }

    /// Adds a role for each resource the simulation asks for on the shape that is not responsible already.
    fn add_simulated(&self, page: u32, shape: u32, roles: &mut Vec<Role>) {
        let Some(asked) = self.asked.get(&(page, shape)) else { return };
        let responsible: HashSet<Key> = roles.iter().filter(|role| role.kind == RoleKind::Responsible).map(|role| role.resource).collect();
        let mut given = HashSet::new();
        for number in asked {
            let resource = Key::Resource(*number);
            if self.numbered.contains(number) && !responsible.contains(&resource) && given.insert(resource) {
                roles.push(Role { kind: RoleKind::Simulation, resource });
            }
        }
    }

    /// The key of the resource called `name`, a new one when no resource has the name.
    fn key_of(&mut self, name: &str) -> Key {
        let lower = name.to_lowercase();
        if let Some(key) = self.named.get(&lower) {
            return *key;
        }
        let key = self.next_other();
        self.named.insert(lower, key);
        self.resources.push(Resource { key, name: Text::from(name), is_entity: false, settings: Arc::default() });
        key
    }

    fn next_other(&mut self) -> Key {
        self.others = self.others.saturating_add(1);
        Key::OtherResource(self.others)
    }
}

#[cfg(test)]
#[path = "../../../../../../../../unit-tests/crates/engine/src/io/formats/bpmnfile/write/own/roles/tests.rs"]
mod tests;
