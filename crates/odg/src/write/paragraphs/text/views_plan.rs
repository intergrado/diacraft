//! The views of the two texts of a retext and their plan, made after the memory a save may hold for them is charged.

use diacraft_doc::Shape;

use super::super::highlight;
use super::super::runs::{self, Step, View};
use super::MEMORY_WORDS;

/// The bytes of memory a retext holds for each paragraph of a text (its view: the characters' place, the row, the runs; and the place of its element), and for
/// each paragraph of the plan (a step, the place the next paragraph is looked for from, and the list of the paragraphs of the file): about 240 in
/// all, measured (479 MB at the cap of 2,000,000 paragraphs), counted a little over.
const VIEW_BYTES: u64 = 160;
const PLAN_BYTES: u64 = 96;

/// The views of the two texts, their plan and the sheets they were made from.
pub(super) type ViewsAndPlan<'s> = (Vec<View>, Vec<View>, Vec<Step>, runs::SaidSheets<'s>);

/// The views of the two texts and their plan, after charging the memory a save may hold for them.
pub(super) fn views_and_plan<'s>(
    old: &'s Shape,
    new: &'s Shape,
    palette: &dyn Fn(i64) -> Option<String>,
    (steps, room): (&mut u64, &mut u64),
) -> Result<ViewsAndPlan<'s>, &'static str> {
    // The lists of the paragraphs of the two texts, and the plan, are charged to the memory a save may hold before they are made: the paragraphs are counted
    // from the line breaks of the texts (a step for each part), and what they come to is taken from `room`, what is left of the estimate the gate made.
    let paragraphs = |s: &Shape| -> usize {
        let shown = s.text.iter().flat_map(|t| t.parts.iter()).filter_map(runs::shown_by);
        shown.map(|c| c.bytes().filter(|b| matches!(*b, b'\n' | b'\r')).count()).fold(1usize, usize::saturating_add)
    };
    *steps = steps
        .saturating_add(old.text.as_ref().map_or(0, |t| t.parts.len()) as u64)
        .saturating_add(new.text.as_ref().map_or(0, |t| t.parts.len()) as u64);
    let (before, after) = (paragraphs(old), paragraphs(new));
    let need = (before.saturating_add(after) as u64).saturating_mul(VIEW_BYTES).saturating_add((before.max(after) as u64).saturating_mul(PLAN_BYTES));
    *room = room.checked_sub(need).ok_or(MEMORY_WORDS)?;
    // (The cells that no style says are left out of both, and the data carries them.)
    let said = runs::said_by_styles(&old.sheet, &new.sheet, palette, steps);
    let mut a = runs::views_of(old, &said.0, palette, steps)?;
    // A shape with no text before and after has the paragraph it had, whatever its rows say now ([`text_edit::rows_alone`]).
    let mut b = if old.text.is_none() && new.text.is_none() { a.clone() } else { runs::views_of(new, &said.1, palette, steps)? };
    highlight::say((old, new), (&mut a, &mut b), palette);
    let plan = runs::plan(&a, &b, steps);
    Ok((a, b, plan, said))
}
