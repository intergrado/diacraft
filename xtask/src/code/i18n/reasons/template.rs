//! The words of a reason with the places its values stand in, as a row of a catalog writes them.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use crate::code::i18n::source::{Token, is_mark, word};

/// The calls and types an argument ends with that say nothing of what it holds: the name before them is the place's.
const SAYS_NOTHING: &[&str] = &[
    "as",
    "as_deref",
    "as_ref",
    "as_str",
    "clone",
    "cloned",
    "copied",
    "display",
    "f64",
    "from",
    "i64",
    "into",
    "into_owned",
    "iter",
    "self",
    "static",
    "str",
    "to_owned",
    "to_string",
    "to_string_lossy",
    "trim",
    "u32",
    "u64",
    "unwrap_or",
    "unwrap_or_default",
    "usize",
    "String",
];

/// The name of a place whose argument has no word.
const NAMELESS: &str = "value";

/// The words of a reason: what it says in every case, and the places of its values.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Template {
    pub(super) pieces: Vec<Piece>,
}

/// A piece of a [`Template`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Piece {
    Words(String),
    Place(Place),
}

/// The place of a value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Place {
    /// Its name; as [`Template::formatted`] gives it, what the format string has before the `:`.
    pub(super) name: String,
    /// Whether the format string takes a number of its own for the precision (`.*`), before the value.
    pub(super) counted: bool,
    /// The tokens of its value, when they stand in the call and not in a variable the text names.
    pub(super) value: Option<Range<usize>>,
}

impl Template {
    /// A text that is said as it stands.
    pub(super) fn plain(text: &str) -> Template {
        Template { pieces: vec![Piece::Words(text.to_owned())] }
    }

    /// A format string, with its places named as it names them: not at all, by a number or by a variable.
    pub(super) fn formatted(text: &str) -> Template {
        let mut pieces = Vec::new();
        let mut words = String::new();
        let mut rest = text;
        while let Some((before, on)) = rest.find(['{', '}']).and_then(|at| rest.split_at_checked(at)) {
            words.push_str(before);
            let mut chars = on.chars();
            let Some(brace) = chars.next() else { break };
            let after = chars.as_str();
            if let Some(more) = after.strip_prefix(brace) {
                words.push(brace);
                rest = more;
                continue;
            }
            let Some((inside, more)) = after.split_once('}').filter(|_| brace == '{') else {
                words.push(brace);
                rest = after;
                continue;
            };
            if !words.is_empty() {
                pieces.push(Piece::Words(std::mem::take(&mut words)));
            }
            let (name, form) = inside.split_once(':').unwrap_or((inside, ""));
            pieces.push(Piece::Place(Place { name: name.trim().to_owned(), counted: form.contains(".*"), value: None }));
            rest = more;
        }
        words.push_str(rest);
        if !words.is_empty() {
            pieces.push(Piece::Words(words));
        }
        Template { pieces }
    }

    /// The template with every place named: one with no name takes the last word of its argument, a second one of the same name a number. `arguments` are the tokens of each
    /// argument after the text.
    pub(super) fn named(mut self, tokens: &[Token], arguments: &[Range<usize>]) -> Template {
        let (by_name, by_place) = parted(tokens, arguments);
        let mut taken: BTreeSet<String> = self.places().map(|place| place.name.clone()).collect();
        let mut given: BTreeMap<usize, String> = BTreeMap::new();
        let mut next = 0usize;
        for piece in &mut self.pieces {
            let Piece::Place(place) = piece else { continue };
            let at = match place.name.parse::<usize>() {
                Ok(at) => at,
                Err(_) if !place.name.is_empty() => {
                    place.value = by_name.get(place.name.as_str()).cloned();
                    continue;
                }
                Err(_) => {
                    let at = next.saturating_add(usize::from(place.counted));
                    next = at.saturating_add(1);
                    at
                }
            };
            place.value = by_place.get(at).cloned();
            let name = match given.get(&at) {
                Some(name) => name.clone(),
                None => fresh(&place.value.clone().map_or_else(|| NAMELESS.to_owned(), |value| last_word(tokens, value)), &mut taken),
            };
            given.insert(at, name.clone());
            place.name = name;
        }
        self
    }

    /// The template with `noun` in the places called `name`.
    pub(super) fn with(&self, name: &str, noun: &str) -> Template {
        let pieces = self.pieces.iter().map(|piece| match piece {
            Piece::Place(place) if place.name == name => Piece::Words(noun.to_owned()),
            other => other.clone(),
        });
        Template { pieces: joined(pieces) }
    }

    /// The places, in the order of the text.
    pub(super) fn places(&self) -> impl Iterator<Item = &Place> {
        self.pieces.iter().filter_map(|piece| match piece {
            Piece::Place(place) => Some(place),
            Piece::Words(_) => None,
        })
    }

