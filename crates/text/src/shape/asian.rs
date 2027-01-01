//! The one face for the Asian letters of a text that no named face draws: found once for each set, weight and slant.
//!
//! The letters are those of the whole text, so runs that differ in colour or underline, and its paragraphs, take one face for a word.

use std::collections::HashMap;

use diacraft_fonts::{AsianLetters, Face, FontSlot, FontStyle, LetterSet, letter_set};

use super::by_hand::has_signs;
use super::{Shaping, asked, cluster_ranges, face_draws, slot_name};
use crate::formats::{Hand, RunStyle, no_name};
use crate::prepare::{Kind, Paragraph};

/// What has been found for the Asian letters of the text.
#[derive(Default)]
pub(super) struct Asian {
    /// The letters that no named face draws, by weight and slant: gathered when the first of them asks.
    letters: Option<HashMap<(bool, bool), AsianLetters>>,
    /// The entry of the face that draws all the letters of a set, or none.
    faces: HashMap<(LetterSet, bool, bool), Option<usize>>,
}

/// The faces the runs name, by name, weight and slant, as far as they have been looked up.
type Named<'r> = HashMap<(&'r str, bool, bool), Face>;

impl<'r> Shaping<'_, 'r> {
    /// The entry of the face that draws every Asian letter of the text that no named face draws, of the set of `chars` and in this weight
    /// and slant. `None` where `chars` hold no letter of a set, or no face has them all, which leaves each to look for itself.
    pub(super) fn common_face(&mut self, chars: &[char], bold: bool, italic: bool) -> Option<usize> {
        let (letter, set) = chars.iter().find_map(|&c| letter_set(c).map(|set| (c, set)))?;
        if let Some(found) = self.asian.faces.get(&(set, bold, italic)) {
            return *found;
        }
        if self.asian.letters.is_none() {
            let gathered = self.unnamed_letters();
            self.asian.letters = Some(gathered);
        }
        let letters = self.asian.letters.as_ref()?.get(&(bold, italic)).map(|l| l.sorted(set)).unwrap_or_default();
        // Where no face has this letter, none has them all. Its own search says so, and is made for the letter anyway: a text of letters
        // that no face has makes no search more, so the layout's searches go to its letters.
        let none_has_one = letters.contains(&letter) && self.covering_face(&[letter], bold, italic, false).is_none();
        let found = if letters.is_empty() || none_has_one { None } else { self.covering_face(&letters, bold, italic, true) };
        self.asian.faces.insert((set, bold, italic), found);
        found
    }

    /// The Asian letters of the text that neither the handwriting face nor a named face draws, by the weight and slant of their runs.
    fn unnamed_letters(&mut self) -> HashMap<(bool, bool), AsianLetters> {
        let mut letters = HashMap::new();
        let mut named = Named::new();
        let text = self.text;
        for para in text.iter().filter(|para| para.cells.iter().any(|cell| letter_set(cell.ch).is_some())) {
            self.unnamed_letters_of(para, &mut named, &mut letters);
        }
        letters
    }

    /// Takes the Asian letters of `para` that no named face draws into `letters`.
    fn unnamed_letters_of(&mut self, para: &Paragraph, named: &mut Named<'r>, letters: &mut HashMap<(bool, bool), AsianLetters>) {
        let line: String = para.cells.iter().map(|cell| cell.ch).collect();
        let mut chars: Vec<char> = Vec::new();
        for range in cluster_ranges(&line, &para.cells, &mut false) {
            let cells = para.cells.get(range).unwrap_or(&[]);
            let Some(first) = cells.first() else { continue };
            chars.clear();
            chars.extend(cells.iter().map(|cell| cell.ch));
            if first.kind != Kind::Text || !chars.iter().any(|c| letter_set(*c).is_some()) {
                continue;
            }
            let Some(style) = self.style(first.run).cloned() else { continue };
            let (slot, probe) = asked(first.kind, &chars);
            if !self.named_draws(&style, slot, probe, named) {
                let of = letters.entry(style.weight(slot)).or_default();
                probe.iter().for_each(|c| of.add(*c));
            }
        }
    }

    /// Does the handwriting face or a face the run names draw `chars`, as the face of a cluster is picked? A name the machine lacks is not
    /// noted here: the cluster that takes its stand-in notes it.
    fn named_draws(&mut self, style: &RunStyle<'r>, slot: FontSlot, chars: &[char], named: &mut Named<'r>) -> bool {
        let (bold, italic) = style.weight(slot);
        if style.hand == Hand::Writes
            && let Some(hand) = &self.hand
            && face_draws(hand, chars, &mut self.build_memo, &mut self.builds_left)
        {
            return true;
        }
        let db = self.db;
        let resolve = |name: &str| db.resolve(name, FontStyle { bold, italic }).face;
        let own = named.entry((style.font, bold, italic)).or_insert_with(|| resolve(style.font)).clone();
        if style.hand == Hand::KeepsSigns && has_signs(&own, chars) {
            return true;
        }
        let of_slot = slot_name(style, slot);
        let of_slot = (!no_name(of_slot)).then(|| named.entry((of_slot, bold, italic)).or_insert_with(|| resolve(of_slot)).clone());
        of_slot.into_iter().chain([own]).any(|face| face_draws(&face, chars, &mut self.build_memo, &mut self.builds_left))
    }
}
