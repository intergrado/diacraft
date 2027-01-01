//! The marks of a text with the numbers that the program that opens a VSDX file gives its runs.

use std::sync::Arc;

use diacraft_doc::TextPart;

use super::each_kind::{EachKind, RunRows};
use super::kind::Kind;
use super::stretch::Stretch;

/// The most runs of a kind that a text is given numbers for: the number of a mark is at most 65,535.
pub(super) const MOST_RUNS: usize = 65_536;

/// A text whose runs have the numbers 0, 1, 2 and so on, in order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Numbering {
    /// For each kind, the row that each run stood on, by the number that the run has now; empty for a text that needs no mark of the kind. `None` for a kind whose marks stay as they are.
    pub(super) runs: RunRows,
    /// The parts of the text with the marks so numbered.
    pub(super) parts: Vec<TextPart>,
}

/// The walk over a text that gives its runs numbers.
struct Runs {
    /// The kinds whose runs are numbered. The marks of the others stay as they are.
    anew: EachKind<bool>,
    /// The rows that the runs stood on, the last of them the one in force.
    rows: EachKind<Vec<u32>>,
    /// Whether the first run has no mark: its words stand before the first one.
    unmarked: EachKind<bool>,
    out: Vec<TextPart>,
    /// The characters at the end of the text so far, which are one part of it.
    chars: Vec<Arc<str>>,
    /// Whether a character or a field was met.
    words: bool,
    /// The stretch of characters since the last mark that stays or field.
    stretch: Stretch,
}

impl Runs {
    fn new(anew: EachKind<bool>) -> Runs {
        Runs {
            anew,
            rows: EachKind::default(),
            unmarked: EachKind::default(),
            out: Vec::new(),
            chars: Vec::new(),
            words: false,
            stretch: Stretch::default(),
        }
    }

    fn walk(&mut self, parts: &[TextPart]) {
        let mut at = 0usize;
        while let Some(part) = parts.get(at) {
            if Kind::of_mark(part).is_some() {
                at = self.marks_at(parts, at);
            } else {
                self.put(part);
                at = at.saturating_add(1);
            }
        }
        self.end_the_characters();
    }

    /// A part that is no mark. Characters that follow one another are one part, as a file is read.
    fn put(&mut self, part: &TextPart) {
        if draws(part) && !self.words {
            self.words = true;
            for kind in Kind::ALL {
                if *self.anew.get(kind) && self.rows.get(kind).is_empty() {
                    self.rows.get_mut(kind).push(0);
                    *self.unmarked.get_mut(kind) = true;
                }
            }
        }
        match part {
            TextPart::Chars(chars) => {
                if !chars.is_empty() {
                    self.stretch.add(chars);
                    self.chars.push(Arc::clone(chars));
                }
            }
            _ => {
                if matches!(part, TextPart::Fld { .. }) {
                    self.stretch = Stretch::default();
                }
                self.stretch.cut();
                self.end_the_characters();
                self.out.push(part.clone());
            }
        }
    }

    fn end_the_characters(&mut self) {
        let chars = match self.chars.as_slice() {
            [] => return,
            [one] => Arc::clone(one),
            many => Arc::from(many.iter().map(AsRef::as_ref).collect::<String>()),
        };
        self.chars.clear();
        self.out.push(TextPart::Chars(chars));
    }

    /// The marks from the place `at` on, as far as the next word. → where that is.
    fn marks_at(&mut self, parts: &[TextPart], at: usize) -> usize {
        let here = parts.get(at..).unwrap_or_default();
        let len = here.iter().position(draws).unwrap_or(here.len());
        let (here, rest) = here.split_at_checked(len).unwrap_or((here, &[]));
        // Of each kind that is numbered, the last mark and its number.
        let mut last: EachKind<Option<(usize, u32)>> = EachKind::default();
        let mut some_stay = false;
        for (place, part) in here.iter().enumerate() {
            match Kind::of_mark(part) {
                Some((kind, ix)) if *self.anew.get(kind) => *last.get_mut(kind) = Some((place, ix)),
                Some(_) => some_stay = true,
                None => {}
            }
        }
        let mut numbers: EachKind<Option<u32>> = EachKind::default();
        for kind in Kind::ALL {
            if let Some((_, row)) = *last.get(kind)
                && self.rows.get(kind).last() != Some(&row)
            {
                *numbers.get_mut(kind) = Some(self.a_run_on(kind, row));
            }
        }
        // (What stands here beside the marks draws nothing: a character ends it.)
        let are_apart = here.iter().any(|part| !matches!(part, TextPart::Chars(_)) && Kind::of_mark(part).is_none());
        if !some_stay && !numbers.any(Option::is_some) && self.stretch.need_a_mark_before(Stretch::ahead(rest), are_apart) {
            let again = Kind::ALL.into_iter().find_map(|kind| last.get(kind).map(|(_, row)| (kind, row)));
            if let Some((kind, row)) = again {
                *numbers.get_mut(kind) = Some(self.a_run_on(kind, row));
            }
        }
        if some_stay || numbers.any(Option::is_some) {
            self.stretch = Stretch::default();
        }
        for (place, part) in here.iter().enumerate() {
            let number = match Kind::of_mark(part) {
                Some((kind, _)) if *self.anew.get(kind) => {
                    let is_last = last.get(kind).is_some_and(|(last, _)| last == place);
                    numbers.get(kind).filter(|_| is_last).map(|number| kind.mark(number))
                }
                Some(_) => Some(part.clone()),
                None => {
                    self.put(part);
                    None
                }
            };
            if let Some(mark) = number {
                self.end_the_characters();
                self.out.push(mark);
            }
        }
        at.saturating_add(len)
    }

