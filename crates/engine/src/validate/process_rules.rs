//! The rules of the DiaCraft BPMN Rule Set that compare the things of a drawing with each other (section E):
//! what has the name of another, what is drawn twice, what has no partner, and an event that may not stand where it is attached.
//!
//! [`ProcessReads`] reads each page once for all of them, and takes what a read costs from the steps of the check before it reads. A page that is too large to read as a process is
//! [`Stop::NotRead`]: the rules that need it are not run there, and those that do not are.

mod attached;
mod flows;
mod links;
mod names;
mod page_read;
mod reads;
mod starts;

pub(super) use reads::{ProcessReads, Stop};

use diacraft_doc::{Document, Page};

use crate::validate::MAX_CHECK_STEPS;

/// What a rule found on one page.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Compared {
    /// The shapes it raises an issue on, each once and in the order of the page; nothing for the page itself.
    pub(super) at: Vec<Option<u32>>,
    /// How many things it looked at.
    pub(super) looked_at: usize,
    /// For a rule about doubled things, the shapes of the page in their groups; empty for any other rule.
    pub(super) groups: Vec<Vec<u32>>,
}

/// A rule that compares the things of a drawing with each other.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ProcessRule {
    /// An event whose type and trigger may not be attached to that kind of activity.
    BoundaryEventNotAllowed,
    /// A page without a name.
    PageWithoutName,
    /// A page with the name of another.
    DuplicatePageName,
    /// A flow that joins the same two shapes as another of its kind.
    DuplicateFlow,
    /// A lane with the name of another of its pool.
    DuplicateLaneName,
    /// A phase with the name of another of its pool.
    DuplicatePhaseName,
    /// A catching link event with the name of another in its process.
    DuplicateLinkCatch,
    /// A catching link event that no throwing one leads to.
    LinkCatchWithoutThrow,
    /// A throwing link event that leads to no catching one.
    LinkThrowWithoutCatch,
    /// A start event with no trigger beside another in its process.
    SeveralNoneStartEvents,
    /// A pool with the name of another of the drawing.
    DuplicatePoolName,
    /// An activity, an event or a gateway with the name of another in its process.
    DuplicateElementName,
}

impl ProcessRule {
    /// The `NameU` of the rule.
    #[must_use]
    pub const fn name_u(self) -> &'static str {
        match self {
            ProcessRule::BoundaryEventNotAllowed => "BoundaryEventNotAllowed",
            ProcessRule::PageWithoutName => "PageWithoutName",
            ProcessRule::DuplicatePageName => "DuplicatePageName",
            ProcessRule::DuplicateFlow => "DuplicateFlow",
            ProcessRule::DuplicateLaneName => "DuplicateLaneName",
            ProcessRule::DuplicatePhaseName => "DuplicatePhaseName",
            ProcessRule::DuplicateLinkCatch => "DuplicateLinkCatch",
            ProcessRule::LinkCatchWithoutThrow => "LinkCatchWithoutThrow",
            ProcessRule::LinkThrowWithoutCatch => "LinkThrowWithoutCatch",
            ProcessRule::SeveralNoneStartEvents => "SeveralNoneStartEvents",
            ProcessRule::DuplicatePoolName => "DuplicatePoolName",
            ProcessRule::DuplicateElementName => "DuplicateElementName",
        }
    }

    /// What the rule raises on `page`, within `steps`, from which it takes what it spends.
    pub(super) fn found_on(self, reads: &mut ProcessReads<'_>, page: &Page, steps: &mut u64) -> Result<Compared, Stop> {
        reads.allot(*steps);
        let found = self.compare(reads, page);
        *steps = reads.steps_left();
        found
    }

    /// The shapes of `page` that are doubled with the shape `id`, itself among them, as the page stands; empty where the rule finds no such group.
    pub(super) fn group_of(self, doc: &Document, page: u32, id: u32) -> Vec<u32> {
        let Some(page) = doc.page(page) else { return Vec::new() };
        let mut steps = MAX_CHECK_STEPS;
        let found = self.found_on(&mut ProcessReads::new(doc), page, &mut steps);
        let group = found.ok().and_then(|found| found.groups.into_iter().find(|group| group.contains(&id)));
        group.unwrap_or_default()
    }

    fn compare(self, reads: &mut ProcessReads<'_>, page: &Page) -> Result<Compared, Stop> {
        match self {
            ProcessRule::BoundaryEventNotAllowed => attached::not_allowed(reads, page),
            ProcessRule::PageWithoutName => names::page_without_name(reads, page),
            ProcessRule::DuplicatePageName => names::of_pages(reads, page),
            ProcessRule::DuplicateFlow => flows::doubled(reads, page),
            ProcessRule::DuplicateLaneName => names::of_lanes(reads, page),
            ProcessRule::DuplicatePhaseName => names::of_phases(reads, page),
            ProcessRule::DuplicateLinkCatch => links::doubled_catches(reads, page),
            ProcessRule::LinkCatchWithoutThrow => links::catches_without_throw(reads, page),
            ProcessRule::LinkThrowWithoutCatch => links::throws_without_catch(reads, page),
            ProcessRule::SeveralNoneStartEvents => starts::several(reads, page),
            ProcessRule::DuplicatePoolName => names::of_pools(reads, page),
            ProcessRule::DuplicateElementName => names::of_elements(reads, page),
        }
    }
}
