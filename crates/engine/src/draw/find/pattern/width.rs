//! The two widths of a character, Hiragana and Katakana, and the half-width sound marks, which a search can take as the same.
//! The pairs of widths are those that the Unicode Character Database marks `<wide>` or
//! `<narrow>`.

/// The full-width forms of U+FF61 to U+FF9F, in that order: the punctuation, the Katakana letters and the two sound marks.
const HALF_WIDTH_FORMS: &str =
    "。「」、・ヲァィゥェォャュョッーアイウエオカキクケコサシスセソタチツテトナニヌネノハヒフヘホマミムメモヤユヨラリルレロワン゛゜";

/// The half-width voiced sound mark.
const VOICED_MARK: char = '\u{ff9e}';

/// The half-width semi-voiced sound mark.
const SEMI_VOICED_MARK: char = '\u{ff9f}';

/// The character that `c` is another width of, or `c` when it has one width. A width-folded character folds to itself.
pub(super) fn width(c: char) -> char {
    // The first character of a range of `c`, and the first of what the range folds to.
    let (first, to) = match c {
        '\u{3000}' => return ' ',
        '\u{ff01}'..='\u{ff5e}' => (0xff01, 0x0021),
        '\u{ff5f}'..='\u{ff60}' => (0xff5f, 0x2985),
        '\u{ff61}'..='\u{ff9f}' => return half_width_form(c),
        '\u{ffa0}' => return '\u{3164}',
        '\u{ffa1}'..='\u{ffbe}' => (0xffa1, 0x3131),
        '\u{ffc2}'..='\u{ffc7}' => (0xffc2, 0x314f),
        '\u{ffca}'..='\u{ffcf}' => (0xffca, 0x3155),
        '\u{ffd2}'..='\u{ffd7}' => (0xffd2, 0x315b),
        '\u{ffda}'..='\u{ffdc}' => (0xffda, 0x3161),
        '\u{ffe0}' => return '\u{a2}',
        '\u{ffe1}' => return '\u{a3}',
        '\u{ffe2}' => return '\u{ac}',
        '\u{ffe3}' => return '\u{af}',
        '\u{ffe4}' => return '\u{a6}',
        '\u{ffe5}' => return '\u{a5}',
        '\u{ffe6}' => return '\u{20a9}',
        '\u{ffe8}' => return '\u{2502}',
        '\u{ffe9}'..='\u{ffec}' => (0xffe9, 0x2190),
        '\u{ffed}' => return '\u{25a0}',
        '\u{ffee}' => return '\u{25cb}',
        _ => return c,
    };
    u32::from(c).checked_sub(first).and_then(|n| n.checked_add(to)).and_then(char::from_u32).unwrap_or(c)
}

/// The Katakana letter that the Hiragana `c` is (with its iteration marks), or `c`.
pub(super) fn kana(c: char) -> char {
    match c {
        '\u{3041}'..='\u{3096}' | '\u{309d}'..='\u{309e}' => u32::from(c).checked_add(0x60).and_then(char::from_u32).unwrap_or(c),
        _ => c,
    }
}

/// The full-width letter that the half-width Katakana `letter` and the half-width sound `mark` make together, or `None` when they make none. A letter and
/// its mark are one character.
pub(super) fn voiced(letter: char, mark: char) -> Option<char> {
    // The voiced letter is the full-width letter and one, the semi-voiced one the letter and two.
    let step = match (mark, letter) {
        // KA to TO, and HA to HO.
        (VOICED_MARK, '\u{ff76}'..='\u{ff84}' | '\u{ff8a}'..='\u{ff8e}') => 1,
        // U (VU), WA (VA) and WO (VO) are elsewhere.
        (VOICED_MARK, '\u{ff73}') => return Some('\u{30f4}'),
        (VOICED_MARK, '\u{ff9c}') => return Some('\u{30f7}'),
        (VOICED_MARK, '\u{ff66}') => return Some('\u{30fa}'),
        (SEMI_VOICED_MARK, '\u{ff8a}'..='\u{ff8e}') => 2,
        _ => return None,
    };
    u32::from(width(letter)).checked_add(step).and_then(char::from_u32)
}

/// The full-width form of `c`, one of U+FF61 to U+FF9F.
fn half_width_form(c: char) -> char {
    let at = u32::from(c).checked_sub(0xff61).and_then(|n| usize::try_from(n).ok());
    at.and_then(|n| HALF_WIDTH_FORMS.chars().nth(n)).unwrap_or(c)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/find/pattern/width/tests.rs"]
mod tests;
