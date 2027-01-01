//! The statements that draw no class and no line: notes, the direction, the accessible texts and interactions.

use super::{CLASS_WANTED, Parser, refuse};
use crate::class::{name, statement};
use crate::cursor::is_blank;
use crate::error::Refusal;
use crate::header::Direction;
use crate::label::Written;
use crate::limits::MAX_REMARKS;
use crate::notes::class;

impl Parser<'_> {
    /// Whether `direction` at the cursor is followed by one of the four directions and the end of the statement. `TD` is none of a class diagram.
    pub(super) fn direction_follows(&self) -> bool {
        let mut after = self.cursor;
        after.take("direction".len());
        after.skip_blanks();
        let word = after.take_while(|c| c.is_ascii_alphabetic());
        word != "TD" && Direction::named(word.as_bytes()).is_some() && statement::is_over(&mut after, !self.open.is_empty())
    }

    /// The direction at the cursor, past the keyword. The last one of the text counts.
    pub(super) fn direction(&mut self) {
        let word = self.cursor.take_while(|c| c.is_ascii_alphabetic());
        if let Some(direction) = Direction::named(word.as_bytes()) {
            self.direction = direction;
        }
    }

    /// `note "text"` or `note for Name "text"`, whose keyword started at byte `at`.
    pub(super) fn note(&mut self, at: usize) -> Result<(), Refusal> {
        let is_for = self.cursor.rest().strip_prefix("for").is_some_and(|rest| rest.starts_with(is_blank));
        let mut class = None;
        if is_for {
            self.cursor.take("for".len());
            self.cursor.skip_blanks();
            let Some(name) = name::read(&mut self.cursor)? else { return refuse(self.cursor.at, CLASS_WANTED) };
            name::generic(&mut self.cursor)?;
            self.cursor.skip_blanks();
            class = Some(name);
        }
        if !self.cursor.rest().starts_with('"') {
            return refuse(self.cursor.at, "a text in quotes is expected after note");
        }
        let written = Written::quoted(&mut self.cursor)?.unwrap_or_default();
        if self.remarks.len() >= MAX_REMARKS {
            return Err(Refusal::too_large(at, format!("it has more than {MAX_REMARKS} notes")));
        }
        let text = written.shown("note", &mut self.notes);
        self.remarks.push((text, class));
        Ok(())
    }

    /// `click`, `link` or `callback` and the class it is for. What it would run or open is passed and never looked at.
    pub(super) fn interaction(&mut self, at: usize) -> Result<(), Refusal> {
        let Some(name) = name::read(&mut self.cursor)? else { return refuse(at, CLASS_WANTED) };
        self.notes.add(class::CLICK_IGNORED, name);
        loop {
            self.cursor.take_while(|c| !matches!(c, '\n' | '"' | '%'));
            if self.cursor.rest().starts_with('"') {
                Written::quoted(&mut self.cursor)?;
            } else if self.cursor.rest().starts_with("%%") || !self.cursor.eat("%") {
                return Ok(());
            }
        }
    }

    /// `accTitle: text`.
    pub(super) fn title(&mut self, at: usize) -> Result<(), Refusal> {
        if !self.cursor.eat(":") {
            return refuse(at, "a colon is expected after accTitle");
        }
        let text = statement::rest_of_line(&mut self.cursor, true);
        self.title = self.shown_text(text, "accTitle");
        Ok(())
    }

    /// `accDescr: text` or `accDescr { lines }`.
    pub(super) fn description(&mut self, at: usize) -> Result<(), Refusal> {
        let text = if self.cursor.eat(":") {
            statement::rest_of_line(&mut self.cursor, true)
        } else if self.cursor.eat("{") {
            let text = self.cursor.take_while(|c| c != '}');
            if !self.cursor.eat("}") {
                return refuse(at, "the brace after accDescr is not closed");
            }
            text
        } else {
            return refuse(at, "a colon or a brace is expected after accDescr");
        };
        self.description = self.shown_text(text, "accDescr");
        Ok(())
    }

    fn shown_text(&mut self, text: &str, owner: &str) -> Option<String> {
        Some(Written::plain(text).shown(owner, &mut self.notes)).filter(|shown| !shown.is_empty())
    }
}
