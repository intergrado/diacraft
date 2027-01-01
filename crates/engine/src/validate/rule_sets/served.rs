//! The rules that code serves: how each is run, and which shapes it finds with one of its own.

use diacraft_doc::{Document, Rule, RuleSet};

use super::{DIACRAFT_BPMN_SET, DIACRAFT_SET, ELEMENT_NOT_ALLOWED_RULE, OVERLAP_RULE, WITHOUT_PAGE_RULE};
use crate::draw::overlap;
use crate::validate::process_rules::ProcessRule;

/// Every rule that code serves, found by the `NameU` of its set and its own.
const SERVED: &[(&str, &str, Served)] = &[
    (DIACRAFT_SET, OVERLAP_RULE, Served::Overlaps),
    (DIACRAFT_BPMN_SET, ELEMENT_NOT_ALLOWED_RULE, Served::PoolOnSubProcessPage),
    (DIACRAFT_BPMN_SET, WITHOUT_PAGE_RULE, Served::SubProcessWithoutPage),
    process(ProcessRule::BoundaryEventNotAllowed),
    process(ProcessRule::PageWithoutName),
    process(ProcessRule::DuplicatePageName),
    process(ProcessRule::DuplicateFlow),
    process(ProcessRule::DuplicateLaneName),
    process(ProcessRule::DuplicatePhaseName),
    process(ProcessRule::DuplicateLinkCatch),
    process(ProcessRule::LinkCatchWithoutThrow),
    process(ProcessRule::LinkThrowWithoutCatch),
    process(ProcessRule::SeveralNoneStartEvents),
    process(ProcessRule::DuplicatePoolName),
    process(ProcessRule::DuplicateElementName),
];

/// How code serves a rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Served {
    /// The shapes of a page that overlap another.
    Overlaps,
    /// The frames of the pools of a page that an embedded sub-process leads to.
    PoolOnSubProcessPage,
    /// The collapsed sub-processes of a page that lead to no page.
    SubProcessWithoutPage,
    /// What a rule finds that compares the things of a drawing with each other.
    Process(ProcessRule),
}

impl Served {
    /// How code serves the rule `rule` of `set`, or `None` for a rule that it does not serve.
    pub(crate) fn of(set: &RuleSet, rule: &Rule) -> Option<Served> {
        SERVED.iter().find(|(name, own, _)| *name == &*set.name_u && *own == &*rule.name_u).map(|(_, _, how)| *how)
    }

    /// The shapes of the page `page` that the rule finds with the shape `id`, which its fix works on too.
    pub(crate) fn found_with(self, doc: &Document, page: u32, id: u32) -> Vec<u32> {
        match self {
            Served::Overlaps => overlap::overlapping_with(doc, page, id),
            Served::Process(rule) => rule.group_of(doc, page, id),
            Served::PoolOnSubProcessPage | Served::SubProcessWithoutPage => Vec::new(),
        }
    }
}

/// The row of a rule of the DiaCraft BPMN Rule Set that compares the things of a drawing with each other.
const fn process(rule: ProcessRule) -> (&'static str, &'static str, Served) {
    (DIACRAFT_BPMN_SET, rule.name_u(), Served::Process(rule))
}
