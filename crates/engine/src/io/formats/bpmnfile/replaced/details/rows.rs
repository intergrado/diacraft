//! Which roles the person took out of an activity: those of a resource that stood in the row of the role in the old file and stands there no more in the new one.

use std::collections::{HashMap, HashSet};

use diacraft_bpmn::model::{Drawing, Of, Resource, RoleKind};
use diacraft_container::xml::El;

use super::super::places::On;

/// The rows of the activities that say who does the work, in both files. An activity is known by its id.
pub(super) struct Rows<'a> {
    /// The name of each resource of the old file, by the activity, the row and the id of the resource.
    old: HashMap<(&'a str, RoleKind, &'a str), &'a str>,
    /// The resources in the rows of the new file by their ids.
    ids: HashSet<(&'a str, RoleKind, &'a str)>,
    /// The same by their names, for a resource that has another id there.
    names: HashSet<(&'a str, RoleKind, &'a str)>,
}

impl<'a> Rows<'a> {
    pub(super) fn of(old: &'a Drawing, new: &'a Drawing) -> Rows<'a> {
        Rows {
            old: filled(old).map(|(activity, kind, resource)| ((activity, kind, &*resource.id), &*resource.name)).collect(),
            ids: filled(new).map(|(activity, kind, resource)| (activity, kind, &*resource.id)).collect(),
            names: filled(new).map(|(activity, kind, resource)| (activity, kind, &*resource.name)).collect(),
        }
    }

    /// Whether `child`, a detail of the part `of` what stands on `on`, is a role whose resource the person took out of its row. One that no row said, such as one with an expression, is none.
    pub(super) fn is_taken_out(&self, on: On<'_>, of: Of, child: &El) -> bool {
        let (On::Element(activity), Of::Element) = (on, of) else { return false };
        // Only a role names a resource so.
        let Some(reference) = child.children_named("resourceRef").next().map(El::text) else { return false };
        let kind = RoleKind::of_name(child.attr("name").unwrap_or_default());
        let id = reference.trim();
        let Some(name) = self.old.get(&(activity, kind, id)) else { return false };
        !self.ids.contains(&(activity, kind, id)) && !self.names.contains(&(activity, kind, *name))
    }
}

/// Each name in a row of `drawing`: the id of the activity, the row and the resource. An activity without an id is not among them.
fn filled(drawing: &Drawing) -> impl Iterator<Item = (&str, RoleKind, &Resource)> {
    let activities = drawing.pages.iter().flat_map(|page| &page.nodes).filter(|node| !node.label.id.is_empty());
    activities.flat_map(|node| node.roles.iter().filter_map(|role| Some((&*node.label.id, role.kind, drawing.resources.get(role.resource)?))))
}
