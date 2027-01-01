//! The Asian letters of a text that one face is looked for together, so that a word keeps one typeface.
//!
//! The Hangul letters are one set and the Han letters, the kana and Bopomofo the other, so that a Korean text with some Han keeps its face.

use crate::script::script_of;

/// The most different letters of a set that one search looks for together: a longer set would make a long key of a long text. Letters past
/// it take the face found for the others where that has them.
pub const MAX_SET_LETTERS: usize = 64;

/// The letters of each set, each letter once, the first [`MAX_SET_LETTERS`] in the order they are taken in.
#[derive(Clone, Debug, Default)]
pub struct AsianLetters {
    han: Vec<char>,
    hangul: Vec<char>,
}

/// Which set a letter is looked for with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LetterSet {
    /// Han letters, kana and Bopomofo.
    Han,
    /// Hangul letters.
    Hangul,
}

impl AsianLetters {
    /// Takes `c` into its set, unless it is no letter of a set, the set holds it or the set is full.
    pub fn add(&mut self, c: char) {
        let Some(set) = letter_set(c) else { return };
        let letters = match set {
            LetterSet::Han => &mut self.han,
            LetterSet::Hangul => &mut self.hangul,
        };
        if letters.len() < MAX_SET_LETTERS && !letters.contains(&c) {
            letters.push(c);
        }
    }

    /// The letters of `set` in the order of their code points, as one search asks for them.
    #[must_use]
    pub fn sorted(&self, set: LetterSet) -> Vec<char> {
        let mut letters = match set {
            LetterSet::Han => self.han.clone(),
            LetterSet::Hangul => self.hangul.clone(),
        };
        letters.sort_unstable();
        letters
    }
}

/// The set of `c`, or `None` for a character that reads no `AsianFont` and for Yi, whose faces have no Han letters.
#[must_use]
pub fn letter_set(c: char) -> Option<LetterSet> {
    match &script_of(c)? {
        b"Hani" | b"Hira" | b"Kana" | b"Bopo" => Some(LetterSet::Han),
        b"Hang" => Some(LetterSet::Hangul),
        _ => None,
    }
}
