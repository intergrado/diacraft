//! The lines that name participants: `participant`, `actor`, `create`, `destroy` and `box`.

use std::borrow::Cow;

use super::{NO_ID_MARKS, Open, Opened, Parser, checked_id, refuse};
use crate::error::Refusal;
use crate::label::{Written, take_text};
use crate::limits::{MAX_BLOCKS, MAX_COLOUR_BYTES, MAX_DEPTH};
use crate::metadata;
use crate::notes::class;
use crate::sequence::keyword::Keyword;
use crate::sequence::{Group, statement};

/// The functions that write a colour of a box.
const COLOUR_FUNCTIONS: [&str; 4] = ["rgb(", "rgba(", "hsl(", "hsla("];

/// What a declaration says beside the id: the type and the label.
#[derive(Default)]
struct Declared<'a> {
    kind: Option<Cow<'a, str>>,
    label: Option<Cow<'a, str>>,
}

impl<'a> Parser<'a> {
    /// `participant A` or `actor A`, with `@{ ... }`, `as Label` or both. `created_at` is the byte of the `create` that makes it.
    pub(super) fn declaration(&mut self, is_actor_word: bool, created_at: Option<usize>) -> Result<(), Refusal> {
        let at = self.cursor.at;
        let id = self.declared_id()?;
        let declared = self.declared()?;
        let is_known = self.places.contains_key(id);
        if let Some(created_at) = created_at
            && is_known
        {
            return refuse(created_at, "the participant that create makes must be new");
        }
        let place = self.name(id, at)?;
        self.describe(place, id, &declared, is_known, is_actor_word);
        self.put_in_box(place, at)?;
        if let Some(created_at) = created_at {
            self.created.push((place, created_at));
        }
        Ok(())
    }

    /// Gives the participant at `place` the label and the kind of a declaration. A later declaration changes them only when it gives a label.
    fn describe(&mut self, place: usize, id: &str, declared: &Declared<'a>, is_known: bool, is_actor_word: bool) {
        let label = declared.label.as_deref().map(|label| self.text(label, id)).filter(|label| !label.is_empty());
        let kind = declared.kind.as_deref();
        if let Some(kind) = kind.filter(|kind| !matches!(*kind, "participant" | "actor")) {
            self.sequence.notes.add(class::PARTICIPANT_TYPE_IGNORED, kind);
        }
        let is_actor = kind.map_or(is_actor_word, |kind| kind == "actor");
        let Some(participant) = self.sequence.participants.get_mut(place) else { return };
        match label {
            Some(label) => (participant.label, participant.is_actor) = (label, is_actor),
            None if !is_known => participant.is_actor = is_actor,
            None => {}
        }
    }

    /// Puts the participant at `place` into the box that is open.
    fn put_in_box(&mut self, place: usize, at: usize) -> Result<(), Refusal> {
        let Some(Open { kind: Opened::Box { group }, .. }) = self.open.last() else { return Ok(()) };
        let group = *group;
        let Some(participant) = self.sequence.participants.get_mut(place) else { return Ok(()) };
        if participant.group.is_some_and(|other| other != group) {
            return refuse(at, "a participant is in one box at most");
        }
        participant.group = Some(group);
        Ok(())
    }

