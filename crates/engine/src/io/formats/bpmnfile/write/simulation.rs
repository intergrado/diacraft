//! The ids of the file being made, as the code that adds the simulation asks for them.

use std::collections::HashSet;

use diacraft_bpmn::write::Ids;
use diacraft_bpmn::write::model::{File, Key, Role, RoleKind};
use diacraft_bpsim::Key as Named;

use crate::bpmnfile::simulation_out::{self, IdSet};

/// The ids of one file.
pub(super) struct Given<'a> {
    ids: &'a Ids,
    /// The frames of the pools of the file, as `(page, shape)`: each stands for its process.
    pools: HashSet<(u32, u32)>,
    pages: HashSet<u32>,
}

impl<'a> Given<'a> {
    /// The ids `ids` of `file`.
    pub(super) fn of(file: &File, ids: &'a Ids) -> Given<'a> {
        let participants = file.pages.iter().filter_map(|page| page.collaboration.as_ref()).flat_map(|held| &held.participants);
        let pools = participants.filter_map(|pool| match pool.common.key {
            Key::Shape { page, shape } => Some((page, shape)),
            _ => None,
        });
        Given { ids, pools: pools.collect(), pages: file.pages.iter().map(|page| page.page).collect() }
    }

    /// The id of what the shape `shape` of the page `page` is in the file: a pool's process when it is a pool, else its element.
    fn shape(&self, page: u32, shape: u32) -> Option<&str> {
        let key = if self.pools.contains(&(page, shape)) { Key::PoolProcess { page, shape } } else { Key::Shape { page, shape } };
        self.ids.id(key)
    }

    /// The id of the role element of the activity for the resource: its performer, else the role made for the simulation.
    fn role(&self, page: u32, shape: u32, resource: u32) -> Option<&str> {
        let activity = Key::Shape { page, shape };
        let of = |kind| self.ids.role(activity, &Role { kind, resource: Key::Resource(resource) });
        of(RoleKind::Responsible).or_else(|| of(RoleKind::Simulation))
    }
}

impl simulation_out::Ids for Given<'_> {
    fn reference(&self, key: Named) -> Option<String> {
        let found = match key {
            Named::Shape { page, id } => self.shape(page, id),
            Named::Page(page) => self.ids.id(Key::PageProcess(page)),
            Named::Resource(resource) => self.ids.id(Key::Resource(resource)),
            Named::Role { page, id, resource } => self.role(page, id, resource),
        };
        found.map(str::to_owned)
    }

    fn definitions(&self) -> String {
        self.ids.id(Key::Definitions).unwrap_or_default().to_owned()
    }

    fn holds_page(&self, page: u32) -> bool {
        self.pages.contains(&page)
    }
}

impl IdSet for Given<'_> {
    fn is_taken(&self, id: &str) -> bool {
        self.ids.is_taken(id)
    }
}
