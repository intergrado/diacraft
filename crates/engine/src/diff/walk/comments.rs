//! The comments of a pair of pages and of a pair of shapes, paired by their numbers: one that only one side holds is added or removed, and one whose text changed is told with both.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::Comment;

use crate::check::meter::Stop;
use crate::diff::comment_index::{CommentIndex, shapes_on};
use crate::diff::show::{VALUE_CHARS, plain};
use crate::diff::{Item, Kind, Side, Walk};

/// Makes the item of a comment that differs from what it was and what it is.
pub(super) type MakeItem<'a> = dyn Fn(Kind, Option<String>, Option<String>, Option<String>) -> Item + 'a;

impl<'d> Walk<'d> {
    /// The comments on a pair of shapes, each given by its page and its `ID`.
    pub(super) fn comment_items(&self, make: &MakeItem<'_>, old_at: (u32, Option<u32>), new_at: (u32, Option<u32>)) -> Result<(), Stop> {
        let old_on = self.comments_of(&self.old)?.map_or_else(Vec::new, |index| index.at(old_at));
        let new_on = self.comments_of(&self.new)?.map_or_else(Vec::new, |index| index.at(new_at));
        self.tell_comments(make, &old_on, &new_on)
    }

    /// The comments on a pair of pages themselves: those on no shape and those on a shape the page does not have. **One that was on a shape that the other drawing no longer has**, as
    /// after an ungroup, was not added and not taken away: its words alone can differ.
    pub(super) fn page_comment_items(&self, make: &MakeItem<'_>, old_page: u32, new_page: u32) -> Result<(), Stop> {
        let (old, new) = (self.comments_of(&self.old)?, self.comments_of(&self.new)?);
        let mut old_on = old.map_or_else(Vec::new, |index| index.at((old_page, None)));
        let mut new_on = new.map_or_else(Vec::new, |index| index.at((new_page, None)));
        let from_shapes = self.left_their_shapes((old, old_page), &new_on, &old_on, (&self.new, new_page))?;
        let to_shapes = self.left_their_shapes((new, new_page), &old_on, &new_on, (&self.old, old_page))?;
        old_on.extend(from_shapes);
        new_on.extend(to_shapes);
        self.tell_comments(make, &old_on, &new_on)
    }

    /// The comments of `from`'s page that are on a shape which `on`'s page does not have, for those of `theirs` that `ours` does not list: the same comments, of the same date, whose
    /// shape went.
    fn left_their_shapes(
        &self,
        (from, from_page): (Option<&CommentIndex<'d>>, u32),
        theirs: &[&'d Arc<Comment>],
        ours: &[&'d Arc<Comment>],
        (on, on_page): (&Side<'d>, u32),
    ) -> Result<Vec<&'d Arc<Comment>>, Stop> {
        let Some(from) = from else { return Ok(Vec::new()) };
        self.step(theirs.len().saturating_add(ours.len()))?;
        let listed: HashSet<u32> = ours.iter().map(|c| c.id).collect();
        let candidates: Vec<(&Arc<Comment>, &'d Arc<Comment>)> = theirs
            .iter()
            .filter(|c| !listed.contains(&c.id))
            .filter_map(|c| from.on_a_shape(from_page, c.id).filter(|found| found.date == c.date).map(|found| (*c, found)))
            .collect();
        if candidates.is_empty() {
            return Ok(Vec::new());
        }
        let there = shapes_on(on.doc, on_page, &mut |n| self.step(n))?;
        Ok(candidates.into_iter().map(|(_, found)| found).filter(|found| found.shape.is_some_and(|shape| !there.contains(&shape))).collect())
    }

    /// The comments of one drawing, indexed once; `None` for a drawing with none.
    fn comments_of<'s>(&self, side: &'s Side<'d>) -> Result<Option<&'s CommentIndex<'d>>, Stop> {
        if side.doc.comments.is_empty() {
            return Ok(None);
        }
        if side.comments.get().is_none() {
            let index = CommentIndex::of(side.doc, &mut |n| self.step(n))?;
            let _ = side.comments.set(index);
        }
        Ok(side.comments.get())
    }

    /// Tells the comments of one place of each drawing.
    fn tell_comments(&self, make: &MakeItem<'_>, old_on: &[&'d Arc<Comment>], new_on: &[&'d Arc<Comment>]) -> Result<(), Stop> {
        if old_on.is_empty() && new_on.is_empty() {
            return Ok(());
        }
        self.step(old_on.len().saturating_add(new_on.len()))?;
        let (mut old_ids, mut new_by): (HashSet<u32>, HashMap<u32, &Arc<Comment>>) = (HashSet::new(), HashMap::new());
        for c in old_on {
            old_ids.insert(c.id);
        }
        for c in new_on {
            new_by.entry(c.id).or_insert(c);
        }
        let said = |c: &Comment| plain(&c.text, VALUE_CHARS);
        for c in old_on {
            match new_by.get(&c.id) {
                Some(n) if n.text != c.text => {
                    self.emit(Kind::Comments, || make(Kind::Comments, Some("Comment".to_owned()), Some(said(c)), Some(said(n))))
                }
                Some(_) => {}
                None => self.emit(Kind::Comments, || make(Kind::Comments, Some("Comment".to_owned()), Some(said(c)), None)),
            }
        }
        for c in new_on.iter().filter(|c| !old_ids.contains(&c.id)) {
            self.emit(Kind::Comments, || make(Kind::Comments, Some("Comment".to_owned()), None, Some(said(c))));
        }
        Ok(())
    }
}