    /// The id of a declaration: the text up to `@{`, ` as `, a `:`, a comma or the end of the statement.
    fn declared_id(&mut self) -> Result<&'a str, Refusal> {
        let at = self.cursor.at;
        let text = take_text(&mut self.cursor, |c| matches!(c, '\n' | ';' | '#' | ':' | ',' | '@'));
        let id = match alias_word(text) {
            // The label starts at the word `as`, so what follows the id is read from there.
            Some(word) => {
                self.cursor.at = at.saturating_add(word);
                text.get(..word).unwrap_or_default()
            }
            None => text,
        };
        checked_id(id, at, &NO_ID_MARKS, "a participant is expected")
    }

    /// What follows the id: `@{ ... }`, then `as Label`, each or both or neither.
    fn declared(&mut self) -> Result<Declared<'a>, Refusal> {
        let mut declared = Declared::default();
        self.cursor.skip_blanks();
        if self.cursor.eat("@{") {
            for (key, value) in metadata::read(&mut self.cursor)? {
                match key {
                    "type" => declared.kind = Some(value),
                    "alias" => declared.label = Some(value),
                    _ => self.sequence.notes.add(class::METADATA_IGNORED, key),
                }
            }
            self.cursor.skip_blanks();
        }
        if let Some(after) = strip_word(self.cursor.rest(), "as") {
            self.cursor.take(self.cursor.rest().len().saturating_sub(after.len()));
            self.cursor.skip_blanks();
            declared.label = Some(Cow::Borrowed(statement::take(&mut self.cursor).trim()));
        }
        Ok(declared)
    }

    /// `create participant A` or `create actor A`.
    pub(super) fn create(&mut self, at: usize) -> Result<(), Refusal> {
        let word = statement::word(self.cursor.rest());
        let keyword = Keyword::of(word).filter(|keyword| matches!(keyword, Keyword::Participant | Keyword::Actor));
        let Some(keyword) = keyword else { return refuse(at, "participant or actor is expected after create") };
        self.cursor.take(word.len());
        self.cursor.skip_blanks();
        self.declaration(keyword == Keyword::Actor, Some(at))
    }

    /// `destroy A`, which names no participant of its own.
    pub(super) fn destroy(&mut self, at: usize) -> Result<(), Refusal> {
        let id = checked_id(statement::take(&mut self.cursor), at, &NO_ID_MARKS, "a participant is expected after destroy")?;
        self.destroyed.push((id, at));
        Ok(())
    }

    /// `box [colour] [title]`.
    pub(super) fn box_of(&mut self, at: usize) -> Result<(), Refusal> {
        self.may_open(at)?;
        let (colour, title) = box_header(statement::take(&mut self.cursor).trim());
        let colour = colour.and_then(|colour| self.colour(colour));
        let label = Written::plain(title).shown("box", &mut self.sequence.notes);
        let group = self.sequence.groups.len();
        self.sequence.groups.push(Group { label, colour });
        self.open.push(Open { at, kind: Opened::Box { group } });
        Ok(())
    }

    /// Counts one more block, box or highlight, and refuses it past the most there are and past the deepest they nest.
    pub(super) fn may_open(&mut self, at: usize) -> Result<(), Refusal> {
        if self.counts.blocks >= MAX_BLOCKS {
            return Err(Refusal::too_large(at, format!("it has more than {MAX_BLOCKS} blocks, boxes and highlights")));
        }
        if self.open.len() >= MAX_DEPTH {
            return Err(Refusal::too_large(at, format!("its blocks are nested deeper than {MAX_DEPTH} levels")));
        }
        self.counts.blocks = self.counts.blocks.saturating_add(1);
        Ok(())
    }

    /// `colour` as it is kept: `None`, and counted, when it is longer than any colour.
    pub(super) fn colour(&mut self, colour: &str) -> Option<String> {
        if colour.len() > MAX_COLOUR_BYTES {
            self.sequence.notes.add(class::COLOUR_UNKNOWN, colour);
            return None;
        }
        Some(colour.to_owned())
    }
}

/// The byte of the word `as` that starts a label in `text`: after a blank, with a blank or nothing after it.
fn alias_word(text: &str) -> Option<usize> {
    text.char_indices()
        .filter(|(_, c)| c.is_whitespace())
        .map(|(at, c)| at.saturating_add(c.len_utf8()))
        .find(|at| text.get(*at..).is_some_and(|rest| strip_word(rest, "as").is_some()))
}

/// What follows `word` at the start of `text`, in any letter case, when a blank or nothing follows it.
fn strip_word<'a>(text: &'a str, word: &str) -> Option<&'a str> {
    let start = text.get(..word.len()).filter(|start| start.eq_ignore_ascii_case(word))?;
    let after = text.get(start.len()..)?;
    after.chars().next().is_none_or(char::is_whitespace).then_some(after)
}

/// The colour and the title of what follows `box`. `transparent` is no colour, and keeps a title that is a colour's name.
fn box_header(text: &str) -> (Option<&str>, &str) {
    let is_function = COLOUR_FUNCTIONS.iter().any(|function| text.get(..function.len()).is_some_and(|start| start.eq_ignore_ascii_case(function)));
    if is_function {
        let Some(end) = text.find(')').map(|end| end.saturating_add(1)) else { return (None, text) };
        return (text.get(..end), text.get(end..).unwrap_or_default().trim());
    }
    let (first, rest) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
    if first.eq_ignore_ascii_case("transparent") {
        (None, rest.trim())
    } else if diacraft_color::css_named(first).is_some() {
        (Some(first), rest.trim())
    } else {
        (None, text)
    }
}
