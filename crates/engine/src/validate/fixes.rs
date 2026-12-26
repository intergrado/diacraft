//! The fix that the one button of an issue runs: the table of the rules that have one ([`fixes`]). What each offers of a drawing as it stands is in [`offers`]. No fix runs by itself.
//!
//! A rule is found by the `NameU` of its set and its own, so a rule of a file's own set of the same names has the same fix.

pub(crate) mod offers;

use diacraft_doc::{Rule, RuleSet};

use crate::validate::process_rules::ProcessRule;
use crate::validate::rule_sets::{BPMN_SET, DIACRAFT_BPMN_SET, DIACRAFT_SET, FLOWCHART_SET, OVERLAP_RULE, WITHOUT_PAGE_RULE};

/// Every rule that has a fix.
static FIXES: &[(&str, &str, Fix)] = &[
    (DIACRAFT_SET, "LooseConnector", Fix::DeleteConnector),
    (FLOWCHART_SET, "UngluedConnector", Fix::DeleteConnector),
    (DIACRAFT_SET, OVERLAP_RULE, Fix::SelectBoth),
    (BPMN_SET, "SameSourceAndTarget", Fix::DeleteConnector),
    (BPMN_SET, "NoTargetOrSource", Fix::DeleteConnector),
    (BPMN_SET, "NoTargetOrSourceAssociation", Fix::DeleteConnector),
    (BPMN_SET, "SequenceFlowCrossingPoolBoundary", Fix::ChangeToMessageFlow),
    (BPMN_SET, "MessageFlowSamePool", Fix::ChangeToSequenceFlow),
    doubles(ProcessRule::DuplicateFlow),
    doubles(ProcessRule::DuplicateLaneName),
    doubles(ProcessRule::DuplicatePhaseName),
    doubles(ProcessRule::DuplicateLinkCatch),
    doubles(ProcessRule::DuplicatePoolName),
    doubles(ProcessRule::DuplicateElementName),
    (DIACRAFT_BPMN_SET, "LinkEventWithoutName", Fix::EditText),
    (DIACRAFT_BPMN_SET, WITHOUT_PAGE_RULE, Fix::CreatePage),
];

/// What the one fix button of an issue does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fix {
    /// Deletes a connector with a loose end, or with one shape at both ends.
    DeleteConnector,
    /// Makes a sequence flow that joins two pools a message flow.
    ChangeToMessageFlow,
    /// Makes a message flow inside one pool a sequence flow.
    ChangeToSequenceFlow,
    /// Selects the shape and every shape that it overlaps.
    SelectBoth,
    /// Selects the shape and every shape of its group of doubled ones.
    SelectAll,
    /// Selects the shape and opens its text.
    EditText,
    /// Makes the page of a sub-process that has none.
    CreatePage,
}

impl Fix {
    /// The word of the fix in the answer of `process.issues`.
    #[must_use]
    pub const fn action(self) -> &'static str {
        match self {
            Fix::DeleteConnector => "delete_connector",
            Fix::ChangeToMessageFlow => "change_to_message_flow",
            Fix::ChangeToSequenceFlow => "change_to_sequence_flow",
            Fix::SelectBoth => "select_both",
            Fix::SelectAll => "select_all",
            Fix::EditText => "edit_text",
            Fix::CreatePage => "create_page",
        }
    }
}

/// The rules that have a fix, each with the `NameU` of its set and its own.
#[must_use]
pub fn fixes() -> &'static [(&'static str, &'static str, Fix)] {
    FIXES
}

/// The fix of the rule `rule` of `set`.
fn fix_for(set: &RuleSet, rule: &Rule) -> Option<Fix> {
    FIXES.iter().find(|(name, own, _)| *name == &*set.name_u && *own == &*rule.name_u).map(|(_, _, fix)| *fix)
}

/// The row of a rule of the DiaCraft BPMN Rule Set that finds doubled things.
const fn doubles(rule: ProcessRule) -> (&'static str, &'static str, Fix) {
    (DIACRAFT_BPMN_SET, rule.name_u(), Fix::SelectAll)
}
