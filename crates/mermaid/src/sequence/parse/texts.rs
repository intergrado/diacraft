//! The texts of a diagram, its numbers, titles and menus.

use super::{NO_ID_MARKS, Parser, checked_id, refuse};
use crate::error::Refusal;
use crate::label::Written;
use crate::limits::MAX_NUMBER;
use crate::notes::class;
use crate::sequence::numbers::{self, Refused};
use crate::sequence::statement;

/// The prefixes that ask for wrapping or for none.
const WRAP_PREFIXES: [&str; 2] = ["wrap:", "nowrap:"];

impl<'a> Parser<'a> {
    /// The text `written` shows, of a message, a note, an alias or a block of `owner`.
    pub(super) fn text(&mut self, written: &str, owner: &str) -> String {
        let written = written.trim();
        let written = match without_wrap(written) {
            Some(rest) => {
                self.sequence.notes.add(class::WRAP_IGNORED, "");
                rest.trim_start()
            }
            None => written,
        };
        Written::plain(written).shown(owner, &mut self.sequence.notes)
    }

    /// `autonumber`, `autonumber start [step]` or `autonumber off`.
    pub(super) fn autonumber(&mut self, at: usize) -> Result<(), Refusal> {
        let mut words = statement::take(&mut self.cursor).split_whitespace();
        let number = |word: &str| {
            numbers::hundredths(word).map_err(|refused| match refused {
                Refused::NotANumber => Refusal::syntax(at, "a number of autonumber is digits, with at most two decimals"),
                Refused::TooLarge => Refusal::too_large(at, format!("a number of autonumber is past {MAX_NUMBER}")),
            })
        };
        match (words.next(), words.next(), words.next()) {
            (None, ..) => self.numbers.show(None, None),
            (Some(off), None, _) if off.eq_ignore_ascii_case("off") => self.numbers.hide(),
            (Some(start), step, None) => {
                let start = number(start)?;
                let step = step.map(number).transpose()?;
                self.numbers.show(Some(start), step);
            }
            _ => return refuse(at, "autonumber takes a number to start with and a step, or off"),
        }
        Ok(())
    }

    /// `title text` or `title: text`.
    pub(super) fn heading(&mut self) -> Result<(), Refusal> {
        self.cursor.eat(":");
        let text = statement::take(&mut self.cursor);
        self.sequence.heading = filled(Written::plain(text.trim()).shown("title", &mut self.sequence.notes));
        Ok(())
    }

    /// `accTitle: text`, up to the line end.
    pub(super) fn title(&mut self) -> Result<(), Refusal> {
        if !self.cursor.eat(":") {
            return refuse(self.cursor.at, "a colon is expected after accTitle");
        }
        let text = self.cursor.take_while(|c| c != '\n');
        self.sequence.title = filled(Written::plain(text.trim()).shown("accTitle", &mut self.sequence.notes));
        Ok(())
    }

    /// `accDescr: text` or `accDescr { lines }`.
    pub(super) fn description(&mut self) -> Result<(), Refusal> {
        let at = self.cursor.at;
        let text = if self.cursor.eat(":") {
            self.cursor.take_while(|c| c != '\n')
        } else if self.cursor.eat("{") {
            let text = self.cursor.take_while(|c| c != '}');
            if !self.cursor.eat("}") {
                return refuse(at, "the brace after accDescr is not closed");
            }
            text
        } else {
            return refuse(at, "a colon or a brace is expected after accDescr");
        };
        self.sequence.description = filled(Written::plain(text.trim()).shown("accDescr", &mut self.sequence.notes));
        Ok(())
    }

    /// `link A: ...`, `links A: ...`, `properties A: ...` or `details A: ...`. What it names is read, and nothing of it is kept or opened.
    pub(super) fn menu(&mut self) -> Result<(), Refusal> {
        let at = self.cursor.at;
        let text = statement::take(&mut self.cursor);
        let Some((id, _)) = text.split_once(':') else { return refuse(at, "a colon is expected after the participant of a menu") };
        let id: &'a str = checked_id(id, at, &NO_ID_MARKS, "a participant is expected in a menu")?;
        self.name(id, at)?;
        self.sequence.notes.add(class::CLICK_IGNORED, id);
        Ok(())
    }
}

/// `text` without the `wrap:` or `nowrap:` it starts with. `None` when it starts with neither.
fn without_wrap(text: &str) -> Option<&str> {
    let prefix = WRAP_PREFIXES.iter().find(|prefix| text.get(..prefix.len()).is_some_and(|start| start.eq_ignore_ascii_case(prefix)))?;
    text.get(prefix.len()..)
}

/// `text`, unless it is empty.
fn filled(text: String) -> Option<String> {
    Some(text).filter(|text| !text.is_empty())
}
