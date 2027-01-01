//! Kani proofs of a text of a client or a file made safe for a sentence ([`shown_chars`]).
//!
//! **Not proved here:** a character that may be any (each form ran past 300 seconds: `docs/proofs.md`, "Out of reach"), a text of more than two, what [`hidden_escaped`] does with a text of JSON, and the words of [`escape`] (`format!` of a number), for which a
//! stand-in gives a text as long as each of them. The unit tests hold them.

use super::*;

macro_rules! a_second_character_is_shown_when_both_fit {
    ($($name:ident: $first:literal),* $(,)?) => {
        $(
            /// [`shown_chars`] of this character and each of five after it (a letter, a sign of three bytes, a line break, a change of direction and a variation selector), for **every** width: both are
            /// shown when both fit, and else the first when it fits, whole, and one `…`. A selector is shown as it is only after the letter and after the sign, and escaped first or after the others.
            #[kani::proof]
            #[kani::stub(escape, escape_as_long)]
            #[kani::unwind(10)]
            fn $name() {
                let most: usize = kani::any();
                a_second_character_is_shown_when_both_fit($first, 'a', most);
                a_second_character_is_shown_when_both_fit($first, '\u{20ac}', most);
                a_second_character_is_shown_when_both_fit($first, '\n', most);
                a_second_character_is_shown_when_both_fit($first, '\u{202e}', most);
                a_second_character_is_shown_when_both_fit($first, '\u{fe0f}', most);
                kani::cover!(most == 0, "no room at all");
                kani::cover!(most == 16, "room for two escapes");
            }
        )*
    };
}

a_second_character_is_shown_when_both_fit! {
    a_character_after_a_letter_is_shown_when_both_fit: 'a',
    a_character_after_a_sign_of_three_bytes_is_shown_when_both_fit: '\u{20ac}',
    a_character_after_a_line_break_is_shown_when_both_fit: '\n',
    a_character_after_a_change_of_direction_is_shown_when_both_fit: '\u{202e}',
    a_character_after_a_variation_selector_is_shown_when_both_fit: '\u{fe0f}',
}

/// No character that an escape is made of is dangerous or a variation selector: the backslash, the letters of `\n`, `\r`, `\t`, `\0` and `\u`, the braces and the digits of a number to the base of sixteen.
#[kani::proof]
fn no_escape_is_made_of_a_dangerous_character() {
    let ch: char = kani::any();
    kani::assume(ch.is_ascii_hexdigit() | matches!(ch, '\\' | 'n' | 'r' | 't' | 'u' | '{' | '}'));
    assert!(!is_dangerous(ch) && !is_selector(ch) && !is_dangerous('…'));
    kani::cover!(ch == '}', "a brace");
}

/// [`is_dangerous`], [`is_selector`], [`takes_selector`] and [`is_escaped`] of **every** character, by their numbers: the control characters (Unicode's general category `Cc`), the separators of lines and
/// of paragraphs (`Zl`, `Zp`), the characters that turn the direction of a text (the property `Bidi_Control`), the interlinear annotation characters and the code points ignored by default
/// (`Default_Ignorable_Code_Point` in <https://www.unicode.org/Public/UCD/latest/ucd/DerivedCoreProperties.txt>) are escaped, but the joiners and the variation selectors (`Variation_Selector` in
/// `PropList.txt`). A selector is escaped exactly where the character before it does not take one, which is: an escaped one, a selector, a joiner or a space.
#[kani::proof]
fn every_character_is_escaped_or_takes_a_selector_as_its_number_says() {
    let ch: char = kani::any();
    let n = u32::from(ch);
    let control = n <= 0x1F || (n >= 0x7F && n <= 0x9F);
    let separator = n == 0x2028 || n == 0x2029;
    let turns = n == 0x061C || n == 0x200E || n == 0x200F || (n >= 0x202A && n <= 0x202E) || (n >= 0x2066 && n <= 0x2069);
    let fillers = n == 0x34F
        || (n >= 0x115F && n <= 0x1160)
        || (n >= 0x17B4 && n <= 0x17B5)
        || n == 0x3164
        || n == 0xFFA0
        || (n >= 0x1BCA0 && n <= 0x1BCA3)
        || (n >= 0x1D173 && n <= 0x1D17A);
    let marks = n == 0xAD
        || n == 0x180E
        || n == 0x200B
        || (n >= 0x2060 && n <= 0x2065)
        || (n >= 0x206A && n <= 0x206F)
        || n == 0xFEFF
        || (n >= 0xFFF0 && n <= 0xFFFB);
    let tags_and_reserved = (n >= 0xE0000 && n <= 0xE00FF) || (n >= 0xE01F0 && n <= 0xE0FFF);
    let hidden = control || separator || turns || fillers || marks || tags_and_reserved;
    let selector = (n >= 0x180B && n <= 0x180D) || n == 0x180F || (n >= 0xFE00 && n <= 0xFE0F) || (n >= 0xE0100 && n <= 0xE01EF);
    let joiner = n == 0x200C || n == 0x200D;
    assert!(is_dangerous(ch) == hidden);
    assert!(is_selector(ch) == selector);
    assert!(takes_selector(ch) == !(hidden || selector || joiner || ch.is_whitespace()));
    assert!(is_escaped(ch, true) == hidden && is_escaped(ch, false) == (hidden || selector));
    kani::cover!(control & (n > 0x7F), "a control character past ASCII");
    kani::cover!(turns & (n == 0x202E), "a change of direction");
    kani::cover!(!is_dangerous(ch) & (n == 0x2030), "a sign beside them");
    kani::cover!(n == 0xE01EF, "the last selector");
    kani::cover!(takes_selector(ch) & (n == 0x1F44D), "an emoji takes a selector");
}

/// Checks [`shown_chars`] of two characters at the width `most`. The first follows nothing, and the second takes a selector's place only after the letter or the sign.
fn a_second_character_is_shown_when_both_fit(first: char, second: char, most: usize) {
    let out = shown_chars([first, second], most);
    let ((one, one_wide), (two, two_wide)) = (piece(first, false), piece(second, matches!(first, 'a' | '\u{20ac}')));
    let (head, tail) = if most < one_wide {
        ("", "…")
    } else if most < one_wide + two_wide {
        (one, "…")
    } else {
        (one, two)
    };
    let bytes = out.as_bytes();
    assert!(bytes.len() == head.len() + tail.len());
    assert!(bytes[..head.len()] == *head.as_bytes() && bytes[head.len()..] == *tail.as_bytes());
}

/// What one of the five characters of the proofs of two is shown as, where `based` says that a selector may stand here, and how many characters that is.
fn piece(ch: char, based: bool) -> (&'static str, usize) {
    match ch {
        'a' => ("a", 1),
        '\u{20ac}' => ("\u{20ac}", 1),
        '\u{fe0f}' if based => ("\u{fe0f}", 1),
        _ => (said_of(ch), said_of(ch).len()),
    }
}

/// A safe text as long as the escape of an escaped character: two characters for the four that have a letter, and else `\u{}` and the digits.
fn said_of(ch: char) -> &'static str {
    match u32::from(ch) {
        0 | 9 | 10 | 13 => "\\n",
        ..=0xf => "\\u{1}",
        ..=0xff => "\\u{1b}",
        ..=0xfff => "\\u{61c}",
        _ => "\\u{200e}",
    }
}

/// In place of [`escape`], which is asked for a dangerous character or a selector and no other.
fn escape_as_long(ch: char) -> String {
    assert!(is_dangerous(ch) || is_selector(ch));
    said_of(ch).to_owned()
}
