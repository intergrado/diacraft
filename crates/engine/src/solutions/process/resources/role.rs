//! The four things an activity says of its resources.

/// What a resource is to an activity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Role {
    /// Who does the work.
    Responsible,
    /// Who answers for it.
    Accountable,
    /// Who is asked before it.
    Consulted,
    /// Who is told when it is done.
    Informed,
}

impl Role {
    pub(crate) const ALL: [Role; 4] = [Role::Responsible, Role::Accountable, Role::Consulted, Role::Informed];

    /// The Shape Data row that holds the names.
    pub(crate) fn row(self) -> &'static str {
        match self {
            Role::Responsible => "BpmnResponsible",
            Role::Accountable => "BpmnAccountable",
            Role::Consulted => "BpmnConsulted",
            Role::Informed => "BpmnInformed",
        }
    }

    pub(super) fn label(self) -> &'static str {
        match self {
            Role::Responsible => "Responsible",
            Role::Accountable => "Accountable",
            Role::Consulted => "Consulted",
            Role::Informed => "Informed",
        }
    }

    /// The word that a command takes and answers.
    pub(crate) fn word(self) -> &'static str {
        match self {
            Role::Responsible => "responsible",
            Role::Accountable => "accountable",
            Role::Consulted => "consulted",
            Role::Informed => "informed",
        }
    }

    /// The role whose row is `row`.
    pub(crate) fn of_row(row: &str) -> Option<Role> {
        Role::ALL.into_iter().find(|role| role.row() == row)
    }
}
