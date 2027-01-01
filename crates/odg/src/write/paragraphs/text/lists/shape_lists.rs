//! The lists of a shape's text, read when a line of one changes, and the list that a line with a bullet is put in: one that names the style of a list of the shape that reads as the line's row
//! does, so that a bullet taken off, saved and put back has the look it had, and else one of a new style.

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use super::super::{ParaAt, TextEdit};
use super::new_list::NewList;
use super::place::LabelPlace;
use super::rows::{Indents, paragraph_part, stated};
use super::tree::{Kind, ListTree};
use crate::read::values::label_widths::{lines_of, widths_of_new};
use crate::write::elements::frame::Editor;
use crate::write::markup::scan::Fam;
use crate::write::paragraphs::runs::{ListSpec, Props, View};
use crate::write::{WriteError, WriteWork};

/// The words of a refusal of a text whose lists take more memory than there is.
const WORDS_MEMORY: &str = "memory for the lists of a text";

/// What a save has read of the lists of one shape's text.
#[derive(Default)]
pub(in crate::write::paragraphs::text) struct ShapeLists {
    /// The lists of the text, by where each begins.
    trees: HashMap<usize, Rc<ListTree>>,
    /// The lists of the text by what the row of a line in them says of its list: at each level, and at any.
    alike: Option<HashMap<String, Rc<NewList>>>,
    /// The bytes of memory they are counted for.
    held: u64,
}

/// The level of a list style that a line of the file stands under.
#[derive(Clone, Debug)]
pub(in crate::write::paragraphs::text) struct LevelAt {
    pub(in crate::write::paragraphs::text) style: Rc<str>,
    pub(in crate::write::paragraphs::text) number: usize,
    /// It shows a mark; else a number.
    pub(in crate::write::paragraphs::text) bullet: bool,
    pub(in crate::write::paragraphs::text) place: LabelPlace,
}

/// The paragraphs of a shape in the file and what the model has for them.
#[derive(Clone, Copy)]
pub(in crate::write::paragraphs::text) struct TextOf<'t> {
    pub(in crate::write::paragraphs::text) paras: &'t [ParaAt],
    pub(in crate::write::paragraphs::text) edit: &'t TextEdit,
}

impl Editor<'_, '_> {
    /// The lists round the paragraph numbered `at`, read once: `None` for a paragraph in no list.
    pub(in crate::write::paragraphs::text) fn lists_round(
        &mut self,
        paras: &[ParaAt],
        at: usize,
        lists: &mut ShapeLists,
    ) -> Result<Option<Rc<ListTree>>, WriteError> {
        let Some(span) = paras.get(at).and_then(|para| para.list) else { return Ok(None) };
        if let Some(read) = lists.trees.get(&span.0) {
            return Ok(Some(Rc::clone(read)));
        }
        let Some(tree) = ListTree::read(self.bytes, paras, at, (self.limits, &mut *self.work))? else { return Ok(None) };
        lists.held = lists.held.saturating_add(tree.held);
        let tree = Rc::new(tree);
        lists.trees.try_reserve(1).map_err(|_| WriteError::Limit { what: WORDS_MEMORY, max: 0 })?;
        lists.trees.insert(span.0, Rc::clone(&tree));
        Ok(Some(tree))
    }

    /// The level that the paragraph numbered `at` stands under: `None` for one in no list, in a list's header or under a level that shows nothing.
    pub(in crate::write::paragraphs::text) fn level_round(
        &mut self,
        paras: &[ParaAt],
        at: usize,
        lists: &mut ShapeLists,
    ) -> Result<Option<LevelAt>, WriteError> {
        let Some(tree) = self.lists_round(paras, at, lists)? else { return Ok(None) };
        let Some(list) = tree.item_of(at).filter(|item| tree.kind(*item) == Some(Kind::Item)).and_then(|item| tree.parent(item)) else {
            return Ok(None);
        };
        let Some(style) = tree.nodes.get(list).and_then(|list| list.style.clone()) else { return Ok(None) };
        let number = tree.level(list);
        let levels = self.list_levels(&style)?;
        Ok(levels.level(number).map(|level| LevelAt { style, number, bullet: level.bullet, place: level.place }))
    }

    /// The list a line of the row `row` is put in: the one like it ([`Editor::list_like`]), else one of a style made from the row.
    pub(in crate::write::paragraphs::text) fn list_for(
        &mut self,
        text: TextOf<'_>,
        row: &Props,
        lists: &mut ShapeLists,
    ) -> Result<Rc<NewList>, WriteError> {
        if let Some(like) = self.list_like(text, row, None, lists)? {
            return Ok(like);
        }
        let name = self.list_style(row)?;
        let place = row.list.as_ref().map(place_of_new).unwrap_or_default();
        Ok(Rc::new(NewList { name, levels: 1, place }))
    }

    /// The row `row` of a line as its paragraph says it in its list: at the level `depth` of the file's list style `style`, or in a new list of the row (`None`). A level that places its label by widths
    /// gives a part of the indents. `None` where the paragraph says the row as it is.
    pub(in crate::write) fn placed_row(&mut self, level: Option<(&str, usize)>, row: &Props) -> Result<Option<Arc<Props>>, WriteError> {
        let Some(spec) = &row.list else { return Ok(None) };
        let place = match level {
            Some((style, depth)) => self.list_levels(style)?.level(depth).map(|level| level.place),
            None => Some(place_of_new(spec)),
        };
        let Some(place @ LabelPlace::Widths(_)) = place else { return Ok(None) };
        self.work.charge_style_key(row.key.len(), self.limits)?;
        Ok(Some(Arc::new(paragraph_part(row, place))))
    }

