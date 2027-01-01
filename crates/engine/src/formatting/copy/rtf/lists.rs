//! The lists of Rich Text Format: one for each way a bulleted paragraph is marked, with the `\ls` of its paragraphs and the `\listtext` a reader that knows
//! no list table shows before them.

use std::collections::HashMap;

use super::super::rich::Rich;
use super::definition::Definition;
use super::{Out, Tables, character};

/// The lists of a document, and which of them each paragraph is in.
pub(super) struct Lists {
    definitions: Vec<Definition>,
    /// For each paragraph, the place of its list in `definitions`.
    paragraphs: Vec<Option<usize>>,
}

impl Lists {
    /// The lists of `rich`, their faces and colours added to `tables`.
    pub(super) fn of(rich: &Rich, tables: &mut Tables) -> Lists {
        // A text holds a hundred thousand paragraphs: each mark is found by hashing, never by a search of the lists before it.
        let (mut definitions, mut known) = (Vec::new(), HashMap::new());
        let paragraphs = rich
            .paragraphs
            .iter()
            .map(|paragraph| {
                let definition = Definition::of(paragraph.mark.as_ref()?, paragraph, tables);
                Some(*known.entry(definition).or_insert_with_key(|definition| {
                    definitions.push(definition.clone());
                    definitions.len().saturating_sub(1)
                }))
            })
            .collect();
        Lists { definitions, paragraphs }
    }

    /// The list and the number of its `\ls` of the paragraph `n`.
    fn list_of(&self, n: usize) -> Option<(&Definition, usize)> {
        let at = (*self.paragraphs.get(n)?)?;
        self.definitions.get(at).map(|definition| (definition, at.saturating_add(1)))
    }

    /// Writes the list table and the list override table, where there is a list.
    pub(super) fn write(&self, out: &mut Out) -> Option<()> {
        if self.definitions.is_empty() {
            return Some(());
        }
        out.push("{\\*\\listtable")?;
        for (at, definition) in self.definitions.iter().enumerate() {
            definition.write_list(out, at.saturating_add(1))?;
        }
        out.push("}{\\*\\listoverridetable")?;
        for id in 1..=self.definitions.len() {
            out.push(&format!("{{\\listoverride\\listid{id}\\listoverridecount0\\ls{id}}}"))?;
        }
        out.push("}")
    }

    /// Writes DiaCraft's own mark of the list of the paragraph `n`, a destination that no other reader knows: with it a paste reads the bullet back.
    pub(super) fn own_mark(&self, out: &mut Out, rich: &Rich, n: usize) -> Option<()> {
        let Some(mark) = rich.paragraphs.get(n).and_then(|paragraph| paragraph.mark.as_ref()) else { return Some(()) };
        let (bullet, sign) = mark.bullet();
        out.push(&format!("{{\\*\\diacraftmark\\diacraftbullet{bullet}"))?;
        match mark.own_size() {
            Some((points, true)) => out.push(&format!("\\diacraftpoints{points}"))?,
            Some((percent, false)) => out.push(&format!("\\diacraftpercent{percent}"))?,
            None => {}
        }
        if !sign.is_empty() {
            out.push(" ")?;
            sign.chars().try_for_each(|c| character(out, c))?;
        }
        out.push("}")
    }

    /// Writes the mark of the paragraph `n` as text, for a reader that knows no list table.
    pub(super) fn item_mark(&self, out: &mut Out, n: usize) -> Option<()> {
        let Some((definition, _)) = self.list_of(n) else { return Some(()) };
        out.push(&format!("{{\\listtext\\pard\\plain{} ", definition.run_words()))?;
        definition.write_sign(out)?;
        out.push("\\tab}")
    }

    /// Writes the words that put the paragraph `n` in its list.
    pub(super) fn item_words(&self, out: &mut Out, n: usize) -> Option<()> {
        let Some((_, id)) = self.list_of(n) else { return Some(()) };
        out.push(&format!("\\ls{id}\\ilvl0"))
    }
}
