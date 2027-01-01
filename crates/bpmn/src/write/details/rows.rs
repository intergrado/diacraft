//! What a kept role element is to the rows of its activity: each name in a row is said by the role that said it in the opened file, when there is one.

use std::collections::HashMap;

use diacraft_container::xml::El;

use super::claims::Claims;
use crate::model::Of;
use crate::schema::is_role;
use crate::write::contents::{Contents, Met};
use crate::write::model::{File, Key, NodeKind, Role, RoleKind};
use crate::write::part::{Part, Place};

/// What a kept role element is to the rows of its activity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stand {
    /// It says a name of a row, in the place of the writer's own.
    Says(Role),
    /// It named a resource that is in the row no more.
    Gone,
    /// No row can say it: it has an expression, names a resource of another file, or is the simulation's.
    Beside,
}

/// The rows of the activities of a file that say who does the work.
pub(super) struct Rows<'a> {
    /// The ids that the resources had in the opened file.
    resources: HashMap<Key, &'a str>,
    activities: HashMap<Key, &'a [Role]>,
}

impl<'a> Rows<'a> {
    pub(super) fn of(file: &'a File, contents: &Contents<'a>) -> Rows<'a> {
        let id = |parts: &'a [crate::model::Part]| parts.iter().find(|part| part.of == Of::Element)?.details.as_ref()?.attr("id");
        let resources = file.resources.iter().filter_map(|resource| Some((resource.key, id(&resource.settings.parts)?)));
        let activities = contents.met.iter().filter_map(|met| match *met {
            Met::Node(node) if matches!(node.kind, NodeKind::Activity { .. }) => Some((node.common.key, node.roles.as_slice())),
            _ => None,
        });
        Rows { resources: resources.collect(), activities: activities.collect() }
    }

    /// What `el`, a child of the details of the element at `at`, is to the rows there. `None` for what is no role, and for a role of a process or a global task, which have no such rows.
    pub(super) fn stand(&self, at: Place, el: &El) -> Option<Stand> {
        let roles = self.activities.get(&at.0).filter(|_| at.1 == Part::Itself && is_role(el.local()))?;
        let reference = el.children_named("resourceRef").next().map(El::text);
        let Some(id) = reference.as_deref().map(str::trim).filter(|id| !id.contains(':')) else { return Some(Stand::Beside) };
        let kind = RoleKind::of_name(el.attr("name").unwrap_or_default());
        let is_it = |role: &&Role| role.kind == kind && self.resources.get(&role.resource) == Some(&id);
        Some(match roles.iter().find(is_it) {
            Some(role) => Stand::Says(*role),
            None if kind == RoleKind::Simulation => Stand::Beside,
            None => Stand::Gone,
        })
    }
}

/// The places of the roles that the writer makes of the rows of `file` and that one of `claims` says, each with the element that has that kept role among its details, and the child of them that it
/// is. One without an id is none of them, for the writer's own then gives it.
pub(in crate::write) fn said_by<'c>(file: &'c File, contents: &Contents<'c>, claims: &'c Claims<'_>) -> Vec<(Place, Place, usize)> {
    if claims.roles.is_empty() {
        return Vec::new();
    }
    let rows = Rows::of(file, contents);
    let said = claims.roles.iter().filter(|(_, _, el)| el.attr("id").is_some()).filter_map(|(at, child, el)| match rows.stand(*at, el)? {
        Stand::Says(role) => Some(((at.0, Part::Role(role)), *at, *child)),
        Stand::Gone | Stand::Beside => None,
    });
    said.collect()
}
