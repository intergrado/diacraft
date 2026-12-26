//! The drawing's list of resources as `bpmn.resources` gives it, and the words that part the names of a role.

use serde_json::Value;

/// The list and what activities name that it lacks.
#[derive(Clone, Debug, Default)]
pub(crate) struct Catalogue {
    pub(crate) resources: Vec<Entry>,
    /// The names that activities show and the list lacks.
    pub(crate) unlisted: Vec<String>,
}

/// One resource of the list.
#[derive(Clone, Debug)]
pub(crate) struct Entry {
    pub(crate) number: u32,
    pub(crate) name: String,
    /// `role` or `entity`.
    pub(crate) kind: String,
    /// How many activities name it.
    pub(crate) used: u64,
}

impl Catalogue {
    pub(crate) fn of(answer: &Value) -> Catalogue {
        let text = |v: &Value, key: &str| v[key].as_str().unwrap_or_default().to_owned();
        let resources: Option<Vec<Entry>> = answer["resources"].as_array().map(|all| {
            all.iter()
                .map(|one| Entry {
                    number: one["resource"].as_u64().and_then(|n| u32::try_from(n).ok()).unwrap_or(0),
                    name: text(one, "name"),
                    kind: text(one, "kind"),
                    used: one["used"].as_u64().unwrap_or(0),
                })
                .collect()
        });
        let unlisted: Option<Vec<String>> = answer["unlisted"].as_array().map(|all| all.iter().map(|one| text(one, "name")).collect());
        Catalogue { resources: resources.unwrap_or_default(), unlisted: unlisted.unwrap_or_default() }
    }

    pub(crate) fn find(&self, number: u32) -> Option<&Entry> {
        self.resources.iter().find(|one| one.number == number)
    }

    /// The place of the resource `number` in the list.
    pub(crate) fn place_of(&self, number: u32) -> Option<usize> {
        self.resources.iter().position(|one| one.number == number)
    }

    /// Whether the list holds `name`, in any letter case.
    pub(crate) fn holds(&self, name: &str) -> bool {
        self.resources.iter().any(|one| same(&one.name, name))
    }
}

/// Whether two names are one resource's: letter case does not count.
pub(crate) fn same(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// The names of a value of a Shape Data row, which parts them by `;`.
pub(crate) fn names_of_value(value: &str) -> Vec<String> {
    value.split(';').map(str::trim).filter(|name| !name.is_empty()).map(str::to_owned).collect()
}

/// The names as the window shows them: parted by "; ".
pub(crate) fn parted(names: &[String]) -> String {
    names.join("; ")
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/features/resources/names/tests.rs"]
mod tests;
