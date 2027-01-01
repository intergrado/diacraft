//! Writing the lines of a list that a save cuts: the bytes between two paragraphs are written anew as the walk over them says ([`super::walk`]), and a paragraph's own only as its edit says.

use std::collections::HashMap;
use std::rc::Rc;

use diacraft_container::xml_scan::{AttrSpan, tag_attributes};

use super::super::insert_steps::{LineIn, line_put_in};
use super::super::{EditPlan, NearCache, ParaAt, para_at, tag_end};
use super::regions::{Place, Region};
use super::rows::{Indents, LineRows, paragraph_part};
use super::shape_lists::TextOf;
use super::tree::{Beside, Kind, ListTree, is_declaration, local_of, name_at, split};
use super::walk::{Event, Walk};
use crate::write::elements::frame::Editor;
use crate::write::markup::emit::Pfx;
use crate::write::paragraphs::runs::{Props, Step};
use crate::write::paragraphs::zero::{Target, Zero};
use crate::write::{WriteError, splice};

/// The words of a fault of the walk over a list: a tag it names that the part does not have.
const WORDS_NOT_THERE: &str = "an element of a list that is not in the part";

/// What the first pass of a retext found for the paragraphs of a shape.
pub(in crate::write::paragraphs::text) struct Found<'f> {
    pub(in crate::write::paragraphs::text) plans: &'f mut [Option<EditPlan>],
    pub(in crate::write::paragraphs::text) incoming: &'f mut HashMap<Target, Vec<Zero>>,
    pub(in crate::write::paragraphs::text) cache: &'f mut NearCache,
}

impl Editor<'_, '_> {
    /// Writes the lines of `region`, `scope` being the scope of the shape's own element. Gives the last paragraph of the file that stays, when one does.
    pub(in crate::write::paragraphs::text) fn write_region(
        &mut self,
        text: TextOf<'_>,
        region: &Region,
        scope: u32,
        found: &mut Found<'_>,
    ) -> Result<Option<usize>, WriteError> {
        // The lists are written under the prefixes in force outside them, which a list's own tag may hide from what stands beside it.
        let pfx = Pfx::of(&mut self.scopes, scope, self.work);
        let mut walk = Walk::new(Rc::clone(&region.tree));
        let mut last = None;
        for (k, place) in region.steps.clone().zip(&region.places) {
            let step = text.edit.steps.get(k).copied().ok_or(WriteError::Mismatch("a plan names a step that is not in it"))?;
            match (step, place) {
                (Step::Remove { .. }, _) => walk.removed = true,
                (Step::Insert { new }, Some(place)) => self.put_line_in(text, new, (&mut walk, place), &pfx, found)?,
                (Step::Keep { old, new } | Step::Edit { old, new }, Some(place)) => {
                    let at = para_at(text.paras, old)?;
                    walk.take(old, Some(&place.want));
                    walk.go_to(&place.want);
                    self.write_between(&mut walk, (at.lead, at.open.0), &pfx)?;
                    walk.written(at.end);
                    // What is put before the paragraph goes right before it: the bytes before it are written.
                    let at = ParaAt { lead: at.open.0, ..at };
                    if matches!(step, Step::Edit { .. }) {
                        self.write_line(text, (k, old, new), (&at, place), found)?;
                    } else if !found.incoming.is_empty() {
                        self.put_edges(&at, (old, new), found.incoming, None, &mut found.cache.expect)?;
                    }
                    self.declare_on_line(&region.tree, &at, old, place)?;
                    last = Some(old);
                }
                _ => return Err(WriteError::Mismatch("a line of a list that has no place")),
            }
        }
        walk.finish();
        let end = region.tree.span.1;
        self.write_between(&mut walk, (end, end), &pfx)?;
        self.texts.restructured = true;
        Ok(last)
    }

