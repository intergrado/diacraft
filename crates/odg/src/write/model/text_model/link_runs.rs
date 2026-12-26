//! The links of a text as runs of the paragraphs they stand in now, which a save from the model writes as it writes the runs the file had.

use std::borrow::Cow;
use std::cmp::Reverse;
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::sync::Arc;

use diacraft_doc::{OdfRun, OdfText, RawElement, Text, without_element_ids};
use diacraft_sort::SharedSort as _;

use super::Held;
use crate::links::{Links, count_links, link_element, listed_links};
use crate::write::model::runs_model::ModelText;
use crate::write::{WriteError, WriteWork};

/// The links of the text of a shape.
pub(super) struct LinkRuns {
    /// The links of each paragraph of the text that has one, by its number, **when an edit said where they stand**. Otherwise `None`: a paragraph has the links that the paragraph of the file has which
    /// it still is.
    standing: Option<HashMap<usize, Vec<OdfRun>>>,
    /// How many links of the file's stand nowhere, but for those that a person took out.
    pub(super) lost: usize,
}

impl LinkRuns {
    /// The links of `text`, whose paragraphs are those of `model`, by the markup `held` beside it: `matched` is the paragraph of the file that each still is.
    pub(super) fn of_text(
        (text, held): (&Text, Option<&OdfText>),
        model: &ModelText<'_>,
        matched: &[Option<Held<'_>>],
        work: &mut WriteWork,
    ) -> Result<LinkRuns, WriteError> {
        let Some(held) = held.filter(|held| count_links(held) > 0) else { return Ok(LinkRuns { standing: None, lost: 0 }) };
        let mut steps = 0u64;
        let listed = listed_links(text, held, &model.paras, &mut steps);
        work.charge_steps(usize::try_from(steps).unwrap_or(usize::MAX))?;
        let Some(Links { standing, lost, .. }) = listed else {
            let of_the_file: usize = matched.iter().flatten().map(|held| links_of_runs(held.runs()).count()).sum();
            return Ok(LinkRuns { standing: None, lost: count_links(held).saturating_sub(of_the_file) });
        };
        let mut runs: HashMap<usize, Vec<OdfRun>> = HashMap::new();
        // An id names one element: the first part of a link that was divided has it. The element of its other parts is made once, however many a list says it has.
        let mut unnamed_parts: HashMap<(usize, usize), Option<Arc<RawElement>>> = HashMap::new();
        for link in standing {
            let (Ok(from), Ok(to)) = (u32::try_from(link.at.from), u32::try_from(link.at.to)) else { continue };
            let element = match unnamed_parts.entry((link.paragraph, link.run)) {
                Entry::Vacant(first) => {
                    first.insert(None);
                    link.element
                }
                Entry::Occupied(mut later) => Arc::clone(later.get_mut().get_or_insert_with(|| unnamed(&link.element))),
            };
            runs.entry(link.at.paragraph).or_default().push(OdfRun { from, to, element: Some(element), ..OdfRun::default() });
        }
        Ok(LinkRuns { standing: Some(runs), lost })
    }

    /// The runs that the paragraph `at` of the text is written with, `own` being those of the paragraph of the file that it is: `own` as they are where its links are the ones that stand here, else those
    /// links and the runs of `own` that are none. Charged before the runs are looked at.
    pub(super) fn of_paragraph<'r>(&self, at: usize, own: &'r [OdfRun], work: &mut WriteWork) -> Result<Cow<'r, [OdfRun]>, WriteError> {
        let Some(standing) = &self.standing else { return Ok(Cow::Borrowed(own)) };
        let links = standing.get(&at).map_or(&[][..], Vec::as_slice);
        work.charge_steps(own.len().saturating_add(links.len()))?;
        if links_of_runs(own).map(place_and_element).eq(links.iter().map(place_and_element)) {
            return Ok(Cow::Borrowed(own));
        }
        // A link is round a span of the same characters.
        let mut runs: Vec<OdfRun> = links.iter().chain(own.iter().filter(|run| link_element(run).is_none())).cloned().collect();
        runs.shared_sort_by_key(|run| (run.from, Reverse(run.to)));
        Ok(Cow::Owned(runs))
    }

    /// Where the links among `runs` stand, in order.
    pub(super) fn ranges(runs: &[OdfRun]) -> Vec<(usize, usize)> {
        links_of_runs(runs).map(|run| (run.from as usize, run.to as usize)).collect()
    }
}

/// `stretches`, each cut where a link of `links` that it lies over the end of begins or ends: elements nest, so what is written round part of a link is written inside it. Both lists are in order, and no link
/// lies over another.
pub(super) fn cut_at_links(stretches: Vec<(usize, usize, u32)>, links: &[(usize, usize)]) -> Vec<(usize, usize, u32)> {
    if links.is_empty() {
        return stretches;
    }
    let ending_after = |place: usize| links.get(links.partition_point(|link| link.1 <= place)).copied();
    let mut out = Vec::with_capacity(stretches.len());
    for (mut start, end, row) in stretches {
        if let Some((from, to)) = ending_after(start)
            && from < start
            && to < end
        {
            out.push((start, to, row));
            start = to;
        }
        if let Some((from, _)) = ending_after(end)
            && start < from
            && from < end
        {
            out.push((start, from, row));
            start = from;
        }
        out.push((start, end, row));
    }
    out
}

fn links_of_runs(runs: &[OdfRun]) -> impl Iterator<Item = &OdfRun> {
    runs.iter().filter(|run| link_element(run).is_some())
}

fn place_and_element(run: &OdfRun) -> (u32, u32, Option<&RawElement>) {
    (run.from, run.to, run.element.as_deref())
}

/// `element` without its names.
fn unnamed(element: &RawElement) -> Arc<RawElement> {
    Arc::new(RawElement { name: Arc::clone(&element.name), attrs: without_element_ids(&element.attrs), children: element.children.clone() })
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/model/text_model/link_runs/tests.rs"]
mod tests;
