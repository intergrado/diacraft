//! The language that a run of Japanese or Chinese letters is in where nobody gave it one.
//!
//! **One order.** It is for a run that holds an ideograph or a kana, and whose `LangID` neither the shape's own row nor its master's holds; a `LangID` of the
//! shape's own or of its master's stays as it is. The first of these that applies:
//! 1. A Japanese, Chinese or Thai that a style gives the run is kept.
//! 2. A kana in the shape's whole text says Japanese (the Asian language of an `.odg` where that is Japanese, else as the drawing says it where the drawing is
//!    in Japanese): Chinese has no kana.
//! 3. A Hangul letter in the shape's whole text says Korean (the Asian language of an `.odg` where that is Korean, else as the drawing says it where the
//!    drawing is in Korean), and a Korean that a style gives is kept.
//! 4. The language that an `.odg` states for Asian letters along the styles of the run.
//! 5. The drawing's language, when that is Japanese, Chinese or Korean.
//! 6. Chinese.

use std::collections::BTreeSet;
use std::sync::OnceLock;

use super::odf_asian::{KeptStyles, ShapeAsian};
use super::{Tag, saved_value_stated, shaping_tag};
use crate::{CellAddr, Resolver, RowKey, SheetRef, TextPart};

/// The language of a run of letters that no Japanese or Chinese drawing names, and that hold no kana.
const CHINESE: &str = "zh-CN";

/// The language of a run of letters that no drawing names, in a text that holds a kana.
const JAPANESE: &str = "ja-JP";

/// The language of a run of letters that no drawing names, in a text that holds a Hangul letter.
const KOREAN: &str = "ko-KR";

/// What the letters of a shape's text say of the language of its runs: the `Character` rows that hold an ideograph or a kana, and whether the text holds a
/// kana or a Hangul letter at all.
#[derive(Clone, Debug, Default)]
pub struct LineLetters {
    rows: BTreeSet<u32>,
    kana: bool,
    hangul: bool,
    /// What the styles of an `.odg` say of the Asian letters of the shape whose text this is, once [`LineLetters::language_to_give`] asked.
    asian: OnceLock<Option<ShapeAsian>>,
}

impl LineLetters {
    /// Reads the parts of a text in one pass, the first `max_chars` characters of it.
    pub fn of(parts: &[TextPart], max_chars: usize) -> LineLetters {
        let mut row = 0;
        let letters = parts
            .iter()
            .filter_map(|part| match part {
                TextPart::Cp(ix) => {
                    row = *ix;
                    None
                }
                TextPart::Chars(text) | TextPart::Fld { text, .. } => Some((row, &**text)),
                _ => None,
            })
            .flat_map(|(row, text)| text.chars().map(move |c| (row, c)));
        let mut found = LineLetters::default();
        let mut last = None;
        for (row, c) in letters.take(max_chars) {
            let kana = is_kana(c);
            found.hangul |= is_hangul(c);
            if (kana || is_ideograph(c)) && (last != Some(row) || kana) {
                found.rows.insert(row);
                found.kana |= kana;
                last = Some(row);
            }
        }
        found
    }

    /// Whether no run of the text holds an ideograph or a kana.
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// Whether the run of `Character` row `row` holds an ideograph or a kana.
    pub fn holds(&self, row: u32) -> bool {
        self.rows.contains(&row)
    }

