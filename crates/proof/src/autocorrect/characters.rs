//! The kinds of characters AutoCorrect tells apart.

use crate::FIELD_SEPARATOR;
use crate::filters::is_east_asian;

/// Whether `c` belongs to a word as its letters do: a letter, an accent typed after one, or a mark that shows nothing inside a word (a soft hyphen, a joiner).
pub(super) fn is_letter(c: char) -> bool {
    c.is_alphabetic() || matches!(c, '\u{300}'..='\u{36f}' | '\u{ad}' | '\u{200c}' | '\u{200d}' | '\u{2060}')
}

/// Whether `c` continues a word or a number: a letter, a digit, an underscore of a program's name, or a field, whose text the caller does not give.
pub(super) fn is_word_char(c: char) -> bool {
    is_letter(c) || c.is_numeric() || c == '_' || c == FIELD_SEPARATOR
}

/// Whether `c` ends a line of the paragraph.
pub(super) fn is_line_break(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{b}' | '\u{c}' | '\u{85}' | '\u{2028}' | '\u{2029}')
}

/// Whether `c` is a hyphen, an en dash or an em dash.
pub(super) fn is_dash(c: char) -> bool {
    matches!(c, '-' | '\u{2010}' | '\u{2011}' | '\u{2013}' | '\u{2014}')
}

/// Whether `c` is a straight or a curly quotation mark or a guillemet.
pub(super) fn is_quote(c: char) -> bool {
    matches!(c, '"' | '\'' | '\u{2018}'..='\u{201f}' | '«' | '»' | '‹' | '›' | '「' | '」' | '『' | '』')
}

/// Whether `c` is a letter of a script whose words the rules of capitals and of AutoFormat leave alone: East Asian, or written from right to left.
pub(super) fn is_east_asian_or_right_to_left(c: char) -> bool {
    is_east_asian(c) || is_right_to_left(c)
}

/// Whether `c` stands in a block that Unicode sets aside for the scripts written from right to left.
fn is_right_to_left(c: char) -> bool {
    matches!(c, '\u{590}'..='\u{8ff}' | '\u{fb1d}'..='\u{fdff}' | '\u{fe70}'..='\u{feff}' | '\u{10800}'..='\u{10fff}' | '\u{1e800}'..='\u{1efff}')
}
