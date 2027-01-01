//! What a shape does: the roles of the Select by Type dialog, and which of them a shape holds.

use diacraft_doc::{CellAddr, RowKey, Shape, SheetRef};

use super::text_of;
use crate::draw::Reader;
use crate::draw::ties::{TARGET, Ties};

/// What a shape does, as the dialog's Shape role list has it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Connector,
    Container,
    Callout,
}

impl Role {
    pub const ALL: [Role; 3] = [Role::Connector, Role::Container, Role::Callout];

    pub const fn word(self) -> &'static str {
        match self {
            Role::Connector => "connector",
            Role::Container => "container",
            Role::Callout => "callout",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Role::Connector => "Connectors",
            Role::Container => "Containers",
            Role::Callout => "Callouts",
        }
    }

    pub fn from_word(word: &str) -> Option<Role> {
        Role::ALL.into_iter().find(|r| r.word().eq_ignore_ascii_case(word.trim()))
    }
}

/// The roles of a shape, in the order of [`Role::ALL`]. A one-dimensional shape is a connector. One whose `User.msvStructureType` says Container
/// or List is a container (a list is also a container). One that says Callout, or that is tied to a shape it
/// points at, is a callout.
pub(super) fn roles_of(reader: &Reader<'_>, sheet: &SheetRef, shape: &Shape) -> [bool; 3] {
    let connector = reader.is_one_d(sheet);
    let addr = CellAddr::in_row("User", None, RowKey::name("msvStructureType"), "Value");
    let structure = text_of(reader, sheet, &addr);
    let structure = structure.as_deref().map(str::trim);
    let container = matches!(structure, Some("Container" | "List"));
    let callout = structure == Some("Callout") || Ties::of_shape(shape).is_some_and(|t| !t.targets(TARGET).is_empty());
    [connector, container, callout]
}

/// Whether the shape holds one of the `roles`.
pub(super) fn has_role(reader: &Reader<'_>, sheet: &SheetRef, shape: &Shape, roles: &[Role]) -> bool {
    Role::ALL.into_iter().zip(roles_of(reader, sheet, shape)).any(|(role, held)| held && roles.contains(&role))
}
