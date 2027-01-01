//! Which lists each paragraph of a text stands in as the text is written from the model.
//!
//! The file's markup says of a paragraph which lists and items it opens, and nothing of those it goes on in. So each list and item is told here by the paragraph that opened it: a paragraph stands in the
//! lists it was read in whatever became of the lines before it. An element is written as the file had it the first time, and one that goes on after a line left it is opened again under a tag that
//! repeats no name and no start value. A line typed beside one whose row it has is an item of the same list.

use std::sync::Arc;

use diacraft_doc::{MAX_LIST_LEVELS, OdfParagraph, RawAttrs, RawElement, Stamp};

use super::list_element::ListElement;
use super::lists::{Want, count_beside};
use super::{Held, WORDS_LIST_DEPTH, WORDS_LIST_LEVELS, bare, local_of, prefix_of, refuse};
use crate::write::elements::frame::Editor;
use crate::write::markup::emit::Pfx;
use crate::write::markup::scan::ScanPage;
use crate::write::paragraphs::runs::Props;
use crate::write::{WriteError, WriteWork};

/// A list or an item round a paragraph.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Round {
    /// The file's, by its number among [`ListsRound::elements`].
    File(usize),
    /// The item of the line of this number, which is put in.
    PutIn(usize),
}

/// A list or an item of the file.
struct Element<'h> {
    /// `None` for one that the markup names no element of.
    shell: Option<&'h RawElement>,
    opened: bool,
}

/// Where a line of the text stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Line {
    /// In the lists of this paragraph of the file.
    OfTheFile(usize),
    /// It is put in, before this paragraph of the file, whose row it has, when there is one.
    PutIn(Option<usize>),
    /// It is this paragraph of the file, whose row is another by now, which says the list it is in.
    ByItsRow(usize),
}

/// The lists of the file's text, and those the line written last stands in.
pub(super) struct ListsRound<'h> {
    elements: Vec<Element<'h>>,
    /// The lists round each paragraph of the file, the outermost first.
    round: Vec<Vec<Level>>,
    /// What each line of the text is, and the stamp of its row.
    lines: Vec<(Line, Stamp)>,
    /// The lists that are open.
    open: Vec<Level>,
    /// The lists of the file that the line written last stands in, none for one in no list of the file, and the stamp of its row.
    last: Option<(Vec<Level>, Stamp)>,
    /// A line has a bullet of its row, in a list that is none of the file's.
    has_own: bool,
}

/// A list and its item.
pub(super) type Level = (Round, Round);

