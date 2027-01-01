//! The links that the markup of a text holds, with where each stands among the characters the text has.

use std::sync::Arc;

use diacraft_doc::{HeldStyleValue, OdfParagraph, OdfRun, RawElement, Text, local_name};

use super::place::LinkPlace;
use crate::links::{in_order, link_element};
use crate::write::WriteWork;
use crate::write::model::text_model::same_paragraphs;
use crate::write::runs_model::{ModelPara, model_paragraphs};

/// A link of a text: which of the file's it is, where it stands, and the element round its characters (`text:a`, with its attributes as the file had them).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextLink {
    /// The number of its paragraph among those that the file had.
    pub paragraph: usize,
    /// The number of its run in that paragraph.
    pub run: usize,
    pub at: LinkPlace,
    pub element: Arc<RawElement>,
    /// The held values of its run's style, as the file had them.
    pub held: Vec<HeldStyleValue>,
}

/// The links of `text` that its characters have still: the markup beside a text is of the paragraphs as they were read, and one whose characters are others holds a link no more. `steps` counts what is
/// looked at. ([`crate::links_of`] knows where an edit put the others.)
pub fn text_links(text: &Text, steps: &mut u64) -> Vec<TextLink> {
    let held: &[OdfParagraph] = text.ext.get().map_or(&[], |data| data.odf.paragraphs.as_slice());
    if !held.iter().flat_map(|paragraph| &paragraph.runs).any(|run| link_element(run).is_some()) {
        return Vec::new();
    }
    let Ok(model) = model_paragraphs(text, steps) else { return Vec::new() };
    links_by_stamps(&model.paras, held, steps)
}

/// The links of the paragraphs `held` of the file that the paragraphs `paras` of a text still are, by the match that a save from the model writes the text by ([`same_paragraphs`]).
pub(crate) fn links_by_stamps(paras: &[ModelPara<'_>], held: &[OdfParagraph], steps: &mut u64) -> Vec<TextLink> {
    let (mut work, mut unmatched_runs) = (WriteWork::default(), 0usize);
    let same = same_paragraphs(paras, held, &mut work, &mut unmatched_runs);
    *steps = steps.saturating_add(work.cells_compared);
    let Ok(same) = same else { return Vec::new() };
    let mut out = Vec::new();
    for (number, paragraph) in same.into_iter().enumerate().filter_map(|(number, paragraph)| Some((number, paragraph?))) {
        for (run, held) in held.get(paragraph).into_iter().flat_map(|paragraph| paragraph.runs.iter().enumerate()) {
            if let Some(element) = link_element(held) {
                let at = LinkPlace { paragraph: number, from: held.from as usize, to: held.to as usize };
                out.push(TextLink { paragraph, run, at, element: Arc::clone(element), held: held.style.held.clone() });
            }
        }
    }
    in_order(out)
}

/// The element of a run that is a link.
pub fn link_of(run: &OdfRun) -> Option<&Arc<RawElement>> {
    run.element.as_ref().filter(|element| local_name(&element.name) == "a")
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/paragraphs/zero/links/held/tests.rs"]
mod tests;
