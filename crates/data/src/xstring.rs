//! The `_xHHHH_` escapes of a spreadsheet's strings (ECMA-376 Part 1, 22.9.2.19): how the workbook writer spells a literal one and how the reader reads them.

use std::borrow::Cow;

use diacraft_container::xml::xml_char;

/// The bytes of one escape: `_x`, four hexadecimal digits and `_`.
const ESCAPE: usize = 7;

/// `text` as it is written: a carriage return as `_x000D_`, as spreadsheet programs ask (\[\] 22.9.2.19), and an underscore that would begin what reads
/// as an escape as `_x005F_`, so that a reader takes the text as it is.
pub(crate) fn escaped(text: &str) -> Cow<'_, str> {
    if !text.contains("_x") && !text.contains('\r') {
        return Cow::Borrowed(text);
    }
    let mut out = String::new();
    let mut from = 0;
    for (at, found) in text.match_indices(['_', '\r']) {
        let spelled = if found == "\r" {
            "_x000D_"
        } else if begins_escape(text.as_bytes(), at) {
            "_x005F_"
        } else {
            continue;
        };
        out.push_str(text.get(from..at).unwrap_or_default());
        out.push_str(spelled);
        from = at + 1;
    }
    out.push_str(text.get(from..).unwrap_or_default());
    Cow::Owned(out)
}

/// `text` as it reads: each escape is the character it names, and two halves of a surrogate pair are one character. An escape of a control character that XML does
/// not allow is one space, so that no code is shown in its place. That of another character that XML does not allow, and a half of a pair alone, stay as written.
pub(crate) fn unescaped(text: &str) -> Cow<'_, str> {
    if !text.contains("_x") {
        return Cow::Borrowed(text);
    }
    let mut out = String::new();
    let mut from = 0;
    let mut at = 0;
    while let Some(found) = text.get(at..).and_then(|rest| rest.find('_')) {
        at += found;
        match character_at(text.as_bytes(), at) {
            Some((character, length)) => {
                out.push_str(text.get(from..at).unwrap_or_default());
                out.push(character);
                at += length;
                from = at;
            }
            None => at += 1,
        }
    }
    out.push_str(text.get(from..).unwrap_or_default());
    Cow::Owned(out)
}

/// The character the escape at byte `at` names, and the bytes it takes.
fn character_at(bytes: &[u8], at: usize) -> Option<(char, usize)> {
    let unit = unit_at(bytes, at)?;
    if (0xD800..0xDC00).contains(&unit) {
        let low = unit_at(bytes, at.checked_add(ESCAPE)?)?;
        let character = char::decode_utf16([unit, low]).next()?.ok()?;
        return Some((character, 2 * ESCAPE));
    }
    let character = char::from_u32(u32::from(unit))?;
    if xml_char(character) {
        return Some((character, ESCAPE));
    }
    character.is_control().then_some((' ', ESCAPE))
}

/// Whether the underscore at byte `at` would read as the start of an escape once written: `x`, four hexadecimal digits and an underscore follow, or a carriage
/// return, which is written with an underscore first.
fn begins_escape(bytes: &[u8], at: usize) -> bool {
    let Some([b'_', b'x', digits @ .., end]) = at.checked_add(ESCAPE).and_then(|past| bytes.get(at..past)) else { return false };
    matches!(end, b'_' | b'\r') && digits.iter().all(u8::is_ascii_hexdigit)
}

/// The code unit of the escape that begins at byte `at`, if one does.
fn unit_at(bytes: &[u8], at: usize) -> Option<u16> {
    let sequence = bytes.get(at..at.checked_add(ESCAPE)?)?;
    let [b'_', b'x', digits @ .., b'_'] = sequence else { return None };
    digits.iter().try_fold(0_u16, |unit, &digit| {
        let value = char::from(digit).to_digit(16)?;
        unit.checked_mul(16)?.checked_add(u16::try_from(value).ok()?)
    })
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/data/src/xstring/tests.rs"]
mod tests;
