//! The statements of a class diagram, told by their first word, and what they say of each class.
//!
//! Every character is taken once, but for the first words and the marks, which are looked at again. A namespace and a body are loops and no calls, so nothing recurses. Names are settled at
//! the end: a note or a style may name a class that comes later.

mod asides;
mod classes;
mod finish;
mod namespaces;
mod relations;
mod styles;

use std::collections::HashMap;

use super::{ClassDiagram, Member, Namespace, Relation, name, statement};
use crate::cursor::{Cursor, is_blank};
use crate::error::Refusal;
use crate::header::Direction;
use crate::label::Written;
use crate::limits::{MAX_DIAGRAM_CLASSES, MAX_LABEL_CHARS, MAX_STATEMENTS};
use crate::notes::{Notes, class};
use crate::style::Style;

/// What is said of a statement in a namespace that is no class, note or namespace.
const NAMESPACE_HOLDS: &str = "a namespace holds classes, notes and namespaces only";

/// What is said of a statement that is none of the syntax.
const UNKNOWN: &str =
    "this is no statement of a class diagram: a class, a member, an annotation, a relation, a note, a style or a namespace is expected";

/// What is said where the name of a class should stand.
const CLASS_WANTED: &str = "the name of a class is expected";

/// The words that start a statement other than a relation or a member statement.
const KEYWORDS: [&str; 12] =
    ["class", "namespace", "note", "direction", "style", "classDef", "cssClass", "click", "link", "callback", "accTitle", "accDescr"];

pub(crate) struct Parser<'a> {
    cursor: Cursor<'a>,
    classes: Vec<DraftClass<'a>>,
    /// The place of each class. A lollipop interface is made anew each time and has none.
    places: HashMap<&'a str, usize>,
    relations: Vec<Relation>,
    namespaces: Vec<Namespace>,
    /// The place of each namespace by the one it stands in and its own name.
    namespace_places: HashMap<(Option<usize>, &'a str), usize>,
    /// The namespaces whose `}` has not come, the innermost last.
    open: Vec<OpenNamespace>,
    /// The text of each note, and the class it is for.
    remarks: Vec<(String, Option<&'a str>)>,
    looks: Looks<'a>,
    direction: Direction,
    title: Option<String>,
    description: Option<String>,
    /// The members of all classes.
    members: usize,
    notes: Notes,
}

/// A class while the text is read.
struct DraftClass<'a> {
    name: &'a str,
    /// The generic type the text writes first.
    generic: Option<&'a str>,
    /// The label the text writes last.
    label: Option<Written<'a>>,
    keywords: Vec<String>,
    attributes: Vec<Member>,
    methods: Vec<Member>,
    namespace: Option<usize>,
    is_lollipop: bool,
}

/// A namespace whose `}` has not come.
struct OpenNamespace {
    at: usize,
    place: usize,
    depth: usize,
}

/// What the text says of the looks of classes: the styles it defines, which classes are given them, and the style each class is given on its own.
#[derive(Default)]
struct Looks<'a> {
    defined: Vec<Style>,
    places: HashMap<&'a str, usize>,
    /// The name of a class and the name of a style it is given.
    attachments: Vec<(&'a str, &'a str)>,
    own: Vec<(&'a str, Style)>,
    own_places: HashMap<&'a str, usize>,
}

