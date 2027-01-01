//! Whether the text after a sequence diagram's header names a participant: what makes a paste claim it.

use super::keyword::Keyword;
use super::{arrow, statement};
use crate::cursor::Cursor;
use crate::preface::Preface;

/// Whether a statement of `lines` names a participant: a declaration, a note, a menu or a message. A message that lacks its colon names one too, so that the paste is refused in words.
pub(crate) fn names_participant(lines: &mut Preface<'_>) -> bool {
    let mut is_in_description = false;
    while let Ok(Some((line, _))) = lines.next_line() {
        let mut cursor = Cursor::new(line, 0);
        if is_in_description {
            cursor.take_while(|c| c != '}');
            if !cursor.eat("}") {
                continue;
            }
            is_in_description = false;
        }
        loop {
            cursor.take_while(|c| c.is_whitespace() || c == ';');
            if cursor.is_done() || statement::is_comment(cursor) {
                break;
            }
            let word = statement::word(cursor.rest());
            if Keyword::of(word) == Some(Keyword::AccDescr) {
                cursor.take_while(|c| c != '{' && c != ':');
                if cursor.eat("{") {
                    cursor.take_while(|c| c != '}');
                    is_in_description = !cursor.eat("}");
                } else {
                    cursor.take_while(|c| c != '\n');
                }
                continue;
            }
            let text = statement::take(&mut cursor);
            if names_one(word, text) {
                return true;
            }
        }
    }
    false
}

/// Whether the statement `text`, whose first word is `word`, names a participant.
fn names_one(word: &str, text: &str) -> bool {
    match Keyword::of(word) {
        Some(keyword) if keyword.names_participant() => true,
        // A keyword that an arrow follows is an attempted message.
        Some(_) => text.get(word.len()..).is_some_and(|rest| arrow::starting(rest.trim_start().as_bytes()).is_some()),
        None => arrow::find(text.split(':').next().unwrap_or_default()).is_some(),
    }
}
