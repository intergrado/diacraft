//! The statements of a sequence diagram: each is told by its first word, and whatever starts with another word is a message.
//!
//! Every character is taken once, but for the first words, which are looked at again. Blocks are a list and not calls, so nothing recurses.

mod blocks;
mod declarations;
mod events;
mod finish;
mod messages;
mod texts;

use std::collections::HashMap;

use super::keyword::Keyword;
use super::numbers::Numbers;
use super::{Block, Participant, Sequence, Step, arrow, statement};
use crate::cursor::Cursor;
use crate::error::Refusal;
use crate::label::Written;
use crate::limits::{MAX_ID_CHARS, MAX_PARTICIPANTS, MAX_STATEMENTS};

/// What is said of a box that holds anything but participant lines.
const BOX_HOLDS: &str = "a box holds participant lines only: participant, actor or end is expected";

/// What is said of a word of the syntax that starts a message.
const KEYWORD_IS_NO_ID: &str = "a word of the syntax cannot start a message: give the participant another id, and this word as its label with as";

/// The characters no id of a participant holds.
const NO_ID_MARKS: [char; 6] = ['<', '>', ':', ',', ';', '@'];

/// The characters no id in a message holds: those, and these beside them.
const NO_MESSAGE_ID_MARKS: [char; 15] = ['<', '>', ':', ',', ';', '@', '/', '\\', '+', '(', ')', '[', ']', '{', '}'];

pub(crate) struct Parser<'a> {
    cursor: Cursor<'a>,
    /// Everything but the steps.
    sequence: Sequence,
    /// The place of each participant.
    places: HashMap<&'a str, usize>,
    /// How many bars are open on the lifeline of each id.
    bars: HashMap<&'a str, usize>,
    steps: Vec<Drafted<'a>>,
    open: Vec<Open>,
    numbers: Numbers,
    /// The participants that `create` made whose message has not come, with the byte of each statement.
    created: Vec<(usize, usize)>,
    /// The ids that `destroy` named whose message has not come, with the byte of each statement.
    destroyed: Vec<(&'a str, usize)>,
    counts: Counts,
}

/// A step before the activations are told whose they are.
enum Drafted<'a> {
    Step(Step),
    Bar { id: &'a str, is_start: bool },
}

/// A block, highlight or box whose `end` has not come: the byte it was opened at.
struct Open {
    at: usize,
    kind: Opened,
}

#[derive(Clone, Copy)]
enum Opened {
    /// A block, with the place of its opening step.
    Block {
        step: usize,
        block: Block,
    },
    Highlight,
    /// A box, with its place in the groups.
    Box {
        group: usize,
    },
}

/// How many of each thing that has a most were read.
#[derive(Default)]
struct Counts {
    messages: usize,
    notes: usize,
    blocks: usize,
    sections: usize,
    activations: usize,
}

