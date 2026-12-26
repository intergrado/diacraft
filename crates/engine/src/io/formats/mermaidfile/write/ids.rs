//! The id of a node or a subgraph.

use std::collections::HashSet;

use diacraft_mermaid::is_plain_id;

/// The ids given so far, to the shapes in drawing order.
#[derive(Debug, Default)]
pub(super) struct Ids {
    given: HashSet<String>,
}

impl Ids {
    /// The id of the shape `shape` named `name`, whose master is called `master`: the name when it was given to the shape, is plain and no shape before it has it, else `n` and the
    /// shape's number.
    pub(super) fn take(&mut self, name: Option<&str>, master: Option<&str>, shape: u32) -> String {
        if let Some(name) = name.filter(|name| was_given(name, master) && is_plain_id(name))
            && self.given.insert(name.to_owned())
        {
            return name.to_owned();
        }
        format!("n{shape}")
    }
}

/// Whether the name was given to the shape: it is not its master's name, alone or with a point and a number after it.
fn was_given(name: &str, master: Option<&str>) -> bool {
    let Some(rest) = master.and_then(|master| name.strip_prefix(master)) else { return true };
    let is_numbered = rest.strip_prefix('.').is_some_and(|number| !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit()));
    !rest.is_empty() && !is_numbered
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/io/formats/mermaidfile/write/ids/tests.rs"]
mod tests;