    /// One more run of `kind`, which stood on the row `row`. → its number.
    fn a_run_on(&mut self, kind: Kind, row: u32) -> u32 {
        let rows = self.rows.get_mut(kind);
        let number = u32::try_from(rows.len()).unwrap_or(u32::MAX);
        rows.push(row);
        number
    }

    /// The text as it was walked, with the mark 0 at its start for each kind whose first run has none and which has more than one run, or a first row that says something. The marks at the start are in the
    /// order in which a file has them: letters, paragraph, stops.
    fn finish(mut self, says: EachKind<bool>) -> Numbering {
        let mut first = Vec::new();
        for kind in Kind::ALL {
            if !*self.unmarked.get(kind) {
                continue;
            }
            if self.rows.get(kind).len() > 1 || *says.get(kind) {
                first.push(kind.mark(0));
            } else {
                self.rows.get_mut(kind).clear();
            }
        }
        self.out.splice(0..0, first);
        let at_the_start = self.out.iter().position(|part| Kind::of_mark(part).is_none()).unwrap_or(self.out.len());
        if let Some(marks) = self.out.get_mut(..at_the_start) {
            marks.sort_by_key(|part| Kind::ALL.iter().position(|kind| Kind::of_mark(part).is_some_and(|(of, _)| of == *kind)));
        }
        let Runs { anew, mut rows, out, .. } = self;
        Numbering { runs: EachKind::of(|kind| anew.get(kind).then(|| std::mem::take(rows.get_mut(kind)))), parts: out }
    }
}

/// Whether a part draws something, so that marks before it and marks after it are not of one place.
pub(super) fn draws(part: &TextPart) -> bool {
    match part {
        TextPart::Chars(chars) => !chars.is_empty(),
        TextPart::Fld { .. } => true,
        _ => false,
    }
}

/// Whether the marks of `kind` are 0, 1, 2 and so on, the first of them before the first word. A text with no such mark is so where it has no words, or where the first row says nothing (`says`).
fn is_in_order(parts: &[TextPart], kind: Kind, says: bool) -> bool {
    let (mut next, mut words) = (0u32, false);
    for part in parts {
        match Kind::of_mark(part) {
            Some((of, ix)) if of == kind => {
                if ix != next || (next == 0 && words) {
                    return false;
                }
                next = next.saturating_add(1);
            }
            _ => words = words || draws(part),
        }
    }
    next > 0 || !(says && words)
}

/// `parts` with the marks of each kind numbered in order, or `None` when they are so. `says` tells of each kind whether the first row of the shape's own holds a cell, and `stays` whether its marks are
/// to stay as they are.
///
/// Of marks at one place the last counts. A mark for the row in force goes, and its run is one with the run before it, **unless a program could then take the two for indentation**: the run keeps a mark, and
/// so a number of its own.
pub(super) fn numbering(parts: &[TextPart], says: EachKind<bool>, stays: EachKind<bool>) -> Option<Numbering> {
    let mut stays = stays;
    // Each turn but the last leaves one more kind as it is.
    for _ in 0..=Kind::ALL.len() {
        let anew = EachKind::of(|kind| !stays.get(kind) && !is_in_order(parts, kind, *says.get(kind)));
        if !anew.any(|anew| *anew) {
            return None;
        }
        let mut runs = Runs::new(anew);
        runs.walk(parts);
        match Kind::ALL.into_iter().find(|kind| runs.rows.get(*kind).len() > MOST_RUNS) {
            Some(kind) => *stays.get_mut(kind) = true,
            None => return Some(runs.finish(says)),
        }
    }
    None
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/vsdx/src/pages/text_runs/numbering/tests.rs"]
mod tests;
