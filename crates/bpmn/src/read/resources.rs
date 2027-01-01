//! The resources of a file and the roles of its activities. Whoever reads resources for something else than the drawing reads them here.
//!
//! A role of an activity goes by its name into the row of Accountable, Consulted or Informed, a role named "Simulation" goes into none, and any other goes into Responsible. A role that
//! goes into no row, and whatever it holds that no row has a place for, is a technical detail of the activity, which holds such a role whole. A role of a process or of a
//! global task is no role of an activity, and is a detail of that.

use diacraft_container::xml::El;

use super::{Documentation, Reader};
use crate::error::Error;
use crate::model::Of;
use crate::notes::class;
use crate::raw::{NamedRole, Owner, RawResource, RawRole};
use crate::schema::is_role;
use crate::write::model::RoleKind;

impl<'a> Reader<'a> {
    /// Reads a root `resource`: its name and its kind.
    pub(super) fn resource(&mut self, el: &'a El) -> Result<(), Error> {
        let at = self.raw.resources.len();
        let id = self.own(el, Owner::Resource(at));
        let is_entity = self.foreign(el, id)?.attribute("kind").is_some_and(|kind| kind.trim().eq_ignore_ascii_case("Entity"));
        let settings = self.kept(el, Of::Element, id)?.into_iter().collect();
        let name = self.words(el, "name", id);
        let mut documentation = Documentation::new();
        self.parts(el, |reader, child| {
            reader.other("resource", child, &mut documentation);
            Ok(())
        })?;
        self.raw.resources.push(RawResource { id: id.into(), name, is_entity, settings });
        Ok(())
    }

    /// Reads the role `el` of the node at `at`. → whether it was one.
    pub(super) fn role(&mut self, el: &'a El, at: usize) -> Result<bool, Error> {
        if !is_role(el.local()) {
            return Ok(false);
        }
        let id = self.own(el, Owner::Role(self.raw.roles.len()));
        // The data of the simulation says again whom that asks for.
        let kind = Some(RoleKind::of_name(el.attr("name").unwrap_or_default())).filter(|kind| *kind != RoleKind::Simulation);
        let mut reference = None;
        self.parts(el, |reader, child| {
            match child.local() {
                "resourceRef" => reference = Some(reader.text_reference(child, "resourceRef")),
                "resourceAssignmentExpression" | "resourceParameterBinding" | "documentation" | "extensionElements" => {}
                local => reader.raw.notes.add(class::ELEMENT_UNSUPPORTED, local),
            }
            Ok(())
        })?;
        if !id.is_empty() {
            self.raw.roles.push(NamedRole { node: at, reference });
        }
        if let (Some(kind), Some(reference), Some(node)) = (kind, reference, self.raw.nodes.get_mut(at)) {
            node.tags.role_refs.push(RawRole { kind, reference });
        }
        Ok(true)
    }
}
