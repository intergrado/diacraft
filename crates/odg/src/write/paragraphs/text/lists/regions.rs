//! Which lists of a shape's text a save cuts, and the lists that each line of them is written in.
//!
//! A list is cut when a line of it leaves it (its bullet was taken off, another was chosen, or one was put on a numbered line), when a line is taken out of an item that holds more, or when a
//! line put in has no place in it or beside it as it stands. Any other list is written as it was, line by line.

use std::collections::HashSet;
use std::ops::Range;
use std::rc::Rc;

use super::super::insert_steps::{Near, Spot, spot};
use super::new_list::NewList;
use super::rows::{Indents, list_part_same};
use super::shape_lists::{ShapeLists, TextOf};
use super::tree::{Kind, ListTree};
use super::walk::{Own, Want};
use crate::write::WriteError;
use crate::write::elements::frame::Editor;
use crate::write::paragraphs::runs::{Step, View};

/// The steps of a plan that write one list of the file, and what they are written with.
pub(in crate::write::paragraphs::text) struct Region {
    pub(in crate::write::paragraphs::text) steps: Range<usize>,
    pub(in crate::write::paragraphs::text) tree: Rc<ListTree>,
    /// Where each step's line goes, in the order of the steps: nothing for a line taken out.
    pub(in crate::write::paragraphs::text) places: Vec<Option<Place>>,
}

/// Where a line is written.
#[derive(Clone, Debug, Default)]
pub(in crate::write::paragraphs::text) struct Place {
    pub(in crate::write::paragraphs::text) want: Want,
    /// The indents that the level it stands under states.
    pub(in crate::write::paragraphs::text) indents: Indents,
    /// The paragraph of the file it is put before, when it goes with that one and not with the line before it.
    pub(in crate::write::paragraphs::text) before: Option<usize>,
    /// The paragraphs of the file on the two sides of a line that is put in.
    pub(in crate::write::paragraphs::text) near: Near,
}

/// A stretch of steps that put lines in at one place, between the paragraphs `prev` and `next` of the file. The lines from `split` on go with `next`, which is in another list than `prev`.
struct Run {
    steps: Range<usize>,
    split: usize,
    prev: Option<usize>,
    next: Option<usize>,
}

/// The lines beside a line that is put in: the one before it as it is written, and the paragraph of the file after it with its number among the model's.
struct Around<'r> {
    run: &'r Run,
    /// The number of the line in the model's text that was written last in the region, and where.
    last: Option<(usize, &'r Place)>,
    /// The paragraph after it, when it is one of the region's.
    next: Option<Stays>,
}

/// A paragraph of the file that stays: its number in the file and in the model's text, and where it is written.
type Stays = (usize, usize, Place);

impl Editor<'_, '_> {
    /// The lists of the text that the edit cuts, in the order of the text: `following` is, for each step, the paragraph of the file at or after it that stays.
    pub(in crate::write::paragraphs::text) fn list_regions(
        &mut self,
        text: TextOf<'_>,
        following: &[Option<usize>],
        lists: &mut ShapeLists,
    ) -> Result<Vec<Region>, WriteError> {
        if text.paras.iter().all(|para| para.list.is_none()) {
            return Ok(Vec::new());
        }
        let runs = runs_of(text, following);
        let cut = self.cut_lists(text, &runs, lists)?;
        if cut.is_empty() {
            return Ok(Vec::new());
        }
        let mut out: Vec<Region> = Vec::new();
        for (steps, list) in regions(text, &runs, &cut) {
            let of_the_list = |old: &usize| text.paras.get(*old).and_then(|para| para.list).is_some_and(|span| span.0 == list);
            let mut old = text.edit.steps.get(steps.clone()).unwrap_or_default().iter().filter_map(|step| match *step {
                Step::Keep { old, .. } | Step::Edit { old, .. } | Step::Remove { old } => Some(old),
                Step::Insert { .. } => None,
            });
            let Some(at) = old.find(of_the_list) else { continue };
            let tree = self.lists_round(text.paras, at, lists)?.ok_or(WriteError::Mismatch("a list of a text that is not in the part"))?;
            let places = self.places(text, &steps, (&tree, &runs), lists)?;
            out.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the lists of a text", max: out.len() as u64 })?;
            out.push(Region { steps, tree, places });
        }
        Ok(out)
    }