    /// Writes the paragraph `old` of the file, which is `new` in the model's text and stands at `place`, as the plan of step `k` says.
    fn write_line(
        &mut self,
        text: TextOf<'_>,
        (k, old, new): (usize, usize, usize),
        (at, place): (&ParaAt, &Place),
        found: &mut Found<'_>,
    ) -> Result<(), WriteError> {
        let (Some(was), Some(now)) = (text.edit.old.get(old), text.edit.new.get(new)) else {
            return Err(WriteError::Mismatch("a plan names a paragraph the text does not have"));
        };
        let plan = found.plans.get_mut(k).and_then(Option::take).ok_or(WriteError::Mismatch("a plan names a paragraph that was not read"))?;
        let level = self.level_round(text.paras, old, &mut found.cache.lists)?.map(|level| level.place).unwrap_or_default();
        let rows = LineRows::of((was, level), (now, place.label));
        self.write_edit(at, (old, new), (was, now, text.edit.at.as_ref(), &rows), plan, found.incoming, found.cache)
    }

    /// Puts the line `new` of the model's text in at its place.
    fn put_line_in(
        &mut self,
        text: TextOf<'_>,
        new: usize,
        (walk, place): (&mut Walk, &Place),
        pfx: &Pfx,
        found: &mut Found<'_>,
    ) -> Result<(), WriteError> {
        let line = text.edit.new.get(new).ok_or(WriteError::Mismatch("a plan names a paragraph the text does not have"))?;
        // The style of a paragraph of the file with its row, in a list whose level states what this one's does.
        let mut named = None;
        for near in [place.near.0, place.near.1].into_iter().flatten() {
            if !text.edit.old.get(near).is_some_and(|old| old.pp_same(line)) {
                continue;
            }
            let level = self.level_round(text.paras, near, &mut found.cache.lists)?.map(|level| level.place).unwrap_or_default();
            if level == place.label {
                named = Some(near);
                break;
            }
        }
        let row = line.pp.as_deref().map(|row| paragraph_part(row, place.label));
        let zeros = found.incoming.remove(&Target::New(new)).unwrap_or_default();
        let markup = line_put_in(self, text, LineIn { new, line, row, named, near: place.near, zeros }, pfx, found.cache)?;
        if let Some(before) = place.before {
            walk.take(before, Some(&place.want));
        }
        walk.go_to(&place.want);
        walk.events.push(Event::Line(markup));
        Ok(())
    }

    /// Writes what the walk has between the line written last and the next, whose start tag is at `next.1` after white space from `next.0` on. Bytes that say the same stay.
    fn write_between(&mut self, walk: &mut Walk, next: (usize, usize), pfx: &Pfx) -> Result<(), WriteError> {
        if walk.is_as_the_file() {
            return Ok(());
        }
        let from = walk.from;
        if let Some(book) = self.book.as_mut() {
            book.unit_removed(from, next.1, self.work);
        }
        let tree = Rc::clone(&walk.tree);
        let t = &pfx.text;
        let mut out = String::new();
        for event in std::mem::take(&mut walk.events) {
            self.work.order_steps = self.work.order_steps.saturating_add(1);
            match event {
                Event::Open(node) => {
                    let tag = tree.nodes.get(node).ok_or(WriteError::Mismatch(WORDS_NOT_THERE))?.open;
                    self.copy_of((tag.lead, tag.end), &mut out)?;
                }
                Event::Close(node) => {
                    let tag = tree.nodes.get(node).ok_or(WriteError::Mismatch(WORDS_NOT_THERE))?.close;
                    self.copy_of((tag.lead, tag.end), &mut out)?;
                }
                Event::Again(node) => self.goes_on(&tree, node, pfx, &mut out)?,
                Event::Beside(beside) => self.copy_of((beside.from, beside.to), &mut out)?,
                Event::Moved(beside) => self.outside_its_list(&tree, beside, &mut out)?,
                Event::OpenList(list) => {
                    let (open, _) = self.list_tags(&list, t, &pfx.declare)?;
                    out.push_str(&open);
                }
                Event::CloseList(list) => out.push_str(&list.tags(t, &pfx.declare).1),
                Event::OpenItem => self.push_markup(&mut out, &format!("<{t}:list-item{}>", pfx.declare))?,
                Event::CloseItem => self.push_markup(&mut out, &format!("</{t}:list-item>"))?,
                Event::Line(line) => out.push_str(&line),
            }
        }
        self.copy_of(next, &mut out)?;
        self.splicer.replace(from, next.1, out);
        Ok(())
    }

