//! What a list of scenarios shows of one.

use diacraft_sim::Level;

use super::Scenario;

/// A scenario as a list shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Head {
    pub id: String,
    /// Its name, or its id when it has none.
    pub name: String,
    pub level: Level,
    /// The id of the scenario it takes values from. A name that no scenario has counts as none.
    pub inherits: Option<String>,
    /// The scenario whose results it holds. Such a scenario is neither run nor edited.
    pub output_of: Option<String>,
    /// How many elements it has values for.
    pub entries: usize,
}

impl Head {
    /// The head of `scenario`, which takes values from `parent`.
    pub(super) fn of(scenario: &Scenario, parent: Option<&&str>) -> Head {
        Head {
            id: scenario.id().to_owned(),
            name: scenario.name().to_owned(),
            level: scenario.level(),
            inherits: parent.map(|id| (*id).to_owned()),
            output_of: scenario.shell.attr("result").map(str::to_owned),
            entries: scenario.len(),
        }
    }
}
