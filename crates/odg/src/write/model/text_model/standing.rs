//! Which of the markup beside a text still stands: what a save from the model writes again as the file had it, and not from the cells.

use std::collections::HashSet;

use diacraft_doc::{OdfParagraph, OdfRun, Row, Shape, Stamp, stamp_text_row};

use super::rich_text::shown_paragraphs;
use super::{Held, match_held, overlapping};
use crate::write::WriteWork;
use crate::write::model::runs_model::{ModelPara, ModelRows};

/// What stands of one paragraph of the markup beside a text. What does not is written from the cells, and the markup says what the file said before a change of the person's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StandingParagraph {
    /// The paragraph of the text that it is now, by its place.
    pub at: usize,
    /// Its letters are as they were read. (Where they are not, it is told by its place, and none of its runs stands.)
    pub letters: bool,
    /// Its style and its lists: its row is as it was read.
    pub style: bool,
    /// What its style says of the letters under no span: they are on the row they were read with.
    pub own_text: bool,
    /// Each of its runs: the letters under it are on the row they were read with.
    pub runs: Vec<bool>,
}

/// What stands of each paragraph of the markup beside the text of `shape`, by the rules a save from the model writes the text by (`match_held`, `stands_for_row`): `None` for a paragraph that the text
/// has no more. A paragraph that has no stamp of its letters is taken to stand where it was. `None` for all of them where the shape has no such markup, or a text that no save writes.
///
/// `steps` counts the walk: a step for each part, paragraph, run and row, and for each 64 letters.
pub fn standing_text(shape: &Shape, steps: &mut u64) -> Option<Vec<Option<StandingParagraph>>> {
    let text = shape.text.as_deref()?;
    let held = &text.ext.get()?.odf;
    let model = shown_paragraphs(text, steps).ok()?;
    // (The names of colours and faces are no part of a row's stamp.)
    let unnamed = |_: i64| -> Option<String> { None };
    let mut para_rows = ModelRows::of(&shape.sheet, true, &unnamed, &unnamed, steps);
    let mut char_rows = ModelRows::of(&shape.sheet, false, &unnamed, &unnamed, steps);
    let (mut work, mut unmatched_runs) = (WriteWork::default(), 0);
    let matched = match_held(&model.paras, Some(held), &mut para_rows, &mut work, &mut unmatched_runs).ok()?;
    let mut standing: Vec<Option<StandingParagraph>> = held.paragraphs.iter().enumerate().map(|(at, para)| unstamped(at, para)).collect();
    for (at, (para, found)) in model.paras.iter().zip(&matched).enumerate() {
        if let Some(found) = found
            && let Some(slot) = standing.get_mut(found.at)
        {
            *slot = Some(stands_as(at, para, found, &mut char_rows));
        }
    }
    let runs = held.paragraphs.iter().map(|para| para.runs.len().saturating_add(1)).fold(0, usize::saturating_add);
    *steps = steps.saturating_add(work.cells_compared).saturating_add(runs as u64);
    Some(standing)
}

/// Whether a span of the file stands for a stretch of the model whose row has the stamp `row_stamp`: the span was read with that row (its stamp is the row's), **or it was read with
/// none because its own text is the text of an element inside it, over the same characters** (`<text:span><text:a>here</text:a></text:span>`: a span that has no characters of its own has no
/// row of its own, and its stamp is the empty row's; the characters of the element read through the span's style, which is the model's row for them). `holds_element` says an element of the file
/// lies over the same characters.
pub(super) fn stands_for_row(run: &OdfRun, row_stamp: Stamp, holds_element: bool) -> bool {
    run.style.stamp == Some(row_stamp) || (holds_element && run.style.stamp == Some(stamp_text_row(&Row::default())))
}

/// The paragraph `para` at `at`, taken to stand there when it has no stamp of its letters to tell by.
fn unstamped(at: usize, para: &OdfParagraph) -> Option<StandingParagraph> {
    para.characters.is_none().then(|| StandingParagraph { at, letters: true, style: true, own_text: true, runs: vec![true; para.runs.len()] })
}

/// What stands of the file's paragraph `found`, which the paragraph `para` of the text at `at` is.
fn stands_as(at: usize, para: &ModelPara<'_>, found: &Held<'_>, char_rows: &mut ModelRows<'_>) -> StandingParagraph {
    let (held, letters, style) = (found.para, found.as_read, found.row_holds);
    let stretches: Vec<(usize, usize, u32)> = para.stretches.iter().map(|stretch| (stretch.start, stretch.end, stretch.row)).collect();
    let stamps: Vec<Stamp> = stretches.iter().map(|(_, _, row)| char_rows.stamp(*row)).collect();
    // The last stretch of those from each on whose rows have one stamp: a run over many of them is told by one look.
    let mut last_alike: Vec<usize> = (0..stamps.len()).collect();
    for place in (1..stamps.len()).rev() {
        if stamps.get(place) == stamps.get(place - 1)
            && let Some(last) = last_alike.get(place).copied()
            && let Some(slot) = last_alike.get_mut(place - 1)
        {
            *slot = last;
        }
    }
    let elements: HashSet<(u32, u32)> =
        held.runs.iter().filter(|run| run.style.stamp.is_none() && run.element.is_some()).map(|run| (run.from, run.to)).collect();
    let run_stands = |run: &OdfRun| {
        if !letters {
            return false;
        }
        let under = overlapping(&stretches, run.from as usize, run.to as usize);
        if run.style.stamp.is_none() || under.is_empty() {
            return true;
        }
        let alike = last_alike.get(under.start).is_some_and(|last| last.saturating_add(1) >= under.end);
        alike && stamps.get(under.start).is_some_and(|stamp| stands_for_row(run, *stamp, elements.contains(&(run.from, run.to))))
    };
    let runs = held.runs.iter().map(run_stands).collect();
    let own = held.style.held.iter().find(|value| !value.group.is_paragraph()).and_then(|value| value.stamp);
    StandingParagraph { at, letters, style, own_text: style && own.is_none_or(|own| stamps.contains(&own)), runs }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/model/text_model/standing/tests.rs"]
mod tests;
