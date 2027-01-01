//! What a line of Japanese or Chinese does around ideographs and kana: where it may end between characters, and which may not start or end a line.

/// The marks a line never starts with, and those a line under Japanese never starts with either.
const NO_START: &str = "、。，．」』）】〉》：；！？々｝］〕〗〙〛｡､｣ゝゞヽヾ゛゜〜゠";
const NO_START_JAPANESE: &str = "・％℃･";
/// The marks a line never ends with, and those a line under Japanese never ends with either.
const NO_END: &str = "「『（【〈《￥｛［〔〖〘〚｢";
const NO_END_JAPANESE: &str = "＄";

/// Whether a line may end between `before` and `after`, neither of them a space: between two ideographs or kana, and between one of them and a word of other
/// letters or digits, which stays whole, its brackets and signs with it.
pub(super) fn between(before: char, after: char) -> bool {
    match (is_asian(before), is_asian(after)) {
        (true, true) => true,
        (true, false) => after.is_alphanumeric() || opens(after),
        (false, true) => !opens(before),
        (false, false) => false,
    }
}

/// Whether a line may start with `c`.
pub(super) fn may_start(c: char, japanese: bool) -> bool {
    !(NO_START.contains(c) || (japanese && NO_START_JAPANESE.contains(c)))
}

/// Whether a line may end with `c`.
pub(super) fn may_end(c: char, japanese: bool) -> bool {
    !(NO_END.contains(c) || (japanese && NO_END_JAPANESE.contains(c)))
}

/// Whether `c` is an ideograph, a kana, a full-width or half-width form, or a mark of their punctuation.
pub(super) fn is_asian(c: char) -> bool {
    matches!(
        c,
        '\u{2103}'
            | '\u{2E80}'..='\u{2FDF}'
            | '\u{3000}'..='\u{30FF}'
            | '\u{3100}'..='\u{312F}'
            | '\u{3190}'..='\u{33FF}'
            | '\u{3400}'..='\u{4DBF}'
            | '\u{4E00}'..='\u{9FFF}'
            | '\u{F900}'..='\u{FAFF}'
            | '\u{FE10}'..='\u{FE1F}'
            | '\u{FE30}'..='\u{FE4F}'
            | '\u{FF01}'..='\u{FF9F}'
            | '\u{FFE0}'..='\u{FFE6}'
            | '\u{1B000}'..='\u{1B16F}'
            | '\u{1F200}'..='\u{1F2FF}'
            | '\u{20000}'..='\u{3FFFF}'
    )
}

/// Whether `c` opens a word, a bracket, a quotation mark or a sign that stands before its number: no line ends behind it for an ideograph that follows.
fn opens(c: char) -> bool {
    "([{\"'$\u{2018}\u{201C}\u{00AB}\u{2039}\u{00A3}\u{00A5}\u{20AC}".contains(c)
}
