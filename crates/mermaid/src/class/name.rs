//! The name of a class or a namespace, and the generic type after it.

use crate::cursor::Cursor;
use crate::error::Refusal;
use crate::limits::MAX_ID_CHARS;

/// Takes the name that starts at `cursor`: letters of any script, digits, `_` and `-` in parts that a `.` may join, or any text of one line in backticks, which are not kept. `None` when no
/// name stands there. A `-` or a `.` that a like one follows starts the line of a relation and is in no name.
pub(super) fn read<'a>(cursor: &mut Cursor<'a>) -> Result<Option<&'a str>, Refusal> {
    let at = cursor.at;
    let name = if cursor.eat("`") {
        let inside = cursor.take_while(|c| c != '`' && c != '\n');
        if !cursor.eat("`") {
            return Err(Refusal::syntax(at, "a backtick is not closed"));
        }
        inside
    } else {
        cursor.take(plain_length(cursor.rest()))
    };
    within_length(name, at)?;
    Ok(Some(name).filter(|name| !name.is_empty()))
}

/// Takes the generic type right after a name, without its outer tildes: `~T~`, with any generic types inside it. `None` when no `~` stands there.
pub(super) fn generic<'a>(cursor: &mut Cursor<'a>) -> Result<Option<&'a str>, Refusal> {
    let at = cursor.at;
    let rest = cursor.rest();
    if !rest.starts_with('~') {
        return Ok(None);
    }
    let mut depth = 1_usize;
    let mut chars = rest.char_indices().skip(1).peekable();
    while let Some((place, c)) = chars.next() {
        if c == '\n' {
            break;
        }
        if c != '~' {
            continue;
        }
        // A tilde that a name follows opens a type inside this one. Any other closes one: so does a tilde that the mark `o` of a relation follows.
        let after = rest.get(place.saturating_add(1)..).unwrap_or_default();
        let is_mark = after.starts_with("o--") || after.starts_with("o..");
        let opens = !is_mark && chars.peek().is_some_and(|(_, next)| next.is_alphanumeric() || *next == '_');
        depth = if opens { depth.saturating_add(1) } else { depth.saturating_sub(1) };
        if depth == 0 {
            let inside = rest.get(1..place).unwrap_or_default();
            cursor.take(place.saturating_add(1));
            return Ok(Some(inside).filter(|inside| !inside.is_empty()));
        }
    }
    Err(Refusal::syntax(at, "a ~ is not closed"))
}

/// Refuses `name`, which stands at byte `at`, when it is longer than a name may be. A statement may give one style very often, so the name of a style is one too.
pub(super) fn within_length(name: &str, at: usize) -> Result<(), Refusal> {
    // No character has less than a byte, so most names are not counted.
    if name.len() > MAX_ID_CHARS && name.chars().count() > MAX_ID_CHARS {
        return Err(Refusal::too_large(at, format!("a name in it is longer than {MAX_ID_CHARS} characters")));
    }
    Ok(())
}

/// How many bytes of `text` the name that starts it takes.
fn plain_length(text: &str) -> usize {
    let mut chars = text.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        let is_part = match c {
            '-' | '.' => chars.peek().is_none_or(|(_, next)| *next != c),
            // Letters of any script, their digits and the marks over them.
            _ => c.is_alphanumeric() || c == '_' || matches!(c, '\u{300}'..='\u{36f}'),
        };
        if !is_part {
            return at;
        }
    }
    text.len()
}