    /// The lists that are cut, by where each begins.
    fn cut_lists(&mut self, text: TextOf<'_>, runs: &[Run], lists: &mut ShapeLists) -> Result<HashSet<usize>, WriteError> {
        let list_of = |at: Option<usize>| at.and_then(|at| text.paras.get(at)).and_then(|para| para.list).map(|span| span.0);
        let mut cut: HashSet<usize> = HashSet::new();
        for step in &text.edit.steps {
            let leaves = match *step {
                Step::Edit { old, new } if list_of(Some(old)).is_some() => !self.stays_in_its_list(text, (old, new), lists)?,
                Step::Remove { old } => text.paras.get(old).is_some_and(|para| para.unit().is_none()),
                _ => false,
            };
            if let (true, Step::Edit { old, .. } | Step::Remove { old }) = (leaves, *step) {
                cut.extend(list_of(Some(old)));
            }
        }
        for run in runs {
            for (steps, beside) in [(run.steps.start..run.split, run.prev), (run.split..run.steps.end, run.next)] {
                if !self.fits(text, steps, run)? {
                    cut.extend(list_of(beside).or_else(|| list_of(run.next)));
                }
            }
        }
        Ok(cut)
    }

    /// Whether the lines that `steps` of `run` put in have each a place beside the paragraphs of the file with no list cut.
    fn fits(&mut self, text: TextOf<'_>, steps: Range<usize>, run: &Run) -> Result<bool, WriteError> {
        let mut last: Option<(usize, bool)> = None;
        for step in text.edit.steps.get(steps).unwrap_or_default() {
            self.work.order_steps = self.work.order_steps.saturating_add(1);
            let Step::Insert { new } = *step else { continue };
            let Some(line) = text.edit.new.get(new) else { continue };
            match spot(text.paras, text.edit, line, (run.prev, run.next), last)? {
                Some(Spot { place, outside, .. }) => last = Some((place, outside)),
                None => return Ok(false),
            }
        }
        Ok(true)
    }

    /// Whether the paragraph `old` of the file, which is `new` in the model's text, stays in its list: what changed of its row is the paragraph's own.
    fn stays_in_its_list(&mut self, text: TextOf<'_>, (old, new): (usize, usize), lists: &mut ShapeLists) -> Result<bool, WriteError> {
        let (Some(was), Some(now)) = (text.edit.old.get(old), text.edit.new.get(new)) else { return Ok(true) };
        if was.pp_same(now) {
            return Ok(true);
        }
        let indents = self.level_round(text.paras, old, lists)?.map(|level| level.indents).unwrap_or_default();
        Ok(list_part_same(was.pp.as_deref(), now.pp.as_deref(), indents))
    }

    /// Where each step of the region `steps` writes its line.
    fn places(
        &mut self,
        text: TextOf<'_>,
        steps: &Range<usize>,
        (tree, runs): (&ListTree, &[Run]),
        lists: &mut ShapeLists,
    ) -> Result<Vec<Option<Place>>, WriteError> {
        let mut out: Vec<Option<Place>> = Vec::new();
        out.try_reserve(steps.len()).map_err(|_| WriteError::Limit { what: "memory for the lists of a text", max: steps.len() as u64 })?;
        let mut last: Option<(usize, Place)> = None;
        // The paragraph after the lines of a run is looked at once for all of them.
        let mut after: Option<(usize, Option<Stays>)> = None;
        for k in steps.clone() {
            self.work.order_steps = self.work.order_steps.saturating_add(1);
            let (new, place) = match text.edit.steps.get(k).copied() {
                Some(Step::Keep { old, new } | Step::Edit { old, new }) => (new, self.place_of_file(text, (old, new), tree, lists)?),
                Some(Step::Insert { new }) => {
                    let at = runs.partition_point(|run| run.steps.end <= k);
                    let run = runs.get(at).ok_or(WriteError::Mismatch("a paragraph put in that is in no run of them"))?;
                    let next = match &after {
                        Some((known, next)) if *known == at => next.clone(),
                        _ => {
                            let next = match text.edit.steps.get(run.steps.end).filter(|_| steps.contains(&run.steps.end)).copied() {
                                Some(Step::Keep { old, new } | Step::Edit { old, new }) => {
                                    Some((old, new, self.place_of_file(text, (old, new), tree, lists)?))
                                }
                                _ => None,
                            };
                            after = Some((at, next.clone()));
                            next
                        }
                    };
                    let around = Around { run, last: last.as_ref().map(|(new, place)| (*new, place)), next };
                    let place = self.place_put_in(text, new, tree, &around, lists)?;
                    (new, Place { near: (run.prev, run.next), ..place })
                }
                _ => {
                    out.push(None);
                    continue;
                }
            };
            last = Some((new, place.clone()));
            out.push(Some(place));
        }
        Ok(out)
    }

