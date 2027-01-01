//! A message: a participant, an arrow, a participant, a colon and a text.

use super::{Drafted, NO_MESSAGE_ID_MARKS, Parser, checked_id, refuse};
use crate::error::Refusal;
use crate::limits::{MAX_MESSAGES, MAX_NUMBER};
use crate::notes::class;
use crate::sequence::arrow::{self, Arrow};
use crate::sequence::numbers;
use crate::sequence::{Message, Step, statement};

/// The parts of a message as they are written.
struct Parts<'a> {
    from: &'a str,
    to: &'a str,
    arrow: &'static Arrow,
    /// The `+` or `-` right after the arrow.
    sign: Option<char>,
    /// Whether a `()` stands before or after the arrow.
    is_central: bool,
    text: &'a str,
}

impl<'a> Parser<'a> {
    pub(super) fn message(&mut self) -> Result<(), Refusal> {
        let at = self.cursor.at;
        let parts = parts(statement::take(&mut self.cursor), at)?;
        if self.counts.messages >= MAX_MESSAGES {
            return Err(Refusal::too_large(at, format!("it has more than {MAX_MESSAGES} messages")));
        }
        self.counts.messages = self.counts.messages.saturating_add(1);
        self.lifetimes_allow(&parts)?;
        let from = self.name(parts.from, at)?;
        let to = self.name(parts.to, at)?;
        let (activates, deactivates) = self.sign(&parts, at)?;
        let label = self.message_label(&parts, at)?;
        let (line, begin, end) = (parts.arrow.line, parts.arrow.begin, parts.arrow.end);
        self.lifetimes_end(from, to);
        self.steps.push(Drafted::Step(Step::Message(Message { from, to, line, begin, end, label, activates, deactivates })));
        Ok(())
    }

    /// Refuses a message that is not the one `create` or `destroy` asked for.
    fn lifetimes_allow(&self, parts: &Parts<'a>) -> Result<(), Refusal> {
        let id = |place: usize| self.sequence.participants.get(place).map_or("", |participant| participant.id.as_str());
        if let Some((_, at)) = self.created.iter().find(|(place, _)| id(*place) != parts.to) {
            return refuse(*at, "the message after create must go to the participant that create makes");
        }
        match self.destroyed.iter().find(|(ended, _)| *ended != parts.from && *ended != parts.to) {
            Some((_, at)) => refuse(*at, "the message after destroy must come from the participant that destroy names, or go to it"),
            None => Ok(()),
        }
    }

    /// Marks the message that is pushed next as the one that makes and ends what `create` and `destroy` asked for.
    fn lifetimes_end(&mut self, from: usize, to: usize) {
        let step = self.steps.len();
        for (place, _) in self.created.drain(..) {
            if let Some(participant) = self.sequence.participants.get_mut(place) {
                participant.created_by = Some(step);
            }
        }
        for (ended, _) in self.destroyed.drain(..) {
            let is_ended = |place: &usize| self.sequence.participants.get(*place).is_some_and(|participant| participant.id == ended);
            let place = [from, to].into_iter().find(is_ended);
            if let Some(participant) = place.and_then(|place| self.sequence.participants.get_mut(place)) {
                participant.destroyed_by = Some(step);
            }
        }
    }

    /// What the `+` or `-` of a message does: whether a bar starts on the receiver, and whether the sender's ends.
    fn sign(&mut self, parts: &Parts<'a>, at: usize) -> Result<(bool, bool), Refusal> {
        match parts.sign {
            Some('+') => {
                self.open_bar(parts.to, at)?;
                Ok((true, false))
            }
            Some(_) => {
                self.close_bar(parts.from, at)?;
                Ok((false, true))
            }
            None => Ok((false, false)),
        }
    }

    /// The text of the message with its number, and what of it is not drawn as written counted.
    fn message_label(&mut self, parts: &Parts<'a>, at: usize) -> Result<String, Refusal> {
        let case = format!("{}{}{}", parts.from, parts.arrow.written, parts.to);
        if parts.is_central {
            self.sequence.notes.add(class::ARROW_APPROXIMATED, "()");
        }
        if parts.arrow.is_approximate {
            self.sequence.notes.add(class::ARROW_APPROXIMATED, parts.arrow.written);
        }
        let label = self.text(parts.text, &case);
        match self.numbers.count() {
            Ok(None) => Ok(label),
            Ok(Some(number)) if label.is_empty() => Ok(format!("{}.", numbers::written(number))),
            Ok(Some(number)) => Ok(format!("{}. {label}", numbers::written(number))),
            Err(_) => Err(Refusal::too_large(at, format!("a number of autonumber is past {MAX_NUMBER}"))),
        }
    }
}

/// The parts of the statement `text`, which stands at byte `at`.
fn parts(text: &str, at: usize) -> Result<Parts<'_>, Refusal> {
    let (head, label) = text.split_once(':').map_or((text, None), |(head, label)| (head, Some(label)));
    let Some((found, arrow)) = arrow::find(head) else {
        return refuse(at, "this statement is not one that is known: a message is expected, with an arrow such as ->> after its sender");
    };
    let before = head.get(..found).unwrap_or_default().trim_end();
    let (before, central_before) = before.strip_suffix("()").map_or((before, false), |before| (before, true));
    let (sign, central_after, after) = after_arrow(head.get(found.saturating_add(arrow.written.len())..).unwrap_or_default());
    let from = checked_id(before, at, &NO_MESSAGE_ID_MARKS, "a participant is expected before the arrow")?;
    let to = checked_id(after, at, &NO_MESSAGE_ID_MARKS, "a participant is expected after the arrow")?;
    let Some(label) = label else {
        return refuse(at, "a colon and the text are expected after the receiver of a message");
    };
    Ok(Parts { from, to, arrow, sign, is_central: central_before || central_after, text: label })
}

/// What follows the arrow: a `+` or a `-`, with a `()` before it or after, and the id of the receiver.
fn after_arrow(text: &str) -> (Option<char>, bool, &str) {
    let mut rest = text.trim_start();
    let mut sign = None;
    let mut is_central = false;
    if let Some(after) = rest.strip_prefix("()") {
        (is_central, rest) = (true, after.trim_start());
    }
    if let Some(after) = rest.strip_prefix(['+', '-']) {
        (sign, rest) = (rest.chars().next(), after.trim_start());
    }
    if let Some(after) = rest.strip_prefix("()") {
        (is_central, rest) = (true, after.trim_start());
    }
    (sign, is_central, rest)
}
