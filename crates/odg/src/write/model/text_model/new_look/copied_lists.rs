//! The lists of a text that a save into a file writes again: one that an undo brought back after a save took its shape out of the file, or a copy of one. **A list style says more
//! than cells do** (the color of a mark, a picture for one, how a number is written), so the lines of such a text stand in the lists they were read in, which name the list styles that the file said.
//!
//! A line whose row says another list by now is in the list that its row says, as in a drawing written from the model; what the file's list style said besides is counted for the note of the save.

mod same_list;

use std::borrow::Cow;
use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{OdfListLevel, OdfText, RawAttrs, RawElement, RawNode};

use super::super::{Held, local_of, prefix_of};
use crate::write::WriteError;
use crate::write::elements::frame::Editor;
use crate::write::elements::shapes::MOST_KEPT_PER_SHAPE;
use crate::write::model::bounded_element;
use crate::write::model::runs_model::{ModelRows, ModelText};

/// The kind of a list style, as the attributes that name one tell it.
const LIST_STYLE: &str = "list-style";

/// The attributes that name one element of a file.
const IDS: [&str; 3] = ["xml:id", "draw:id", "text:id"];

/// What a level of a list style says that the row of a line says too, by the local names of its elements and attributes.
const SAID_BY_ROWS: [(&str, &[&str]); 4] = [
    ("list-level-style-bullet", &["level", "bullet-char"]),
    ("list-level-properties", &["list-level-position-and-space-mode", "space-before", "min-label-width", "min-label-distance"]),
    ("list-level-label-alignment", &["label-followed-by", "list-tab-stop-position", "margin-left", "text-indent"]),
    (
        "text-properties",
        &["font-name", "font-family", "font-family-generic", "font-pitch", "font-charset", "font-size", "font-size-asian", "font-size-complex"],
    ),
];

impl Editor<'_, '_> {
    /// Puts the lists of `held` round the paragraphs of `copy`, the same text as it is written again, without the names of their elements: where a list of it names a list style that the file or the
    /// drawing has. (The lines of any other text say their look themselves.) Gives how many lists the text has otherwise than the file had them: those that the file has no room for, and those that
    /// went on with the numbers of a list of another shape.
    pub(super) fn copy_lists(&mut self, held: &OdfText, copy: &mut OdfText) -> Result<usize, WriteError> {
        let levels = held.paragraphs.iter().map(|para| para.levels.len()).fold(0, usize::saturating_add);
        if levels == 0 {
            return Ok(0);
        }
        self.work.charge_steps(levels.saturating_add(held.paragraphs.len()))?;
        let lists = || held.paragraphs.iter().flat_map(|para| &para.levels).filter_map(|level| level.list.as_deref());
        let mut leads = false;
        for name in lists().filter_map(style_named) {
            leads = leads || self.common_list_style(name)?.is_some() || self.keeps_whole(LIST_STYLE, name)?;
        }
        if !leads {
            return Ok(0);
        }
        let shells = || held.paragraphs.iter().flat_map(|para| &para.levels).flat_map(|level| [&level.list, &level.item]).flatten();
        let deepest = held.paragraphs.iter().map(|para| para.levels.len()).max().unwrap_or(0);
        if deepest > self.list_limit() || !shells().all(|shell| bounded_element(shell, MOST_KEPT_PER_SHAPE)) {
            return Ok(lists().count());
        }
        let here: HashSet<&str> = shells().flat_map(|shell| shell.attrs.iter()).filter(|(name, _)| *name == "xml:id").map(|(_, id)| id).collect();
        let mut elsewhere = 0usize;
        for (para, made) in held.paragraphs.iter().zip(&mut copy.paragraphs) {
            made.levels = para.levels.iter().map(|level| copied_level(level, &here, &mut elsewhere)).collect();
        }
        Ok(elsewhere)
    }

    /// The name that the part has for the list style `name` of the file, which is written again where the part has none that says the same. What its levels say is read of it then, for the rows of
    /// the lines that stand in it.
    pub(in crate::write::model::text_model) fn list_style_that_leads<'n>(&mut self, name: &'n str) -> Result<Cow<'n, str>, WriteError> {
        let led = self.name_that_leads(LIST_STYLE, name)?;
        let leads = led.map_or(Cow::Borrowed(name), |led| Cow::Owned(led.to_string()));
        if let Some(style) = self.kept_list_style(name)? {
            self.note_list_levels(&leads, style)?;
        }
        Ok(leads)
    }

    /// Counts for the note of the save what the level `depth` of the list style `name` of the file says that no row does, for a line that has left it for a list made from its row.
    pub(in crate::write::model::text_model) fn leaves_list_style(&mut self, name: &str, depth: usize) -> Result<(), WriteError> {
        if self.work.model_path {
            return Ok(());
        }
        let Some(style) = self.kept_list_style(name)? else { return Ok(()) };
        if !bounded_element(style, MOST_KEPT_PER_SHAPE) || !self.leaves_list_level(name, depth) {
            return Ok(());
        }
        let levels = elements(style).filter(|level| level_number(level) == depth);
        let left = levels.map(unsaid_by_rows).next().unwrap_or(0);
        self.texts.style_attributes_left = self.texts.style_attributes_left.saturating_add(left);
        Ok(())
    }

    /// `matched`, the paragraph of the file that each line of the text `model` is, as its lists take it: a line stands in the lists it was read in, though its paragraph takes its look from its row, when
    /// the row is the one that `read` was read with or says the same of its list ([`Editor::says_the_same_list`]).
    pub(in crate::write::model::text_model) fn standing_in_lists<'h>(
        &mut self,
        matched: &[Option<Held<'h>>],
        read: &OdfText,
        (model, rows): (&ModelText<'_>, &mut ModelRows<'_>),
    ) -> Result<Vec<Option<Held<'h>>>, WriteError> {
        let levels = read.paragraphs.iter().map(|para| para.levels.len()).fold(matched.len(), usize::saturating_add);
        self.work.charge_steps(levels)?;
        let round = lists_round(read);
        let mut standing = Vec::with_capacity(matched.len());
        for (held, line) in matched.iter().zip(&model.paras) {
            let Some(held) = held else {
                standing.push(None);
                continue;
            };
            let is_as_read = read.paragraphs.get(held.at).is_some_and(|para| para.style.stamp == Some(rows.stamp(line.pp)));
            let row_holds = match round.get(held.at) {
                Some((Some(style), depth)) if !is_as_read => {
                    let row = rows.props(line.pp).map(|(row, _)| row);
                    self.says_the_same_list((style, *depth), row.as_deref().and_then(|row| row.list.as_ref()))?
                }
                _ => is_as_read,
            };
            standing.push(Some(Held { para: held.para, as_read: held.as_read, row_holds, at: held.at }));
        }
        Ok(standing)
    }
}