    /// Where the paragraph `old` of the file goes, which is `new` in the model's text: in its lists when what changed is the paragraph's own; in a new list where it stood, or outside every list when
    /// the level shows no mark of its own, for another bullet; and outside every list for none.
    fn place_of_file(&mut self, text: TextOf<'_>, (old, new): (usize, usize), tree: &ListTree, lists: &mut ShapeLists) -> Result<Place, WriteError> {
        let level = self.level_round(text.paras, old, lists)?;
        let indents = level.as_ref().map(|level| level.indents).unwrap_or_default();
        if self.stays_in_its_list(text, (old, new), lists)? {
            return Ok(Place { want: Want { base: tree.item_of(old), own: Own::Nothing }, indents, ..Place::default() });
        }
        let now = text.edit.new.get(new).ok_or(WriteError::Mismatch("a plan names a paragraph the text does not have"))?;
        self.place_of_another_bullet(text, (old, now), tree, lists)
    }

    /// Where a line with the row of `now` goes that has another list's part than the paragraph `like` of the file, in whose place or beside which it stands: a line with no bullet outside every list,
    /// and one with a bullet in a new list at the depth of that paragraph, whose style is a copy of the paragraph's with the level changed.
    fn place_of_another_bullet(
        &mut self,
        text: TextOf<'_>,
        (like, now): (usize, &View),
        tree: &ListTree,
        lists: &mut ShapeLists,
    ) -> Result<Place, WriteError> {
        let Some(row) = now.pp.as_deref().filter(|row| row.bullet) else { return Ok(Place::default()) };
        let level = self.level_round(text.paras, like, lists)?.filter(|level| level.bullet);
        let was = text.edit.old.get(like).and_then(|view| view.pp.as_deref()).and_then(|row| row.list.as_ref());
        if let (Some(level), Some(was), Some(spec)) = (level, was, &row.list) {
            let made = match self.list_like(text, row, Some(level.number), lists)? {
                Some(found) => Some(found),
                None => self.changed_list_style(&level, was, spec)?.map(|name| Rc::new(NewList { name, levels: 1, indents: level.indents })),
            };
            if let Some(list) = made {
                let round = tree.item_of(like).and_then(|item| tree.parent(item)).and_then(|list| tree.parent(list));
                return Ok(Place { indents: list.indents, want: Want { base: round, own: Own::List(list) }, ..Place::default() });
            }
        }
        let list = self.list_for(text, row, lists)?;
        Ok(Place { indents: list.indents, want: Want { base: None, own: Own::List(list) }, ..Place::default() })
    }

    /// Where the line `new` goes that is put in `around` other lines: beside the one whose row it has, the line before it or the one after it as they are written, else as the file has them; beside one of
    /// the same bullet; and else outside the list, or in a list of its own.
    fn place_put_in(
        &mut self,
        text: TextOf<'_>,
        new: usize,
        tree: &ListTree,
        around: &Around<'_>,
        lists: &mut ShapeLists,
    ) -> Result<Place, WriteError> {
        let line = text.edit.new.get(new).ok_or(WriteError::Mismatch("a plan names a paragraph the text does not have"))?;
        let view = |new: usize| text.edit.new.get(new);
        if let Some((_, last)) = around.last.filter(|(last, _)| view(*last).is_some_and(|last| last.pp_same(line))) {
            return Ok(beside(last, tree, None));
        }
        if let Some((old, _, next)) = around.next.as_ref().filter(|(_, next, _)| view(*next).is_some_and(|next| next.pp_same(line))) {
            return Ok(beside(next, tree, Some(*old)));
        }
        let inside = |at: Option<usize>| at.filter(|at| tree.item_of(*at).is_some());
        let (prev, next) = (inside(around.run.prev), inside(around.run.next));
        for (at, before) in [(prev, None), (next, next)] {
            let Some(at) = at.filter(|at| text.edit.old.get(*at).is_some_and(|old| old.pp_same(line))) else { continue };
            let indents = self.level_round(text.paras, at, lists)?.map(|level| level.indents).unwrap_or_default();
            let stays = Place { want: Want { base: tree.item_of(at), own: Own::Nothing }, indents, ..Place::default() };
            return Ok(beside(&stays, tree, before));
        }
        let Some(row) = line.pp.as_deref().filter(|row| row.bullet) else { return Ok(Place::default()) };
        let same = |place: &Place, new: usize| {
            view(new)
                .and_then(|view| view.pp.as_deref())
                .is_some_and(|beside| beside.bullet && list_part_same(Some(beside), Some(row), place.indents))
        };
        if let Some((_, last)) = around.last.filter(|(at, last)| same(last, *at)) {
            return Ok(beside(last, tree, None));
        }
        if let Some((old, _, next)) = around.next.as_ref().filter(|(_, at, next)| same(next, *at)) {
            return Ok(beside(next, tree, Some(*old)));
        }
        if let (Some(prev), Some(_)) = (prev, next) {
            return self.place_of_another_bullet(text, (prev, line), tree, lists);
        }
        let list = self.list_for(text, row, lists)?;
        Ok(Place { indents: list.indents, want: Want { base: None, own: Own::List(list) }, ..Place::default() })
    }
}