    /// A list that names the style of a list of the shape whose lines read as `row` does, the most of the row's indents stated by its level: at the level `level` of the style, for a line that stays
    /// in the lists round that level, and at any level, with the lists round it, for one that stands in none.
    pub(in crate::write::paragraphs::text) fn list_like(
        &mut self,
        text: TextOf<'_>,
        row: &Props,
        level: Option<usize>,
        lists: &mut ShapeLists,
    ) -> Result<Option<Rc<NewList>>, WriteError> {
        let Some(spec) = &row.list else { return Ok(None) };
        if lists.alike.is_none() {
            lists.alike = Some(self.lists_alike(text.paras, &text.edit.old, lists)?);
        }
        let Some(alike) = lists.alike.as_ref().filter(|alike| !alike.is_empty()) else { return Ok(None) };
        // A list of widths whose level gives the gap the row asks for, else one whose level states the most of the row's indents.
        let lines = lines_of(spec.ind_left, spec.ind_first, spec.gap);
        let by_widths =
            alike.get(&key_of(&widths_says(spec), level)).filter(|list| matches!(list.place, LabelPlace::Widths(widths) if widths.serves(lines)));
        if let Some(found) = by_widths {
            return Ok(Some(Rc::clone(found)));
        }
        let combinations = [(true, true), (true, false), (false, true), (false, false)];
        Ok(combinations.into_iter().find_map(|(left, first)| {
            let key = key_of(&format!("{:?}", stated(spec, Indents { left, first })), level);
            alike.get(&key).map(Rc::clone)
        }))
    }

    /// The lists of the text by what the rows of their lines, `old`, say of them ([`ShapeLists::alike`]): the first of each in the order of the text.
    fn lists_alike(&mut self, paras: &[ParaAt], old: &[View], lists: &mut ShapeLists) -> Result<HashMap<String, Rc<NewList>>, WriteError> {
        let mut out: HashMap<String, Rc<NewList>> = HashMap::new();
        // The lines of one list mostly have one row: a line like the one before it says nothing new.
        let mut before: Option<(usize, usize, &str)> = None;
        for (at, para) in paras.iter().enumerate().filter(|(_, para)| para.item.is_some()) {
            self.work.order_steps = self.work.order_steps.saturating_add(1);
            let Some(row) = old.get(at).and_then(|view| view.pp.as_deref()) else { continue };
            let Some(spec) = &row.list else { continue };
            let list = self.lists_round(paras, at, lists)?.and_then(|tree| tree.item_of(at).and_then(|item| tree.parent(item)));
            let here = (para.list.map_or(0, |span| span.0), list.unwrap_or(0), row.key.as_str());
            if before == Some(here) {
                continue;
            }
            before = Some(here);
            let Some(level) = self.level_round(paras, at, lists)? else { continue };
            let says = match level.place {
                LabelPlace::Aligned(indents) => format!("{:?}", stated(spec, indents)),
                LabelPlace::Widths(_) => widths_says(spec),
            };
            self.work.charge_style_key(says.len().saturating_mul(2), self.limits)?;
            out.try_reserve(2).map_err(|_| WriteError::Limit { what: WORDS_MEMORY, max: 0 })?;
            for (key, levels) in [(key_of(&says, Some(level.number)), 1), (key_of(&says, None), level.number)] {
                out.entry(key).or_insert_with(|| Rc::new(NewList { name: level.style.to_string(), levels, place: level.place }));
            }
        }
        Ok(out)
    }

    /// The tags round the items of `list` ([`NewList::tags`]), counted. Its list style is named once more, when it is one of the part: a style made by the save is counted by nothing.
    pub(in crate::write::paragraphs::text) fn list_tags(&mut self, list: &NewList, t: &str, declare: &str) -> Result<(String, String), WriteError> {
        self.work.charge_attribute(self.limits)?;
        let (open, close) = list.tags(t, declare);
        self.count_markup(open.len().saturating_add(close.len()))?;
        if let Some(book) = self.book.as_mut()
            && let Some(at) = book.find_def(&list.name, Fam::List)
        {
            book.add_reference(at);
        }
        Ok((open, close))
    }
}

/// How the level of a new list of the row `spec` places its label, as its list style is made.
fn place_of_new(spec: &ListSpec) -> LabelPlace {
    LabelPlace::Widths(widths_of_new(spec.ind_left, spec.ind_first, spec.gap))
}

/// Gives back the memory that the lists of a text were counted for.
pub(in crate::write::paragraphs::text) fn release(lists: &ShapeLists, work: &mut WriteWork) {
    work.release(lists.held);
}

/// What a row says of a list whose level places its label by widths: its mark, its face, its size and the gap, to a millionth of an inch.
fn widths_says(spec: &ListSpec) -> String {
    let gap = (lines_of(spec.ind_left, spec.ind_first, spec.gap).gap * 1e6).round() / 1e6;
    format!("w{:?}", ListSpec { ind_left: None, ind_first: None, gap: Some(gap), ..spec.clone() })
}

/// What the lines of a list say of it, at the level `level` of its style or at any.
fn key_of(says: &str, level: Option<usize>) -> String {
    format!("{says}@{}", level.map(|level| level.to_string()).unwrap_or_default())
}
