//! The end of the giving: the root elements go into the drawing, and what was kept and left out is counted.

use super::{Detail, Held, Kept, Unless};
use crate::model::{Drawing, NamedRoot, Of, RootRef, Settings};
use crate::notes::class;

impl Kept<'_> {
    /// Puts the root elements of the file into `drawing`, and those that nothing drawn leads to among the names of the drawing itself.
    pub(crate) fn finish(&mut self, drawing: &mut Drawing) {
        let found = self.roots.finish(&self.named);
        let sources = self.roots.details().filter(|(detail, _)| detail.is_given).filter_map(|(detail, _)| detail.source);
        self.whole.extend(sources.map(std::ptr::from_ref));
        if found.places.iter().any(Option::is_none) {
            each(drawing, |settings| settings.names.retain_mut(|named| lead(named, &found.places)));
        }
        let of_document = found.roots.iter().enumerate().filter(|(_, root)| root.is_of_document);
        drawing.settings.names.extend(of_document.map(|(place, root)| NamedRoot { id: root.id.clone(), root: RootRef::Place(place) }));
        drawing.roots = found.roots;
    }

    /// Counts the details in the notes of `drawing`: those that it holds, and those that are left out. What stands on an element that nothing drawn holds is counted in
    /// silence.
    pub(super) fn count(&self, drawing: &mut Drawing) {
        let mut count = 0_u64;
        let mut told = |detail: &Detail<'_>, counts: bool| {
            count = count.saturating_add(u64::from(counts));
            detail.missed.tell(&mut drawing.notes);
        };
        for (detail, _) in self.roots.details().filter(|(_, is_shown)| !is_shown) {
            told(detail, detail.is_given);
        }
        let mut said_again = 0_u64;
        for held in &self.held {
            for detail in held.details.iter().filter(|detail| detail.is_given) {
                let is_kept = detail.says.is_some();
                told(detail, is_kept);
                said_again = said_again.saturating_add(u64::from(is_kept && held.is_said_again(detail)));
            }
        }
        if count > 0 {
            drawing.notes.count(class::DETAILS_KEPT, count);
        }
        drawing.said_again = said_again;
        let unheld = self.held.iter().filter(|held| !held.is_offered && !held.is_twice).flat_map(|held| {
            let is_counted = move |detail: &&Detail<'_>| detail.unless == Unless::Nothing && !held.is_said_again(detail);
            held.details.iter().filter(is_counted)
        });
        let unheld = unheld.count();
        drawing.passed_over = drawing.passed_over.saturating_add(u64::try_from(unheld).unwrap_or(u64::MAX));
    }
}

impl Held<'_> {
    /// Whether a file made of the drawing says `detail` in its own way: the direction of a gateway follows its flows, and a process, a global task, a data object and a data
    /// store are called after the page, the call or the reference that stands for them.
    fn is_said_again(&self, detail: &Detail<'_>) -> bool {
        match detail.name {
            "gatewayDirection" => true,
            "name" => matches!(self.part.of, Of::Process | Of::Behind) || matches!(self.was, "dataObject" | "dataStore"),
            _ => false,
        }
    }
}

/// Makes `named` lead to the place that its root element has among those that are kept. → whether it is one of them.
fn lead(named: &mut NamedRoot, places: &[Option<usize>]) -> bool {
    let RootRef::Place(place) = &mut named.root else { return false };
    let found = places.get(*place).copied().flatten();
    *place = found.unwrap_or(*place);
    found.is_some()
}

/// Hands the entry of each holder in `drawing` to `change`.
fn each(drawing: &mut Drawing, mut change: impl FnMut(&mut Settings)) {
    for page in &mut drawing.pages {
        change(&mut page.settings);
        for pool in &mut page.pools {
            change(&mut pool.settings);
            pool.lanes.iter_mut().for_each(|lane| change(&mut lane.settings));
        }
        page.nodes.iter_mut().for_each(|node| change(&mut node.settings));
        for link in &mut page.links {
            change(&mut link.settings);
            link.envelope.iter_mut().for_each(|envelope| change(&mut envelope.settings));
        }
    }
    drawing.resources.iter_mut().for_each(|one| change(&mut one.settings));
    change(&mut drawing.settings);
}