impl<'h> ListsRound<'h> {
    /// The lists of the paragraphs `held` of the file, for a text whose lines are `matched` and have rows of the stamps `rows`. Charged before the walk. Where the file's text has no list, nothing is
    /// walked: every line is in the list that its own row says. (The match charged the paragraphs.)
    pub(super) fn of(
        held: &'h [OdfParagraph],
        matched: &[Option<Held<'_>>],
        rows: impl Iterator<Item = Stamp>,
        work: &mut WriteWork,
    ) -> Result<ListsRound<'h>, WriteError> {
        let levels = held.iter().map(|para| para.levels.len()).fold(0, usize::saturating_add);
        if levels == 0 {
            return Ok(ListsRound { elements: Vec::new(), round: Vec::new(), lines: Vec::new(), open: Vec::new(), last: None, has_own: false });
        }
        work.charge_steps(levels.saturating_add(held.len()).saturating_add(matched.len()))?;
        let mut elements: Vec<Element<'h>> = Vec::new();
        let mut number = |shell: Option<&'h Arc<RawElement>>| {
            elements.push(Element { shell: shell.map(|shell| &**shell), opened: false });
            Round::File(elements.len().saturating_sub(1))
        };
        let mut round: Vec<Vec<Level>> = Vec::with_capacity(held.len());
        for para in held {
            let mut here: Vec<Level> = Vec::with_capacity(para.levels.len());
            // A level goes on from the paragraph before while every level round it does.
            let mut before = round.last().map_or(&[][..], Vec::as_slice).iter();
            for level in &para.levels {
                let goes_on = before.next().filter(|_| level.list.is_none());
                let list = goes_on.map_or_else(|| number(level.list.as_ref()), |(list, _)| *list);
                let item = goes_on.filter(|_| level.item.is_none()).map_or_else(|| number(level.item.as_ref()), |(_, item)| *item);
                if goes_on != Some(&(list, item)) {
                    before = Default::default();
                }
                here.push((list, item));
            }
            round.push(here);
        }
        Ok(ListsRound { elements, round, lines: lines_of(matched, &rows.collect::<Vec<_>>()), open: Vec::new(), last: None, has_own: false })
    }

    /// The lists of the file that the line `at` of the text stands in, or `None` when its row says the list it is in: it is none of the file's, and beside no line of the file's lists.
    pub(super) fn wanted(&self, at: usize) -> Option<Vec<Level>> {
        let (line, row) = *self.lines.get(at)?;
        let next = match line {
            Line::OfTheFile(para) => return self.round.get(para).cloned(),
            Line::PutIn(next) => next,
            Line::ByItsRow(_) => return None,
        };
        let beside = match &self.last {
            Some((last, stamp)) if *stamp == row => last,
            _ => self.round.get(next?)?,
        };
        let mut wanted = beside.clone();
        let (_, item) = wanted.last_mut()?;
        if !self.is_header(*item) {
            *item = Round::PutIn(at);
        }
        Some(wanted)
    }

    /// The list style that the line `at` stood under in the file, and how deep, when its row says another list now.
    fn left_by(&self, at: usize) -> Option<(&'h str, usize)> {
        let (Line::ByItsRow(para), _) = self.lines.get(at)? else { return None };
        let round = self.round.get(*para)?;
        self.style_of(round).map(|style| (style, round.len()))
    }

    /// The list style of the innermost of the lists `wanted`: its own, else that of a list round it.
    fn style_of(&self, wanted: &[Level]) -> Option<&'h str> {
        wanted.iter().rev().find_map(|(list, _)| self.element(*list).and_then(|element| element.shell).and_then(style_named))
    }

    fn element(&self, round: Round) -> Option<&Element<'h>> {
        if let Round::File(number) = round { self.elements.get(number) } else { None }
    }

    fn is_header(&self, item: Round) -> bool {
        self.element(item).and_then(|element| element.shell).is_some_and(|shell| local_of(&shell.name) == "list-header")
    }

    /// Whether `wanted` is open as `open`: a line put in between two lines of one item is an item of its own that holds what followed it in the old one.
    fn goes_on(&self, open: Round, wanted: Round) -> bool {
        open == wanted || (matches!(open, Round::PutIn(_)) && self.element(wanted).is_some_and(|element| element.opened))
    }

    /// Every list was closed, for what stands beside the paragraphs of the text.
    pub(super) fn closed(&mut self) {
        self.open.clear();
    }

    /// The line `at` is written in the list its own row says, which is none of the file's.
    fn apart(&mut self, at: usize) {
        self.open.clear();
        self.last = self.lines.get(at).map(|(_, row)| (Vec::new(), *row));
    }

    /// Whether each line written that has a bullet stands in a list of the file.
    pub(super) fn hold_the_bullets(&self) -> bool {
        !self.has_own && self.elements.iter().any(|element| element.opened)
    }

    /// How many things the lists hold beside their paragraphs that are in no list written.
    pub(super) fn left_out(&self) -> usize {
        let left = self.elements.iter().filter(|element| !element.opened).filter_map(|element| element.shell);
        left.map(count_beside).fold(0, usize::saturating_add)
    }
}

impl Editor<'_, '_> {
    /// The lists round the line `at` of the text: `of_the_file`, those of the file that it stands in ([`ListsRound::wanted`]), or the one that its row `pp` says. `made_list` is the list that the rows of the
    /// lines before it made, while it goes on.
    pub(super) fn lists_wanted(
        &mut self,
        lists: &mut ListsRound<'_>,
        (at, of_the_file): (usize, Option<Vec<Level>>),
        pp: Option<&Arc<Props>>,
        (page, pfx): (&ScanPage, &Pfx),
        made_list: &mut Option<String>,
    ) -> Result<Vec<Want>, WriteError> {
        let Some(wanted) = of_the_file else {
            lists.apart(at);
            if pp.is_some_and(|row| row.bullet) {
                lists.has_own = true;
                if let Some((style, depth)) = lists.left_by(at) {
                    self.leaves_list_style(style, depth)?;
                }
            }
            return self.levels_for(pp, pfx, made_list);
        };
        *made_list = None;
        self.lists_of_the_file(lists, (at, wanted), (page, pfx))
    }

    /// The row `pp` of a line as its paragraph says it, where the line stands in the lists `of_the_file`, or in a list made from its row ([`Editor::placed_row`]).
    pub(super) fn row_in_lists(
        &mut self,
        lists: &ListsRound<'_>,
        of_the_file: Option<&[Level]>,
        pp: Option<&Arc<Props>>,
    ) -> Result<Option<Arc<Props>>, WriteError> {
        let Some(row) = pp else { return Ok(None) };
        match of_the_file {
            None => self.placed_row(None, row),
            Some(wanted) => match lists.style_of(wanted) {
                Some(style) => {
                    let style = self.list_style_that_leads(style)?;
                    self.placed_row(Some((&style, wanted.len())), row)
                }
                None => Ok(None),
            },
        }
    }

