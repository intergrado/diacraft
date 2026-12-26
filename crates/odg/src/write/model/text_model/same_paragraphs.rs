//! Which paragraph of the file each paragraph of a text still is, told by the stamps of their characters, and by its place for one whose characters were changed.

use std::collections::{HashMap, HashSet};

use diacraft_doc::OdfParagraph;

use crate::write::model::runs_model::{ModelPara, characters_stamp};
use crate::write::{WriteError, WriteWork};

/// How many held paragraphs after the last matched one a paragraph of the model is looked for among: a paragraph typed or taken out between two the file had moves the match by one.
const LOOKAHEAD: usize = 4;

/// The most runs a held paragraph may have to be matched with a paragraph of the model (a paragraph past it is written from the cells, and its elements are said).
const MOST_HELD_RUNS: usize = 1 << 20;

/// The held paragraph each model paragraph is, by its number, told by the stamp of its characters: **in order**, each looked for among the next [`LOOKAHEAD`] held paragraphs after the one matched last.
///
/// **The work is held to what the two texts are.** A candidate is skipped, with no hashing, when one of its runs ends past the model paragraph's last character (the stamp holds the
/// count: it cannot match); one that is hashed costs `1 + characters / 64 + its runs` steps, **charged before it is hashed**; the steps of all the candidates of the shape are held to
/// eight times the paragraphs, the held runs and the characters / 64 of the shape, which a paragraph of the file that matches nothing (looked at again for each paragraph of the model
/// that follows) would pass: past it no more paragraphs are matched, and what is left is written from the cells. `left` counts the runs of the held paragraphs too large to match.
pub(crate) fn same_paragraphs(
    paras: &[ModelPara<'_>],
    held: &[OdfParagraph],
    work: &mut WriteWork,
    left: &mut usize,
) -> Result<Vec<Option<usize>>, WriteError> {
    let mut out: Vec<Option<usize>> = Vec::new();
    out.try_reserve_exact(paras.len())
        .map_err(|_| WriteError::Limit { what: "memory for the paragraphs of a shape's text", max: paras.len() as u64 })?;
    if held.is_empty() {
        out.resize(paras.len(), None);
        return Ok(out);
    }
    work.charge_steps(held.len())?;
    let total_runs = held.iter().fold(0usize, |sum, h| sum.saturating_add(h.runs.len()));
    let characters = paras.iter().fold(0usize, |sum, p| sum.saturating_add(p.chars.len() / 64));
    let mut budget = paras.len().saturating_add(total_runs).saturating_add(characters).saturating_mul(8).saturating_add(1024);
    // The last character any run of a held paragraph ends at, made once for each (a step for each run).
    let mut ends: HashMap<usize, u32> = HashMap::new();
    let mut too_big: HashSet<usize> = HashSet::new();
    let mut next = 0usize;
    let mut exhausted = false;
    for para in paras {
        let mut found: Option<usize> = None;
        for at in next..held.len().min(next.saturating_add(LOOKAHEAD)) {
            if exhausted {
                break;
            }
            let Some(h) = held.get(at) else { break };
            let runs = h.runs.len();
            if runs > MOST_HELD_RUNS {
                if too_big.insert(at) {
                    *left = left.saturating_add(runs);
                }
                continue;
            }
            let last = match ends.get(&at) {
                Some(last) => *last,
                None => {
                    work.charge_steps(runs)?;
                    let last = h.runs.iter().map(|r| r.to.max(r.from)).max().unwrap_or(0);
                    ends.insert(at, last);
                    last
                }
            };
            if last as usize > para.count {
                continue;
            }
            let cost = 1usize.saturating_add(para.chars.len() / 64).saturating_add(runs);
            if cost > budget {
                exhausted = true;
                break;
            }
            budget -= cost;
            work.charge_steps(cost)?;
            let spans = h.runs.iter().map(|r| (r.from, r.to));
            if h.characters == Some(characters_stamp(para, spans)) {
                found = Some(at);
                break;
            }
        }
        if let Some(at) = found {
            next = at + 1;
        }
        out.push(found);
    }
    Ok(out)
}

/// [`same_paragraphs`], with the paragraphs whose letters a person changed: between two that are as they were read, the first line of the text that is none is the first paragraph of the file that is
/// none, and so on, as a save into the file has them. What is left over is a line put in or a paragraph taken out.
pub(super) fn with_changed(same: &[Option<usize>], held: &[OdfParagraph]) -> Vec<Option<usize>> {
    let mut out = same.to_vec();
    let (mut line, mut next) = (0usize, 0usize);
    let ends = same.iter().enumerate().filter_map(|(at, found)| found.map(|found| (at, found))).chain([(same.len(), held.len())]);
    for (at, until) in ends {
        let lines = out.get_mut(line..at).unwrap_or_default();
        for (slot, para) in lines.iter_mut().zip(next..until) {
            *slot = held.get(para).and_then(|held| held.characters).map(|_| para);
        }
        (line, next) = (at.saturating_add(1), until.saturating_add(1));
    }
    out
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/model/text_model/same_paragraphs/tests.rs"]
mod tests;
