//! Where the links of a text stand: what an edit leaves of them, what both writers write and what the check of a save asks for.
//!
//! A link is a run of one of the paragraphs that the file had (`diacraft_doc::OdfText`), and those stay as they were read. While the text has that paragraph still, told by the stamp of its characters,
//! the link stands where the run says. An edit that changes the paragraph settles where the link stands from then on ([`links_after`]), and the text holds that as a list of places
//! (`diacraft_doc::OdfLinks`), which counts while the text has the characters it was made for.
mod after;

pub use after::links_after;

use std::sync::Arc;

use crate::write::paragraphs::zero::links::{LinkPlace, TextLink, link_of, links_by_stamps};
use crate::write::runs_model::{ModelPara, model_paragraphs};
use diacraft_doc::{OdfLinkPlace, OdfParagraph, OdfRun, OdfText, RawElement, Text, stamp_characters};
use diacraft_sort::SharedSort as _;

/// Where the links of a text stand, and what is known of the others.
#[derive(Debug, Default)]
pub(crate) struct Links {
    /// Each link that stands in the text, in the order they have there; a link that was divided once for each part.
    pub(crate) standing: Vec<TextLink>,
    /// How many of the file's links stand nowhere though no person took their words out.
    pub(crate) lost: usize,
    /// Whether an edit said where each link is: a link that is neither here nor lost was taken out. Otherwise the stamps say it alone.
    pub(crate) told: bool,
}

/// The links of `text`, each where it stands now. Of the places that the text holds, one that names no link of the file's or characters that the text has not is left out, and so is one that lies over
/// another before it. `steps` counts what is looked at: once each character, run and place.
pub fn links_of(text: &Text, steps: &mut u64) -> Vec<TextLink> {
    known_links(text, steps).standing
}

/// [`links_of`], with how many are lost.
pub(crate) fn known_links(text: &Text, steps: &mut u64) -> Links {
    let Some(odf) = text.ext.get().map(|data| &data.odf).filter(|odf| count_links(odf) > 0) else { return Links::default() };
    let Ok(model) = model_paragraphs(text, steps) else { return Links { lost: count_links(odf), ..Links::default() } };
    links_in((text, odf), &model.paras, steps)
}

/// The links of the text `text`, whose paragraphs are `paras`, by the markup `odf` beside it.
fn links_in((text, odf): (&Text, &OdfText), paras: &[ModelPara<'_>], steps: &mut u64) -> Links {
    if let Some(links) = listed_links(text, odf, paras, steps) {
        return links;
    }
    let standing = links_by_stamps(paras, &odf.paragraphs, steps);
    let lost = count_links(odf).saturating_sub(standing.len());
    Links { standing, lost, told: lost == 0 }
}

/// The links as the list of `odf` has them, when it is of the characters that `text` has: `None` where there is no such list.
pub(crate) fn listed_links(text: &Text, odf: &OdfText, paras: &[ModelPara<'_>], steps: &mut u64) -> Option<Links> {
    let list = odf.links.as_deref()?;
    let characters = paras.iter().fold(paras.len(), |sum, para| sum.saturating_add(para.chars.len()));
    *steps = steps.saturating_add(characters as u64);
    if stamp_characters(text) != list.characters {
        return None;
    }
    *steps = steps.saturating_add(list.places.len() as u64);
    let standing = in_order(list.places.iter().filter_map(|place| standing_at(place, &odf.paragraphs, paras)).collect());
    Some(Links { standing, lost: count_links(odf).min(list.lost as usize), told: true })
}

/// The link that `place` names, when the file has it and the text the characters.
fn standing_at(place: &OdfLinkPlace, held: &[OdfParagraph], paras: &[ModelPara<'_>]) -> Option<TextLink> {
    let (paragraph, run) = (place.paragraph as usize, place.run as usize);
    let run_of = held.get(paragraph)?.runs.get(run)?;
    let element = link_element(run_of)?;
    let at = LinkPlace { paragraph: place.at as usize, from: place.from as usize, to: place.to as usize };
    let stands = at.from < at.to && paras.get(at.paragraph).is_some_and(|para| at.to <= para.count);
    stands.then(|| TextLink { paragraph, run, at, element: Arc::clone(element), held: run_of.style.held.clone() })
}

/// `links` in the order they stand in, **none over another**: of two that share a character the first stays.
pub(crate) fn in_order(mut links: Vec<TextLink>) -> Vec<TextLink> {
    links.shared_sort_by_key(|link| (link.at.paragraph, link.at.from, link.at.to));
    let mut floor = (0usize, 0usize);
    links.retain(|link| {
        let stands = (link.at.paragraph, link.at.from) >= floor;
        if stands {
            floor = (link.at.paragraph, link.at.to);
        }
        stands
    });
    links
}

/// The element of a run that is a link round characters. (One round no character is no link to follow: it stands where its paragraph does.)
pub(crate) fn link_element(run: &OdfRun) -> Option<&Arc<RawElement>> {
    link_of(run).filter(|_| run.from < run.to)
}

/// How many links the paragraphs of the file have.
pub(crate) fn count_links(odf: &OdfText) -> usize {
    odf.paragraphs.iter().flat_map(|paragraph| &paragraph.runs).filter(|run| link_element(run).is_some()).count()
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/odg/src/links/tests.rs"]
mod tests;