impl<'a> Parser<'a> {
    /// A parser of the statements of `text` from byte `at` on.
    pub(crate) fn new(text: &'a str, at: usize) -> Parser<'a> {
        Parser {
            cursor: Cursor::new(text, at),
            classes: Vec::new(),
            places: HashMap::new(),
            relations: Vec::new(),
            namespaces: Vec::new(),
            namespace_places: HashMap::new(),
            open: Vec::new(),
            remarks: Vec::new(),
            looks: Looks::default(),
            direction: Direction::default(),
            title: None,
            description: None,
            members: 0,
            notes: Notes::default(),
        }
    }

    /// Reads every statement.
    pub(crate) fn read(mut self) -> Result<ClassDiagram, Refusal> {
        for _ in 0..=MAX_STATEMENTS {
            self.pass_to_statement();
            if self.cursor.is_done() {
                return self.finish();
            }
            self.statement()?;
            if !statement::is_over(&mut self.cursor, !self.open.is_empty()) {
                return refuse(self.cursor.at, "the end of the line is expected after a statement");
            }
        }
        Err(Refusal::too_large(self.cursor.at, format!("it has more than {MAX_STATEMENTS} statements")))
    }

    /// Passes blanks, line ends, `;` and comments.
    fn pass_to_statement(&mut self) {
        loop {
            self.cursor.take_while(|c| c.is_whitespace() || c == ';');
            if !self.cursor.rest().starts_with("%%") {
                return;
            }
            statement::skip_comment(&mut self.cursor);
        }
    }

    fn statement(&mut self) -> Result<(), Refusal> {
        let at = self.cursor.at;
        if self.cursor.eat("}") {
            return self.close_namespace(at);
        }
        if self.cursor.rest().starts_with("<<") {
            self.outside_namespace(at)?;
            return self.annotation_line(at);
        }
        let word = statement::word(self.cursor.rest());
        let after = self.cursor.rest().get(word.len()..).unwrap_or_default();
        if !is_keyword(word, after) || (word == "direction" && !self.direction_follows()) {
            self.outside_namespace(at)?;
            return self.named(at);
        }
        if !matches!(word, "class" | "namespace" | "note") {
            self.outside_namespace(at)?;
        }
        self.cursor.take(word.len());
        self.cursor.skip_blanks();
        self.keyword(word, at)
    }

    /// The statement of the word `word`, which is taken with the blanks after it and started at byte `at`.
    fn keyword(&mut self, word: &str, at: usize) -> Result<(), Refusal> {
        match word {
            "class" => self.class_statement(at),
            "namespace" => self.namespace(at),
            "note" => self.note(at),
            "direction" => {
                self.direction();
                Ok(())
            }
            "style" => self.style(at),
            "classDef" => self.class_def(at),
            "cssClass" => self.css_class(at),
            "click" | "link" | "callback" => self.interaction(at),
            "accTitle" => self.title(at),
            _ => self.description(at),
        }
    }

    /// Refuses a statement at byte `at` that a namespace holds no such.
    fn outside_namespace(&self, at: usize) -> Result<(), Refusal> {
        if self.open.is_empty() { Ok(()) } else { refuse(at, NAMESPACE_HOLDS) }
    }

    /// A statement that starts with the name of a class: a member statement, a relation or the name alone, which does nothing.
    fn named(&mut self, at: usize) -> Result<(), Refusal> {
        let Some(name) = name::read(&mut self.cursor)? else { return refuse(at, UNKNOWN) };
        let generic = name::generic(&mut self.cursor)?;
        self.cursor.skip_blanks();
        if self.cursor.rest().starts_with(":::") {
            return refuse(self.cursor.at, "::: stands after class and the name, as in class A:::name");
        }
        if self.cursor.eat(":") {
            return self.member_statement(name, generic, at);
        }
        if statement::is_over(&mut { self.cursor }, false) {
            return Ok(());
        }
        self.relation(name, generic, at)
    }

    /// The place of the class `name`, which is made now when it was not before. Its first generic type counts.
    fn class_named(&mut self, name: &'a str, generic: Option<&'a str>, at: usize) -> Result<usize, Refusal> {
        if let Some(place) = self.places.get(name).copied() {
            if let Some(class) = self.classes.get_mut(place) {
                class.generic = class.generic.or(generic);
            }
            return Ok(place);
        }
        let place = self.add_class(name, generic, false, at)?;
        self.places.insert(name, place);
        Ok(place)
    }

    /// A new class, or a new interface of a lollipop.
    fn add_class(&mut self, name: &'a str, generic: Option<&'a str>, is_lollipop: bool, at: usize) -> Result<usize, Refusal> {
        let place = self.classes.len();
        if place >= MAX_DIAGRAM_CLASSES {
            return Err(Refusal::too_large(at, format!("it has more than {MAX_DIAGRAM_CLASSES} classes and lollipop interfaces")));
        }
        let class = DraftClass {
            name,
            generic,
            label: None,
            keywords: Vec::new(),
            attributes: Vec::new(),
            methods: Vec::new(),
            namespace: None,
            is_lollipop,
        };
        self.classes.push(class);
        Ok(place)
    }
}

/// Whether `word`, which `after` follows, starts a statement of its own and is not the name of a class: it is followed by a blank, a quote or the end of its line, and by nothing that a member
/// statement or a relation starts with.
fn is_keyword(word: &str, after: &str) -> bool {
    if !KEYWORDS.contains(&word) {
        return false;
    }
    let is_parted = after.chars().next().is_none_or(|c| is_blank(c) || c == '\n' || c == '"');
    if matches!(word, "accTitle" | "accDescr") {
        return is_parted || after.starts_with([':', '{']);
    }
    let next = after.trim_start_matches(is_blank);
    is_parted && !next.starts_with(':') && !relations::starts_relation(next)
}

/// How many labels were cut so far.
fn cuts(notes: &Notes) -> u64 {
    notes.get(class::LABEL_CUT).map_or(0, |noted| noted.count)
}

/// Cuts `text`, which `owner` has, at the most characters a label has. It is counted once: not again where what `text` is made of was counted as cut since `cuts_before`.
fn cut(text: &mut String, cuts_before: u64, owner: &str, notes: &mut Notes) {
    let Some((end, _)) = text.char_indices().nth(MAX_LABEL_CHARS) else { return };
    text.truncate(end);
    if cuts(notes) == cuts_before {
        notes.add(class::LABEL_CUT, owner);
    }
}

fn refuse<T>(at: usize, words: &str) -> Result<T, Refusal> {
    Err(Refusal::syntax(at, words))
}