    /// The English text of the row: the words, and each place as `{name}`. A brace of the words is written twice, as the reader of catalogs wants it.
    pub(super) fn english(&self) -> String {
        self.written(|place| format!("{{{}}}", place.name))
    }

    /// The text with its places unnamed: two texts that differ in the names alone are one row.
    pub(super) fn unnamed(&self) -> String {
        self.written(|_| "{}".to_owned())
    }

    fn written(&self, place_as: impl Fn(&Place) -> String) -> String {
        let one = |piece: &Piece| match piece {
            Piece::Words(words) => words.replace('{', "{{").replace('}', "}}"),
            Piece::Place(place) => place_as(place),
        };
        self.pieces.iter().map(one).collect()
    }

    /// The words alone.
    pub(super) fn words(&self) -> impl Iterator<Item = &str> {
        self.pieces.iter().filter_map(|piece| match piece {
            Piece::Words(words) => Some(words.as_str()),
            Piece::Place(_) => None,
        })
    }

    /// Whether two places stand side by side: where the first value ends is then unknowable.
    pub(super) fn has_touching_places(&self) -> bool {
        self.pieces.windows(2).any(|pair| matches!(pair, [Piece::Place(_), Piece::Place(_)]))
    }

    /// Whether the piece at `at` stands between two marks of the same kind (`` `{key}` ``): such a value is shown as it is, whatever it holds.
    pub(super) fn is_quoted(&self, at: usize) -> bool {
        let words = |at: Option<usize>| match at.and_then(|at| self.pieces.get(at)) {
            Some(Piece::Words(words)) => words.as_str(),
            _ => "",
        };
        let before = words(at.checked_sub(1)).chars().next_back();
        let after = words(at.checked_add(1)).chars().next();
        matches!((before, after), (Some('"'), Some('"')) | (Some('\''), Some('\'')) | (Some('`'), Some('`')) | (Some('\u{201c}'), Some('\u{201d}')))
    }

    /// Whether a parameter or a command stands in backticks as the code writes it (`` `on` must be true or false ``): only a program meets the text. A value in backticks
    /// is no such name.
    pub(super) fn names_a_parameter(&self) -> bool {
        let mark = |piece: &Piece| match piece {
            Piece::Words(words) => words.clone(),
            Piece::Place(_) => "\0".to_owned(),
        };
        let text: String = self.pieces.iter().map(mark).collect();
        let parts: Vec<&str> = text.split('`').collect();
        // The parts of an odd place are those between two backticks; the last part has none after it.
        let last = parts.len().saturating_sub(1);
        parts.iter().enumerate().any(|(at, part)| at % 2 == 1 && at < last && !part.contains('\0') && part.chars().any(char::is_alphabetic))
    }
}

/// The arguments of a call that have a name (`why = …`), by their name, and the others in their order.
fn parted<'a>(tokens: &'a [Token], arguments: &[Range<usize>]) -> (BTreeMap<&'a str, Range<usize>>, Vec<Range<usize>>) {
    let mut by_name = BTreeMap::new();
    let mut by_place = Vec::new();
    for argument in arguments {
        let sign = argument.start.saturating_add(1);
        match word(tokens, argument.start).filter(|_| is_mark(tokens, sign, '=') && !is_mark(tokens, sign.saturating_add(1), '=')) {
            Some(name) => {
                by_name.insert(name, sign.saturating_add(1)..argument.end);
            }
            None => by_place.push(argument.clone()),
        }
    }
    (by_name, by_place)
}

/// `word`, or `word` with the first number that makes it another name than those `taken`. The name is then taken too.
fn fresh(word: &str, taken: &mut BTreeSet<String>) -> String {
    let mut name = word.to_owned();
    let mut number = 2usize;
    while taken.contains(&name) {
        name = format!("{word}{number}");
        number = number.saturating_add(1);
    }
    taken.insert(name.clone());
    name
}

/// The last word of the tokens of `value` that says what it holds: `name` for `held.name().to_owned()`, in lower case. The name of a macro is none, and the type of an
/// error is `error`, a place whose value is looked up too.
fn last_word(tokens: &[Token], value: Range<usize>) -> String {
    let says = |at: &usize| word(tokens, *at).is_some_and(|name| !SAYS_NOTHING.contains(&name)) && !is_mark(tokens, at.saturating_add(1), '!');
    let name = value.rev().find(says).and_then(|at| word(tokens, at)).unwrap_or(NAMELESS);
    if name.ends_with("Error") { "error".to_owned() } else { name.to_lowercase() }
}

/// `pieces` with the words that follow each other made one.
fn joined(pieces: impl Iterator<Item = Piece>) -> Vec<Piece> {
    let mut out: Vec<Piece> = Vec::new();
    for piece in pieces {
        if let (Some(Piece::Words(held)), Piece::Words(more)) = (out.last_mut(), &piece) {
            held.push_str(more);
            continue;
        }
        out.push(piece);
    }
    out
}
