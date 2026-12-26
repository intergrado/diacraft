//! The rules that code serves, run page by page.

use std::collections::HashMap;
use std::collections::hash_map::Entry;

use diacraft_doc::{Document, Page};

use super::process_rules::{ProcessReads, Stop};
use super::rule_sets::Served;
use super::subprocess_rules::Findings;
use super::{Cut, MAX_TARGETS, Places, Unlooked};
use crate::draw::overlap;

/// What code finds in a drawing. **What a rule finds on a page is worked out once in a check**, however many rule sets hold the rule, and so is what the rules read of the drawing.
pub(super) struct ByCode<'d> {
    doc: &'d Document,
    on_sub_process_pages: Findings,
    reads: ProcessReads<'d>,
    on_pages: HashMap<(Served, u32), OnPage>,
}

/// What a rule found on the pages of a drawing.
#[derive(Debug, Default)]
pub(super) struct ByRule {
    pub(super) at: Places,
    /// What it did not come to.
    pub(super) unlooked: Unlooked,
    pub(super) notes: Vec<String>,
}

/// What a rule found on one page.
#[derive(Debug, Default)]
struct OnPage {
    /// The shapes it raises an issue on; nothing for the page itself.
    at: Vec<Option<u32>>,
    /// The shapes it did not come to.
    left: Vec<u32>,
    /// Whether it stopped at the most pairs of shapes that are measured on a page.
    is_cut: bool,
    /// Why it was not run on the page.
    not_run: Option<String>,
    /// How many things it looked at, for a rule that does not look at each shape of the page.
    looked_at: usize,
}

impl<'d> ByCode<'d> {
    pub(super) fn new(doc: &'d Document) -> ByCode<'d> {
        ByCode { doc, on_sub_process_pages: Findings::default(), reads: ProcessReads::new(doc), on_pages: HashMap::new() }
    }

    /// Runs the rule that `served` serves and a note calls `named` on each page that is no background. It adds what it looks at to `targets_seen` and takes what it spends from
    /// `steps_left`; where the check comes to its end by either, the rule has found nothing.
    pub(super) fn run(&mut self, served: Served, named: &str, targets_seen: &mut usize, steps_left: &mut u64) -> Result<ByRule, Cut> {
        let doc = self.doc;
        let is_paid_by_shape = !matches!(served, Served::Process(_));
        let mut found = ByRule::default();
        for page in doc.pages.iter().filter(|page| !page.background) {
            if is_paid_by_shape {
                look_at(page.shapes.len(), targets_seen)?;
            }
            let on_page = match self.on_pages.entry((served, page.id)) {
                Entry::Occupied(known) => known.into_mut(),
                Entry::Vacant(new) => new.insert(found_on(doc, page, served, &mut self.on_sub_process_pages, &mut self.reads, steps_left)?),
            };
            if !is_paid_by_shape {
                look_at(on_page.looked_at.max(1), targets_seen)?;
            }
            take_in(on_page, page.id, named, &mut found);
        }
        Ok(found)
    }
}

/// Counts `targets` more that the check looks at.
fn look_at(targets: usize, targets_seen: &mut usize) -> Result<(), Cut> {
    *targets_seen = targets_seen.saturating_add(targets);
    if *targets_seen > MAX_TARGETS { Err(Cut::Targets) } else { Ok(()) }
}

/// What the rule that `served` serves finds on `page`.
fn found_on(
    doc: &Document,
    page: &Page,
    served: Served,
    on_sub_process_pages: &mut Findings,
    reads: &mut ProcessReads<'_>,
    steps_left: &mut u64,
) -> Result<OnPage, Cut> {
    let listed = |shapes: &[u32]| OnPage { at: shapes.iter().copied().map(Some).collect(), ..OnPage::default() };
    Ok(match served {
        Served::Overlaps => {
            let found = overlap::overlapping(doc, page.id);
            OnPage { left: found.left, is_cut: found.cut, ..listed(&found.shapes) }
        }
        Served::PoolOnSubProcessPage => listed(on_sub_process_pages.pools(doc, page.id)),
        Served::SubProcessWithoutPage => listed(on_sub_process_pages.without_page(doc, page.id)),
        Served::Process(rule) => match rule.found_on(reads, page, steps_left) {
            Ok(found) => OnPage { at: found.at, looked_at: found.looked_at, ..OnPage::default() },
            Err(Stop::NotRead(why)) => OnPage { not_run: Some(why), ..OnPage::default() },
            Err(Stop::OutOfSteps) => return Err(Cut::Work),
        },
    })
}

/// Takes in what a rule found on the page `page`: where its issues are, what of the page it did not come to, and a note when that is something.
fn take_in(on_page: &OnPage, page: u32, named: &str, found: &mut ByRule) {
    found.at.extend(on_page.at.iter().map(|shape| (Some(page), *shape)));
    found.unlooked.places.extend(on_page.left.iter().map(|shape| (Some(page), Some(*shape))));
    if on_page.is_cut {
        found
            .notes
            .push(format!("page {page} holds more shapes, or pairs of shapes, than the check of overlapping shapes measures, and it stopped there"));
    }
    if let Some(why) = &on_page.not_run {
        found.unlooked.pages.insert(page);
        found.notes.push(format!("{named} was not run on page {page}: {why}"));
    }
}