impl<'a> Parser<'a> {
    /// A parser of the statements of `text` from byte `at` on.
    pub(crate) fn new(text: &'a str, at: usize) -> Parser<'a> {
        Parser {
            cursor: Cursor::new(text, at),
            sequence: Sequence::default(),
            places: HashMap::new(),
            bars: HashMap::new(),
            steps: Vec::new(),
            open: Vec::new(),
            numbers: Numbers::default(),
            created: Vec::new(),
            destroyed: Vec::new(),
            counts: Counts::default(),
        }
    }

    /// Reads every statement.
    pub(crate) fn read(mut self) -> Result<Sequence, Refusal> {
        for _ in 0..=MAX_STATEMENTS {
            self.pass_to_statement();
            if self.cursor.is_done() {
                return self.finish();
            }
            self.statement()?;
            self.cursor.skip_blanks();
            if !(self.cursor.is_at_end() || statement::is_comment(self.cursor)) {
                return refuse(self.cursor.at, "the end of the statement is expected: a line end or a ;");
            }
        }
        Err(Refusal::too_large(self.cursor.at, format!("it has more than {MAX_STATEMENTS} statements")))
    }

    /// Passes blanks, line ends, `;` and comments.
    fn pass_to_statement(&mut self) {
        loop {
            self.cursor.take_while(|c| c.is_whitespace() || c == ';');
            if !statement::is_comment(self.cursor) {
                return;
            }
            self.cursor.take_while(|c| c != '\n');
        }
    }

    fn statement(&mut self) -> Result<(), Refusal> {
        let at = self.cursor.at;
        let rest = self.cursor.rest();
        let word = statement::word(rest);
        let after = rest.get(word.len()..).unwrap_or_default();
        let is_followed_by_arrow = arrow::starting(after.trim_start().as_bytes()).is_some();
        // A menu's word that no blank follows, or that an arrow follows, is the id of a message.
        let keyword =
            Keyword::of(word).filter(|keyword| *keyword != Keyword::Menu || (after.starts_with(char::is_whitespace) && !is_followed_by_arrow));
        let is_participant_line = matches!(keyword, Some(Keyword::Participant | Keyword::Actor | Keyword::Create | Keyword::End));
        if !is_participant_line && matches!(self.open.last(), Some(Open { kind: Opened::Box { .. }, .. })) {
            return refuse(at, BOX_HOLDS);
        }
        let Some(keyword) = keyword else { return self.message() };
        if is_followed_by_arrow && !keyword.takes_text() {
            return refuse(at, KEYWORD_IS_NO_ID);
        }
        self.cursor.take(word.len());
        self.cursor.skip_blanks();
        self.keyword(keyword, at)
    }

    /// The statement of `keyword`, which is taken with the blanks after it and started at byte `at`.
    fn keyword(&mut self, keyword: Keyword, at: usize) -> Result<(), Refusal> {
        match keyword {
            Keyword::Participant => self.declaration(false, None),
            Keyword::Actor => self.declaration(true, None),
            Keyword::Create => self.create(at),
            Keyword::Destroy => self.destroy(at),
            Keyword::Box => self.box_of(at),
            Keyword::Activate => self.activate(at),
            Keyword::Deactivate => self.deactivate(at),
            Keyword::Note => self.note(at),
            Keyword::Loop => self.block(Block::Loop, at),
            Keyword::Optional => self.block(Block::Optional, at),
            Keyword::Alternative => self.block(Block::Alternative, at),
            Keyword::Parallel => self.block(Block::Parallel, at),
            Keyword::Critical => self.block(Block::Critical, at),
            Keyword::Break => self.block(Block::Break, at),
            Keyword::Else => self.section(Block::Alternative, at, "else stands only in an alt block"),
            Keyword::And => self.section(Block::Parallel, at, "and stands only in a par block"),
            Keyword::Option => self.section(Block::Critical, at, "option stands only in a critical block"),
            Keyword::Rect => self.highlight(at),
            Keyword::End => self.end(at),
            Keyword::Autonumber => self.autonumber(at),
            Keyword::Title => self.heading(),
            Keyword::AccTitle => self.title(),
            Keyword::AccDescr => self.description(),
            Keyword::Menu => self.menu(),
        }
    }

    /// The place of the participant `id`, which is named now when it was not before.
    fn name(&mut self, id: &'a str, at: usize) -> Result<usize, Refusal> {
        if let Some(place) = self.places.get(id) {
            return Ok(*place);
        }
        let place = self.sequence.participants.len();
        if place >= MAX_PARTICIPANTS {
            return Err(Refusal::too_large(at, format!("it has more than {MAX_PARTICIPANTS} participants")));
        }
        let label = Written::plain(id).shown(id, &mut self.sequence.notes);
        let participant = Participant { id: id.to_owned(), label, is_actor: false, group: None, created_by: None, destroyed_by: None };
        self.sequence.participants.push(participant);
        self.places.insert(id, place);
        Ok(place)
    }
}

fn refuse<T>(at: usize, words: &str) -> Result<T, Refusal> {
    Err(Refusal::syntax(at, words))
}

/// `id`, which stands at byte `at`, when it is one: not empty, not too long and with none of `marks`. `wanted` is what is said where none stands.
fn checked_id<'a>(id: &'a str, at: usize, marks: &[char], wanted: &str) -> Result<&'a str, Refusal> {
    let id = id.trim();
    if id.is_empty() {
        return refuse(at, wanted);
    }
    // No character has less than a byte, so most ids are not counted.
    if id.len() > MAX_ID_CHARS && id.chars().count() > MAX_ID_CHARS {
        return Err(Refusal::too_large(at, format!("an id in it is longer than {MAX_ID_CHARS} characters")));
    }
    if id.contains(marks) {
        return refuse(at, "an id holds no <, >, :, a comma, ; or @, and in a message no /, \\, + or bracket");
    }
    Ok(id)
}