    /// The lists `wanted` of the file round the line `at` of the text ([`ListsRound::wanted`]), as they are written after the line before it.
    fn lists_of_the_file(
        &mut self,
        lists: &mut ListsRound<'_>,
        (at, mut wanted): (usize, Vec<Level>),
        (page, pfx): (&ScanPage, &Pfx),
    ) -> Result<Vec<Want>, WriteError> {
        if wanted.len() > MAX_LIST_LEVELS {
            return refuse(WORDS_LIST_LEVELS);
        }
        if wanted.len() > self.list_limit() {
            return refuse(WORDS_LIST_DEPTH);
        }
        self.work.charge_steps(wanted.len().saturating_mul(2))?;
        let mut out: Vec<Want> = Vec::with_capacity(wanted.len());
        // The levels that are open and go on: none from the first on that does not.
        let mut open = std::mem::take(&mut lists.open).into_iter();
        let mut style: Option<&str> = None;
        for (list, item) in &mut wanted {
            style = lists.element(*list).and_then(|element| element.shell).and_then(style_named).or(style);
            let was = open.next().filter(|(was, _)| was == list).map(|(_, item)| item);
            if let Some(was) = was.filter(|was| lists.goes_on(*was, *item)) {
                *item = was;
                out.push(Want { list: None, item: None });
                continue;
            }
            open = Vec::new().into_iter();
            let opened = match was {
                Some(_) => None,
                None => Some(self.opened(lists, *list, ("list", style), (page, pfx))?),
            };
            out.push(Want { list: opened, item: Some(self.opened(lists, *item, ("list-item", None), (page, pfx))?) });
        }
        lists.open.clone_from(&wanted);
        lists.last = lists.lines.get(at).map(|(_, row)| (wanted, *row));
        Ok(out)
    }

    /// The element `round`, which is about to be opened: the file's own the first time, and after that what goes on of it. `style` is the list style that a list is numbered by.
    fn opened(
        &mut self,
        lists: &mut ListsRound<'_>,
        round: Round,
        (local, style): (&str, Option<&str>),
        (page, pfx): (&ScanPage, &Pfx),
    ) -> Result<ListElement, WriteError> {
        let Round::File(number) = round else { return Ok(ListElement::of(bare(&pfx.text, local))) };
        let Some(element) = lists.elements.get_mut(number) else { return Ok(ListElement::of(bare(&pfx.text, local))) };
        let again = std::mem::replace(&mut element.opened, true);
        let Some(shell) = element.shell else { return Ok(ListElement::of(bare(&pfx.text, local))) };
        if !again {
            return self.list_element(shell, local, page, pfx);
        }
        let numbered = match style {
            Some(style) => {
                let style = self.list_style_that_leads(style)?;
                self.is_numbered(&style)?
            }
            None => false,
        };
        self.work.charge_steps(shell.attrs.len())?;
        self.list_element(&going_on(shell, numbered, &pfx.text), local, page, pfx)
    }
}

/// What each line of a text is, by the paragraphs of the file that the lines still are.
fn lines_of(matched: &[Option<Held<'_>>], rows: &[Stamp]) -> Vec<(Line, Stamp)> {
    let mut next: Option<(usize, Stamp)> = None;
    let mut out: Vec<(Line, Stamp)> = Vec::with_capacity(rows.len());
    for (held, row) in matched.iter().zip(rows).rev() {
        let line = match held {
            Some(held) => {
                next = held.row_holds.then_some((held.at, *row));
                if held.row_holds { Line::OfTheFile(held.at) } else { Line::ByItsRow(held.at) }
            }
            None => Line::PutIn(next.filter(|(_, stamp)| stamp == row).map(|(at, _)| at)),
        };
        out.push((line, *row));
    }
    out.reverse();
    out
}

/// The list style that a list names.
fn style_named(shell: &RawElement) -> Option<&str> {
    shell.attrs.iter().find(|(name, _)| local_of(name) == "style-name").map(|(_, value)| value)
}

/// The element `shell` as it goes on after a line left it: with no `xml:id` and no start value, which stay with the first, and a list that shows numbers goes on with them
/// (`text:continue-numbering`, ODF 1.4 Part 3 §19.786). What stood in it beside its paragraphs was written with the first.
fn going_on(shell: &RawElement, numbered: bool, text_prefix: &str) -> RawElement {
    let list = local_of(&shell.name) == "list";
    let goes = |name: &str| match local_of(name) {
        "id" => true,
        "start-value" => !list,
        "continue-numbering" | "continue-list" => list,
        _ => false,
    };
    let mut attrs = RawAttrs::from_pairs(shell.attrs.iter().filter(|(name, _)| !goes(name)));
    if list && numbered {
        attrs.push(&format!("{}:continue-numbering", prefix_of(&shell.name, text_prefix)), "true");
    }
    RawElement { name: Arc::clone(&shell.name), attrs, children: Vec::new() }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/model/text_model/lists_round/tests.rs"]
mod tests;
