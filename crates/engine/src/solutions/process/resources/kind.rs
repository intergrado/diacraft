//! What a resource is.

/// Whether a resource is a role that a person has, or an entity: an organisation, a system, a machine.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Kind {
    #[default]
    Role,
    Entity,
}

impl Kind {
    const ALL: [Kind; 2] = [Kind::Role, Kind::Entity];

    /// The word that the drawing keeps. It is not translated.
    pub(super) fn stored(self) -> &'static str {
        match self {
            Kind::Role => "Role",
            Kind::Entity => "Entity",
        }
    }

    /// The word that a command takes and answers.
    pub(crate) fn word(self) -> &'static str {
        match self {
            Kind::Role => "role",
            Kind::Entity => "entity",
        }
    }

    /// The kind that `text` names, in any letter case; `None` for a word that is neither.
    pub(crate) fn read(text: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|kind| text.trim().eq_ignore_ascii_case(kind.word()))
    }
}
