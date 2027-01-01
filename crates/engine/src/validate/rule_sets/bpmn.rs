//! The set `BPMN 2.0`: the rules of the reference's set by name, category, target and place, with DiaCraft's own descriptions and expressions.
//!
//! Four files list the rules, each those of some kinds of shape: `start_end`, `intermediate`, `gateways_activities` and `flows_artifacts`. [`words`] is what their expressions are
//! written with.

pub mod words;

mod flows_artifacts;
mod gateways_activities;
mod intermediate;
mod start_end;

use std::sync::{Arc, LazyLock};

use diacraft_doc::{Rule, RuleSet};

use super::{BPMN_SET, rule};

/// The `NameU` of the rule about messages.
pub(crate) const MESSAGE_RULE: &str = "FlowToFromMessages";

/// A rule as its file lists it.
struct Row {
    /// Its place in the set, from 1, which is its `ID` too.
    place: u32,
    name_u: &'static str,
    category: &'static str,
    /// The description: what the Rule column of the Issues pane says.
    words: &'static str,
    /// 0 for the shapes, 1 for the pages.
    target: u32,
    filter: fn() -> String,
    test: fn() -> String,
}

/// The set `BPMN 2.0`: no name of its own, its 76 rules in the order of their places, each with its place as its `ID`, which an import keeps.
#[must_use]
pub fn bpmn() -> RuleSet {
    let files = [start_end::RULES, intermediate::RULES, gateways_activities::RULES, flows_artifacts::RULES];
    let mut rows: Vec<&Row> = files.into_iter().flatten().collect();
    rows.sort_by_key(|row| row.place);
    let made = |row: &Row| Rule { id: row.place, ..rule(row.name_u, row.category, row.words, row.target, (row.filter)(), (row.test)()) };
    RuleSet {
        name_u: Arc::from(BPMN_SET),
        description: Arc::from("Checks that the events, activities, gateways and flows of a BPMN process are joined as BPMN 2.0 asks."),
        enabled: true,
        hidden: Some(false),
        rules: rows.into_iter().map(made).collect(),
        ..RuleSet::default()
    }
}

/// DiaCraft's own rule about messages, which a check works out in place of a file's.
pub(crate) fn message_rule() -> Option<&'static Rule> {
    static OURS: LazyLock<Option<Rule>> = LazyLock::new(|| bpmn().rules.into_iter().find(|rule| &*rule.name_u == MESSAGE_RULE));
    OURS.as_ref()
}
