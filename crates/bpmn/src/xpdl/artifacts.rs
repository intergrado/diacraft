//! Artifacts and data: annotations, groups, data objects and data stores.

use std::sync::Arc;

use super::front::{Front, reference};
use super::ids::{Home, Named};
use super::part::Part;
use crate::error::Error;
use crate::model::{DataRole, Kind};
use crate::notes::{case, class};
use crate::raw::{Origin, Owner, Ref};

/// The words of `ArtifactType`.
const ARTIFACTS: [(&str, Artifact); 3] = [("Annotation", Artifact::Annotation), ("DataObject", Artifact::DataObject), ("Group", Artifact::Group)];

/// What an artifact is.
#[derive(Clone, Copy)]
enum Artifact {
    Annotation,
    DataObject,
    Group,
}

impl<'a> Front<'a> {
    pub(super) fn artifact(&mut self, part: &Part<'a>, home: Home) -> Result<(), Error> {
        if part.word("ArtifactType").is_none() {
            self.raw.notes.add(class::ELEMENT_UNSUPPORTED, "Artifact");
        }
        match self.choose(part, "ArtifactType", &ARTIFACTS) {
            Some(Artifact::Annotation) => self.annotation(part, home),
            Some(Artifact::DataObject) => self.data_artifact(part, home),
            Some(Artifact::Group) => self.group(part, home),
            None => Ok(()),
        }
    }

    fn annotation(&mut self, part: &Part<'a>, home: Home) -> Result<(), Error> {
        let at = self.node(part, home, (Named::Artifact, Origin::Annotation), Kind::Annotation)?;
        if part.word("TextAnnotation").is_some() {
            let text = self.text(part, "TextAnnotation", part.word("Id").unwrap_or_default());
            if let Some(node) = self.raw.nodes.get_mut(at) {
                node.text = text;
            }
        }
        Ok(())
    }

    /// Adds an artifact that is a data object, which its `DataObject` says more of.
    fn data_artifact(&mut self, part: &Part<'a>, home: Home) -> Result<(), Error> {
        let object = part.part("DataObject");
        let kind = self.data_kind(object, part.word("Id").unwrap_or_default(), DataRole::Plain);
        let at = self.node(part, home, (Named::Artifact, Origin::DataObjectReference), kind)?;
        if let Some(id) = part.word("Id") {
            self.ids.lend(Named::Data, home, id, at);
        }
        let Some(object) = object.filter(|_| part.word("Name").is_none()) else { return Ok(()) };
        let name = self.text(object, "Name", part.word("Id").unwrap_or_default());
        if let Some(node) = self.raw.nodes.get_mut(at) {
            node.text = Arc::clone(&name);
            node.name = name;
        }
        Ok(())
    }

    /// Adds a group. Its label is its category's name, else its own by one of three names.
    fn group(&mut self, part: &Part<'a>, home: Home) -> Result<(), Error> {
        let at = self.node(part, home, (Named::Artifact, Origin::Group), Kind::Group)?;
        let id = part.word("Id").unwrap_or_default();
        let group = part.part("Group");
        let category = group.and_then(|group| group.part("Category"));
        let holders = [(category, "Name"), (group, "Name"), (Some(part), "Group"), (Some(part), "Name")];
        let holder =
            holders.into_iter().find_map(|(holder, attribute)| holder.filter(|holder| holder.word(attribute).is_some()).zip(Some(attribute)));
        let Some((holder, attribute)) = holder else { return Ok(()) };
        let label = self.text(holder, attribute, id);
        let value = self.raw.categories.len();
        self.raw.categories.push(label);
        if let Some(node) = self.raw.nodes.get_mut(at) {
            node.refers = Some(Ref { id: None, found: Some(Owner::CategoryValue(value)), attribute });
        }
        Ok(())
    }

    /// Adds a data object, an input or an output of a process.
    pub(super) fn data(&mut self, part: &Part<'a>, home: Home) -> Result<(), Error> {
        let (origin, role) = match part.name() {
            "DataInput" => (Origin::ProcessData, DataRole::Input),
            "DataOutput" => (Origin::ProcessData, DataRole::Output),
            _ => (Origin::DataObjectReference, DataRole::Plain),
        };
        let kind = self.data_kind(Some(part), part.word("Id").unwrap_or_default(), role);
        self.node(part, home, (Named::Data, origin), kind)?;
        Ok(())
    }

    pub(super) fn store_reference(&mut self, part: &Part<'a>, home: Home) -> Result<(), Error> {
        let at = self.node(part, home, (Named::Data, Origin::DataStoreReference), Kind::Store)?;
        let named = part.word("DataStoreRef");
        let found = named.and_then(|id| self.ids.anywhere(Named::Store, id)).map(Owner::Node);
        if let Some(node) = self.raw.nodes.get_mut(at) {
            node.refers = named.map(|_| Ref { found, ..reference(part, "DataStoreRef") });
        }
        if part.word("State").is_some() {
            // A data store's shape has no place for a state.
            self.raw.notes.add(class::NOT_CARRIED, &case(part.word("Id").unwrap_or_default(), "State"));
        }
        Ok(())
    }

    /// Reads the data stores of the package. None is drawn: the references to it are.
    pub(super) fn stores(&mut self, package: &Part<'a>) -> Result<(), Error> {
        for part in package.listed("DataStores", "DataStore") {
            self.node(part, Home::default(), (Named::Store, Origin::DataStore), Kind::Store)?;
        }
        Ok(())
    }

    /// What `object` says of the data element called `id`: its state, and whether it is a collection.
    fn data_kind(&mut self, object: Option<&Part<'a>>, id: &str, role: DataRole) -> Kind {
        let state = object.map(|object| self.text(object, "State", id)).unwrap_or_default();
        Kind::Data { is_collection: object.is_some_and(holds_many), state, role }
    }
}

/// Whether a field or a parameter of the data object `object` is an array.
fn holds_many(object: &Part<'_>) -> bool {
    let is_array = |part: &Part<'_>| matches!(part.name(), "DataField" | "FormalParameter") && part.flag("IsArray", false);
    object.parts.iter().any(|part| is_array(part) || matches!(part.name(), "DataFields" | "FormalParameters") && part.parts.iter().any(is_array))
}
