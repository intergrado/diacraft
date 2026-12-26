//! Text from a client, a file or a program, made safe to put in a sentence a person reads.
//!
//! The one rule of the workspace: the engine's `shown` is this function too (this crate is below the engine). A note names a section, a path or a file name that a hostile file
//! chose, and ids, keys and method names come from the control channel and MCP, which are just as hostile: none of that may reach a status bar or a terminal as it is, and what an
//! agent or a program is given holds no character that nobody can see.

use std::collections::VecDeque;

/// The black flag, which the flags written with tag characters start with.
const BLACK_FLAG: char = '\u{1f3f4}';

/// What follows the black flag in the flags of England, Scotland and Wales, the three tag sequences that Unicode's emoji data names: six tag characters each.
const FLAG_TAGS: [&str; 3] = [
    "\u{e0067}\u{e0062}\u{e0065}\u{e006e}\u{e0067}\u{e007f}",
    "\u{e0067}\u{e0062}\u{e0073}\u{e0063}\u{e0074}\u{e007f}",
    "\u{e0067}\u{e0062}\u{e0077}\u{e006c}\u{e0073}\u{e007f}",
];

/// Whether `ch` must not reach a message, a log line, a status bar or a terminal as it is: a control character
/// (a newline, an escape that clears a terminal, NUL, DEL, the C1 range); a line or paragraph separator (U+2028 and
/// U+2029, which are not controls but end a line all the same, so client text could fake one); one that changes the
/// direction text runs in and so can make it read as something else (the Arabic letter mark, the left-to-right and
/// right-to-left marks, the embeddings and overrides, the isolates); an interlinear annotation character; or any other
/// code point that Unicode ignores by default (the property `Default_Ignorable_Code_Point` of Unicode 18), which shows
/// nothing: the soft hyphen, the combining grapheme joiner, the Hangul fillers, the Khmer inherent vowels, the Mongolian
/// vowel separator, the zero width space, the word joiner and the invisible operators, the deprecated format characters,
/// the byte order mark, the shorthand and musical format characters, the tag characters, which can spell out text that
/// nobody sees, and the code points reserved for more of them. The zero width joiner and non-joiner stay: Persian, Indic
/// scripts and joined emoji need them. A variation selector depends on the character before it ([`is_escaped`]).
fn is_dangerous(ch: char) -> bool {
    ch.is_control()
        || matches!(
            ch,
            '\u{ad}'
                | '\u{34f}'
                | '\u{061c}'
                | '\u{115f}'..='\u{1160}'
                | '\u{17b4}'..='\u{17b5}'
                | '\u{180e}'
                | '\u{200b}'
                | '\u{200e}'
                | '\u{200f}'
                | '\u{2028}'..='\u{202e}'
                | '\u{2060}'..='\u{206f}'
                | '\u{3164}'
                | '\u{feff}'
                | '\u{ffa0}'
                | '\u{fff0}'..='\u{fffb}'
                | '\u{1bca0}'..='\u{1bca3}'
                | '\u{1d173}'..='\u{1d17a}'
                | '\u{e0000}'..='\u{e00ff}'
                | '\u{e01f0}'..='\u{e0fff}'
        )
}

/// Whether `ch` is a variation selector (the property `Variation_Selector`: the Mongolian ones U+180B to U+180D and U+180F, U+FE00 to U+FE0F and
/// U+E0100 to U+E01EF): it shows nothing of its own and picks one form of the character before it.
fn is_selector(ch: char) -> bool {
    matches!(ch, '\u{180b}'..='\u{180d}' | '\u{180f}' | '\u{fe00}'..='\u{fe0f}' | '\u{e0100}'..='\u{e01ef}')
}

/// Whether a variation selector may stand directly after `ch`, that is whether `ch` shows something of its own: not a space, a joiner, another
/// selector or a character that is written as an escape.
fn takes_selector(ch: char) -> bool {
    !(ch.is_whitespace() || is_dangerous(ch) || is_selector(ch) || matches!(ch, '\u{200c}' | '\u{200d}'))
}

/// Whether `ch` is written as an escape, where `based` says that a variation selector may stand here. A selector that follows nothing, another
/// selector or a character that shows nothing carries bytes that nobody sees, so it is written out; one selector after a character that shows stays,
/// as emoji and Japanese names need it.
fn is_escaped(ch: char, based: bool) -> bool {
    is_dangerous(ch) || is_selector(ch) && !based
}

/// How `ch` is written when it is not to reach a reader as it is: `\n`, `\r`, `\t`, `\0`, else `\u{1b}` (lower-case hexadecimal).
fn escape(ch: char) -> String {
    match ch {
        '\n' => "\\n".to_owned(),
        '\r' => "\\r".to_owned(),
        '\t' => "\\t".to_owned(),
        '\0' => "\\0".to_owned(),
        other => format!("\\u{{{:x}}}", u32::from(other)),
    }
}