/// Where a line goes that is put beside one that stands at `place`: a new item of its list, another paragraph of its header, or outside every list as it is.
fn beside(place: &Place, tree: &ListTree, before: Option<usize>) -> Place {
    let own = &place.want.own;
    let item = place.want.base.filter(|base| matches!(own, Own::Nothing) && tree.kind(*base) == Some(Kind::Item));
    let want = match item {
        Some(item) => Want { base: tree.parent(item), own: Own::Item },
        None => place.want.clone(),
    };
    Place { want, indents: place.indents, before, near: (None, None) }
}

/// The runs of paragraphs put in, each between the paragraphs of the file that stay on its two sides.
fn runs_of(text: TextOf<'_>, following: &[Option<usize>]) -> Vec<Run> {
    let steps = &text.edit.steps;
    let list_of = |at: Option<usize>| at.and_then(|at| text.paras.get(at)).and_then(|para| para.list);
    let same = |at: Option<usize>, new: usize| {
        let old = at.and_then(|at| text.edit.old.get(at));
        old.zip(text.edit.new.get(new)).is_some_and(|(old, new)| old.pp_same(new))
    };
    let mut out: Vec<Run> = Vec::new();
    let mut prev: Option<usize> = None;
    let mut k = 0usize;
    while let Some(step) = steps.get(k) {
        if let Step::Keep { old, .. } | Step::Edit { old, .. } = *step {
            prev = Some(old);
        }
        let len = steps.get(k..).unwrap_or_default().iter().take_while(|step| matches!(step, Step::Insert { .. })).count();
        if len > 0 {
            let run = k..k.saturating_add(len);
            let next = following.get(k).copied().flatten();
            let apart = list_of(next).is_some() && list_of(next) != list_of(prev);
            let with_next = |step: &Step| matches!(*step, Step::Insert { new } if apart && !same(prev, new) && same(next, new));
            let split = steps.get(run.clone()).unwrap_or_default().iter().position(with_next).map_or(run.end, |at| k.saturating_add(at));
            out.push(Run { steps: run, split, prev, next });
        }
        k = k.saturating_add(len.max(1));
    }
    out
}

/// The stretches of steps that write the lists `cut`, each with where its list begins.
fn regions(text: TextOf<'_>, runs: &[Run], cut: &HashSet<usize>) -> Vec<(Range<usize>, usize)> {
    let list_of =
        |at: Option<usize>| at.and_then(|at| text.paras.get(at)).and_then(|para| para.list).map(|span| span.0).filter(|list| cut.contains(list));
    let mut runs = runs.iter().peekable();
    let mut out: Vec<(Range<usize>, usize)> = Vec::new();
    for (k, step) in text.edit.steps.iter().enumerate() {
        while runs.next_if(|run| run.steps.end <= k).is_some() {}
        let list = match *step {
            Step::Keep { old, .. } | Step::Edit { old, .. } | Step::Remove { old } => list_of(Some(old)),
            Step::Insert { .. } => runs.peek().and_then(|run| list_of(if k < run.split { run.prev } else { run.next })),
        };
        let Some(list) = list else { continue };
        match out.last_mut() {
            Some((steps, open)) if *open == list && steps.end == k => steps.end = k.saturating_add(1),
            _ => out.push((k..k.saturating_add(1), list)),
        }
    }
    out
}