    /// The `Character` rows whose runs hold an ideograph or a kana, in order.
    pub fn rows(&self) -> impl Iterator<Item = u32> + '_ {
        self.rows.iter().copied()
    }

    /// The language that a writer gives the run of `Character` row `row` of the sheet `at`, whose `LangID` is read by `res`: `None` leaves the run as it is.
    /// The commands that write text, the save as `.vsdx` and the comparison after it ask this one function, each with one `kept` for all its shapes.
    pub fn language_to_give(&self, res: &Resolver<'_>, at: &SheetRef, row: u32, document: &Tag, kept: &KeptStyles) -> Option<String> {
        let addr = CellAddr::in_row("Character", None, RowKey::Ix(row), "LangID");
        let (value, stated) = saved_value_stated(res, at, &addr);
        let styled = value.map(|value| shaping_tag(Some(value), document));
        let styled = styled.as_deref();
        if !self.may_give(row, stated, styled) {
            return None;
        }
        let asian = self.asian.get_or_init(|| ShapeAsian::of(res, at, kept));
        let wanted = self.wanted(asian.as_ref().and_then(|asian| asian.language(row)), document);
        (styled.unwrap_or(document.as_str()) != wanted).then(|| wanted.to_owned())
    }

    /// The language that the run of `Character` row `row` is to have, where it does not read as that already: `None` leaves the run as it is. `stated` says that
    /// the shape or its master holds the row's `LangID`, `styled` is the language that a style gives it (`None` where no cell on the chain holds one, and the
    /// run reads as the drawing's language) and `document` the drawing's.
    pub fn missing_language<'a>(&self, row: u32, stated: bool, styled: Option<&str>, document: &'a Tag) -> Option<&'a str> {
        if !self.may_give(row, stated, styled) {
            return None;
        }
        let wanted = self.wanted(None, document);
        (styled.unwrap_or(document.as_str()) != wanted).then_some(wanted)
    }

    /// Whether the run of `Character` row `row` may be given a language: its letters ask for one, nobody stated one, and no style gives one that is kept.
    fn may_give(&self, row: u32, stated: bool, styled: Option<&str>) -> bool {
        !stated
            && self.rows.contains(&row)
            && !styled.is_some_and(|tag| matches!(primary(tag), "ja" | "zh" | "th") || (!self.kana && primary(tag) == "ko"))
    }

    /// The language that the letters of the text give a run in a drawing whose language is `document`, where no style gives it one.
    pub fn given_to<'a>(&self, document: &'a Tag) -> &'a str {
        self.wanted(None, document)
    }

    /// Steps 2 to 6 of the order above: `asian` is what an `.odg` states for the Asian letters of the run, and `document` the drawing's language.
    fn wanted<'a>(&self, asian: Option<&'a str>, document: &'a Tag) -> &'a str {
        let own = |language: &str| (document.primary() == language).then(|| document.as_str());
        if self.kana {
            return asian.filter(|tag| primary(tag) == "ja").or_else(|| own("ja")).unwrap_or(JAPANESE);
        }
        if self.hangul {
            return asian.filter(|tag| primary(tag) == "ko").or_else(|| own("ko")).unwrap_or(KOREAN);
        }
        asian.or_else(|| ["ja", "zh", "ko"].into_iter().find_map(own)).unwrap_or(CHINESE)
    }

    /// [`LineLetters::missing_language`] as the layout takes it for where the lines end: the name of Japanese, of Chinese or of Korean.
    pub fn line_language(&self, row: u32, stated: bool, styled: Option<&str>, document: &Tag) -> Option<&'static str> {
        self.missing_language(row, stated, styled, document).map(|language| match primary(language) {
            "ja" => JAPANESE,
            "ko" => KOREAN,
            _ => CHINESE,
        })
    }
}

/// The primary subtag of a tag in canonical case.
fn primary(tag: &str) -> &str {
    tag.split('-').next().unwrap_or("")
}

/// Whether `c` is a hiragana or a katakana letter, of full or half width. The middle dot and the double hyphen of their block are marks, not letters.
pub fn is_kana(c: char) -> bool {
    matches!(
        c,
        '\u{3041}'..='\u{3096}'
            | '\u{309D}'..='\u{309F}'
            | '\u{30A1}'..='\u{30FA}'
            | '\u{30FC}'..='\u{30FF}'
            | '\u{31F0}'..='\u{31FF}'
            | '\u{FF66}'..='\u{FF9F}'
            | '\u{1B000}'..='\u{1B16F}'
    )
}

/// Whether `c` is a letter of Hangul, the Korean script: a syllable or a jamo, of full or half width.
pub fn is_hangul(c: char) -> bool {
    matches!(
        c,
        '\u{1100}'..='\u{11FF}'
            | '\u{3130}'..='\u{318F}'
            | '\u{A960}'..='\u{A97F}'
            | '\u{AC00}'..='\u{D7AF}'
            | '\u{D7B0}'..='\u{D7FF}'
            | '\u{FFA0}'..='\u{FFDC}'
    )
}

/// Whether `c` is an ideograph of Chinese and Japanese writing, the iteration mark and the zero of that writing among them. Hangul is none.
pub fn is_ideograph(c: char) -> bool {
    matches!(
        c,
        '\u{3005}' | '\u{3007}' | '\u{3400}'..='\u{4DBF}' | '\u{4E00}'..='\u{9FFF}' | '\u{F900}'..='\u{FAFF}' | '\u{20000}'..='\u{3FFFF}'
    )
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/doc/src/lang/line_letters/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/doc/src/lang/line_letters/kani_proofs.rs"]
mod kani_proofs;