/// `text` for a sentence: characters that must not reach a reader escaped, cut at `most` characters of the escaped text with `…`. A very long text
/// costs only the characters shown.
pub(crate) fn shown(text: &str, most: usize) -> String {
    shown_chars(text.chars(), most)
}

/// The tags that make the black flag just read one of the flags of [`FLAG_TAGS`], taken from `held` (what was read ahead before) and `chars`.
/// Nothing, and what was read stays in `held`, when they make none.
fn flag_tags(held: &mut VecDeque<char>, chars: &mut impl Iterator<Item = char>) -> String {
    held.extend(chars.by_ref().take(6_usize.saturating_sub(held.len())));
    let flag = FLAG_TAGS.iter().any(|tags| held.iter().copied().take(6).eq(tags.chars()));
    if flag { held.drain(..6).collect() } else { String::new() }
}

/// Follows a text of JSON, one character at a time, and says whether a variation selector may stand after `ch` in the value. The quote that opens a
/// string holds nothing before the value's first character, and `\n`, `\t` and `\u001b` stand for characters that show nothing. `slash` says that a
/// `\` opened an escape, `hex` how many digits of a `\u` escape are still to come.
fn takes_selector_in_json(ch: char, slash: &mut bool, hex: &mut u8) -> bool {
    if *hex > 0 {
        *hex = hex.saturating_sub(1);
        return false;
    }
    if std::mem::take(slash) {
        *hex = if ch == 'u' { 4 } else { 0 };
        return !matches!(ch, 'b' | 'f' | 'n' | 'r' | 't' | 'u') && takes_selector(ch);
    }
    *slash = ch == '\\';
    ch != '"' && takes_selector(ch)
}

/// `text`, which a program is given, with every character that must not reach its reader written as JSON's own `\u` escape (a tag character or a
/// selector past U+FFFF as two): a text of JSON reads back as the same value, and what was not to be seen is seen. Characters below U+007F are left
/// as they are (JSON escapes its control characters itself), so the line breaks of a text laid out stay.
pub fn hidden_escaped(text: String) -> String {
    if !text.chars().any(|ch| ch >= '\u{7f}' && (is_dangerous(ch) || is_selector(ch))) {
        return text;
    }
    let mut chars = text.chars();
    let mut held = VecDeque::new();
    let mut out = String::with_capacity(text.len());
    let (mut based, mut slash, mut hex) = (false, false, 0_u8);
    while let Some(ch) = held.pop_front().or_else(|| chars.next()) {
        let hidden = ch >= '\u{7f}' && is_escaped(ch, based);
        based = takes_selector_in_json(ch, &mut slash, &mut hex);
        if hidden {
            for unit in ch.encode_utf16(&mut [0; 2]).iter() {
                out.push_str(&format!("\\u{unit:04x}"));
            }
            continue;
        }
        out.push(ch);
        if ch == BLACK_FLAG {
            let tags = flag_tags(&mut held, &mut chars);
            based &= tags.is_empty();
            out.push_str(&tags);
        }
    }
    out
}

/// The characters of a text written for a sentence: those that must not reach a reader escaped ([`is_escaped`]), every other one as it is, cut at
/// `most` characters of the escaped text with `…` when there was more. An escape, and a flag of tags, is kept whole or dropped whole. No character is
/// asked for after the first one that does not fit, but the tags of a black flag that fits, so a very long text costs only the characters shown.
pub fn shown_chars(chars: impl IntoIterator<Item = char>, most: usize) -> String {
    let mut chars = chars.into_iter();
    let mut held = VecDeque::new();
    let mut out = String::new();
    let mut width = 0_usize;
    let mut based = false;
    while let Some(ch) = held.pop_front().or_else(|| chars.next()) {
        let mut piece = if is_escaped(ch, based) { escape(ch) } else { ch.to_string() };
        based = takes_selector(ch);
        if ch == BLACK_FLAG && width < most {
            let tags = flag_tags(&mut held, &mut chars);
            based &= tags.is_empty();
            piece.push_str(&tags);
        }
        let len = piece.chars().count();
        if width.saturating_add(len) > most {
            out.push('…');
            break;
        }
        out.push_str(&piece);
        width += len;
    }
    out
}

#[cfg(kani)]
#[path = "../../../kani-tests/crates/prefs/src/safe/kani_proofs.rs"]
mod kani_proofs;

#[cfg(test)]
#[path = "../../../unit-tests/crates/prefs/src/safe/tests.rs"]
mod tests;