    /// The bytes of the file from `span.0` to `span.1`, as they are, after `out`: what they name is named still.
    fn copy_of(&mut self, span: (usize, usize), out: &mut String) -> Result<(), WriteError> {
        let copy = self.bytes.get(span.0..span.1).and_then(|bytes| std::str::from_utf8(bytes).ok()).ok_or(WriteError::Mismatch(WORDS_NOT_THERE))?;
        self.work.charge_copy(copy.len(), self.limits)?;
        if let Some(book) = self.book.as_mut() {
            book.unit_kept(span.0, span.1, self.work);
        }
        out.push_str(copy);
        Ok(())
    }

    /// The start tag of the element `node` of the lists as it goes on after a line left it: the file's tag without its `xml:id` and, for an item, its start value, which stay with the first. A list
    /// that shows numbers goes on with them (`text:continue-numbering`, ODF 1.4 Part 3 §19.786).
    fn goes_on(&mut self, tree: &ListTree, node: usize, pfx: &Pfx, out: &mut String) -> Result<(), WriteError> {
        let node = tree.nodes.get(node).ok_or(WriteError::Mismatch(WORDS_NOT_THERE))?;
        let tag = node.open;
        let mut spans: Vec<AttrSpan> = Vec::new();
        self.work.charge_attribute_bytes(tag.end.saturating_sub(tag.start))?;
        let parts = tag_attributes(self.bytes, tag.start, tag.end, &mut spans).ok_or(WriteError::Mismatch(WORDS_NOT_THERE))?;
        let goes = |local: &str| match node.kind {
            Kind::List => matches!(local, "id" | "continue-numbering" | "continue-list"),
            Kind::Item => matches!(local, "id" | "start-value"),
            Kind::Header => local == "id",
        };
        let mut from = tag.start;
        for span in spans.iter().filter(|span| local_of(self.bytes, span).is_some_and(goes)) {
            self.copy_of((from, span.lead), out)?;
            from = span.end;
        }
        self.copy_of((from, parts.attrs_end), out)?;
        if let Some(style) = node.style.as_ref().filter(|_| node.kind == Kind::List)
            && self.list_levels(style)?.numbered
        {
            self.work.charge_attribute(self.limits)?;
            let (name, _) = name_at(self.bytes, tag.start).ok_or(WriteError::Mismatch(WORDS_NOT_THERE))?;
            match split(name).0 {
                "" => self.push_markup(out, &format!("{} {}:continue-numbering=\"true\"", pfx.declare, pfx.text))?,
                prefix => self.push_markup(out, &format!(" {prefix}:continue-numbering=\"true\""))?,
            }
        }
        self.copy_of((parts.attrs_end, tag.end), out)
    }

    /// What stood beside the lines in a list that is not open there, as it is. An element whose lists declare prefixes for it declares them itself.
    fn outside_its_list(&mut self, tree: &ListTree, beside: Beside, out: &mut String) -> Result<(), WriteError> {
        let (from, to) = (beside.from, beside.to);
        let bytes = self.bytes.get(from..to).ok_or(WriteError::Mismatch(WORDS_NOT_THERE))?;
        let start = bytes.iter().position(|b| *b == b'<').map(|at| from.saturating_add(at)).filter(|_| tree.declares());
        let element = start.and_then(|at| Some((at, name_at(self.bytes, at)?.0))).filter(|(_, name)| !name.starts_with(['!', '?']));
        let Some((start, name)) = element else { return self.copy_of((from, to), out) };
        let after = start.saturating_add(1).saturating_add(name.len());
        self.copy_of((from, after), out)?;
        for (name, uri) in self.declared_round(tree, Some(beside.holder), None, start)? {
            self.push_markup(out, &format!(" {name}=\"{}\"", splice::escape_value(&uri, b'"')))?;
        }
        self.copy_of((after, to), out)
    }