/// The list style of the innermost list round each paragraph of `read`, its own or that of a list round it, and how deep that list is.
fn lists_round(read: &OdfText) -> Vec<(Option<&str>, usize)> {
    // The styles of the lists that are open: a level with no list of its own is in the one round the paragraph before.
    let mut round: Vec<Option<&str>> = Vec::new();
    let mut out = Vec::with_capacity(read.paragraphs.len());
    for para in &read.paragraphs {
        round.truncate(para.levels.len());
        for (at, level) in para.levels.iter().enumerate() {
            if level.list.is_some() || at >= round.len() {
                round.truncate(at);
                let around = round.last().copied().flatten();
                round.push(level.list.as_deref().and_then(style_named).or(around));
            }
        }
        out.push((round.last().copied().flatten(), round.len()));
    }
    out
}

/// The list style that the list `shell` names.
fn style_named(shell: &RawElement) -> Option<&str> {
    shell.attrs.iter().find(|(name, _)| local_of(name) == "style-name").map(|(_, value)| value)
}

fn copied_level(level: &OdfListLevel, here: &HashSet<&str>, elsewhere: &mut usize) -> OdfListLevel {
    let mut copied = |shell: &Option<Arc<RawElement>>| shell.as_deref().map(|shell| Arc::new(unnamed(shell, here, elsewhere)));
    OdfListLevel { list: copied(&level.list), item: copied(&level.item) }
}

/// `el` and what is in it without the names of the elements. A list that goes on with the numbers of a list named in `here`, the names of this text, goes on with those of the list before it. One that goes on
/// with the numbers of a list `elsewhere`, which is counted, starts anew.
fn unnamed(el: &RawElement, here: &HashSet<&str>, elsewhere: &mut usize) -> RawElement {
    let mut attrs = RawAttrs::new();
    let continues = el.attrs.iter().find(|(name, _)| local_of(name) == "continue-list").map(|(name, list)| (name, here.contains(list)));
    if let Some((name, true)) = continues {
        attrs.push(&format!("{}:continue-numbering", prefix_of(name, "text")), "true");
    }
    *elsewhere = elsewhere.saturating_add(usize::from(continues.is_some_and(|(_, is_here)| !is_here)));
    let stays = |name: &str| !IDS.contains(&name) && (continues.is_none() || !matches!(local_of(name), "continue-list" | "continue-numbering"));
    for (name, value) in el.attrs.iter().filter(|(name, _)| stays(name)) {
        attrs.push(name, value);
    }
    let mut child = |node: &RawNode| if let RawNode::Element(el) = node { RawNode::Element(unnamed(el, here, elsewhere)) } else { node.clone() };
    let children = el.children.iter().map(&mut child).collect();
    RawElement { name: Arc::clone(&el.name), attrs, children }
}

/// The number of the level of a list style that `level` is.
fn level_number(level: &RawElement) -> usize {
    let stated = level.attrs.iter().find(|(name, _)| local_of(name) == "level");
    stated.and_then(|(_, number)| number.trim().parse().ok()).unwrap_or(1)
}

/// How many attributes of the level `el` of a list style, and of what is in it, no row says.
fn unsaid_by_rows(el: &RawElement) -> usize {
    let said = SAID_BY_ROWS.iter().find(|(name, _)| *name == local_of(&el.name)).map_or(&[][..], |(_, said)| said);
    let own = el.attrs.iter().filter(|(name, _)| !name.starts_with("xmlns") && !said.contains(&local_of(name))).count();
    elements(el).map(unsaid_by_rows).fold(own, usize::saturating_add)
}

fn elements(el: &RawElement) -> impl Iterator<Item = &RawElement> {
    el.children.iter().filter_map(|child| if let RawNode::Element(el) = child { Some(el) } else { None })
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/model/text_model/new_look/copied_lists/tests.rs"]
mod tests;