    /// Declares on the paragraph at `at`, numbered `old` in the file, what the elements of the lists that it leaves declare.
    fn declare_on_line(&mut self, tree: &ListTree, at: &ParaAt, old: usize, place: &Place) -> Result<(), WriteError> {
        if !tree.declares() {
            return Ok(());
        }
        let mut spans: Vec<AttrSpan> = Vec::new();
        let parts = tag_attributes(self.bytes, at.open.0, at.open.1, &mut spans).ok_or(WriteError::Mismatch(WORDS_NOT_THERE))?;
        for (name, uri) in self.declared_round(tree, tree.item_of(old), place.want.base, at.open.0)? {
            self.count_markup(name.len().saturating_add(uri.len()))?;
            match name.split_once(':') {
                Some((_, prefix)) => {
                    self.splicer.declare(at.open.0, parts.attrs_end, prefix, &uri);
                }
                None => self.splicer.insert(parts.attrs_end, format!(" {name}=\"{}\"", splice::escape_value(&uri, b'"'))),
            }
        }
        Ok(())
    }

    /// The declarations in force at the start tag at `tag` that the elements from `inner` out to `stays` (not itself) make, by name, but for those the tag makes itself.
    fn declared_round(
        &mut self,
        tree: &ListTree,
        inner: Option<usize>,
        stays: Option<usize>,
        tag: usize,
    ) -> Result<Vec<(String, String)>, WriteError> {
        let mut own: Vec<(String, String)> = Vec::new();
        self.declarations(tag, &mut own)?;
        let mut out: Vec<(String, String)> = Vec::new();
        let mut node = inner;
        while let Some(here) = node.filter(|here| Some(*here) != stays) {
            let Some(element) = tree.nodes.get(here) else { break };
            if element.declares {
                let mut made: Vec<(String, String)> = Vec::new();
                self.declarations(element.open.start, &mut made)?;
                made.retain(|(name, _)| !own.iter().chain(&out).any(|(known, _)| known == name));
                out.append(&mut made);
            }
            node = element.parent;
        }
        Ok(out)
    }

    /// Adds the declarations of the start tag at `tag` to `out`, each as its name and its URI.
    fn declarations(&mut self, tag: usize, out: &mut Vec<(String, String)>) -> Result<(), WriteError> {
        let end = tag_end(self.bytes, tag).ok_or(WriteError::Mismatch(WORDS_NOT_THERE))?;
        self.work.charge_attribute_bytes(end.saturating_sub(tag))?;
        let mut spans: Vec<AttrSpan> = Vec::new();
        tag_attributes(self.bytes, tag, end, &mut spans).ok_or(WriteError::Mismatch(WORDS_NOT_THERE))?;
        for span in spans.iter().filter(|span| is_declaration(self.bytes, span)) {
            let bytes = |(from, to): (usize, usize)| self.bytes.get(from..to).unwrap_or_default();
            out.push((String::from_utf8_lossy(bytes(span.name)).into_owned(), crate::package::unescape(bytes(span.value))));
        }
        Ok(())
    }

    /// The rows of a line that stays where it stands in the file, `old` there and `new` in the model's text: in its list, or, for a paragraph of no list that is given a bullet, in a list that the save
    /// makes round it.
    pub(in crate::write::paragraphs::text) fn line_rows(
        &mut self,
        text: TextOf<'_>,
        (old, new): (usize, usize),
        cache: &mut NearCache,
    ) -> Result<LineRows, WriteError> {
        let (Some(was), Some(now)) = (text.edit.old.get(old), text.edit.new.get(new)) else {
            return Err(WriteError::Mismatch("a plan names a paragraph the text does not have"));
        };
        if was.pp_same(now) {
            return Ok(LineRows { was: Props::nothing(), now: None, wrap: None });
        }
        let round = self.level_round(text.paras, old, &mut cache.lists)?.map(|level| level.place).unwrap_or_default();
        let row = now.pp.as_deref().filter(|row| row.bullet && text.paras.get(old).is_some_and(|at| at.item.is_none()));
        let Some(row) = row else {
            let mut rows = LineRows::of((was, round), (now, round));
            if let Some(at) = text.paras.get(old) {
                self.say_over_parents(at, text.edit.at.as_ref(), (was, now), &mut rows)?;
            }
            return Ok(rows);
        };
        let list = self.list_for(text, row, &mut cache.lists)?;
        Ok(LineRows { wrap: Some(Rc::clone(&list)), ..LineRows::of((was, Indents::default()), (now, list.place)) })
    }
}
