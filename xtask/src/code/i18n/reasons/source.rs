//! A source file, read for the reasons it holds.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use super::position::{displays, is_error_attribute, is_reason};
use super::template::Template;
use super::words::{Words, literal, says_something};
use crate::code::i18n::source::{Frame, Token, follow, is_mark, shipped, word};

/// The places whose names are an ending or a verb that follows a count, and never a value.
const ENDINGS: &[&str] = &["s", "es", "is", "are", "was", "were", "has", "does", "its", "their", "them", "they", "plural"];

/// The most tokens between a `let` and the block its `if` opens.
const MOST_OF_A_CONDITION: usize = 40;

/// A source file, read for the reasons it holds.
pub(super) struct Source<'a> {
    path: &'a str,
    tokens: Vec<Token>,
    /// The words of the `// i18n:` comments, by the line each is on.
    notes: BTreeMap<usize, String>,
    /// The variables that hold words chosen by a count of one (`let s = if n == 1 { "" } else { "s" }`), each with its place among the tokens.
    chosen: BTreeMap<String, usize>,
    /// Whether the texts of the errors it defines are reasons.
    defines_errors: bool,
}

/// What a source gives.
#[derive(Default)]
pub(super) struct Found {
    /// The words of its reasons.
    pub(super) reasons: Vec<Words>,
    /// The constants that hold a text, by their names.
    pub(super) constants: Vec<(String, Words)>,
    /// The constants that stand where the words of a reason do.
    pub(super) named: BTreeSet<String>,
}

impl<'a> Source<'a> {
    /// `text`, the file at `path`. In a file that `defines_errors`, what an error displays is a reason too.
    pub(super) fn read(path: &'a str, text: &str, defines_errors: bool) -> Source<'a> {
        let (tokens, notes) = shipped(text);
        let chosen = chosen_by_count(&tokens);
        Source { path, tokens, notes: notes.into_iter().collect(), chosen, defines_errors }
    }

    /// The reasons of the file, its constants that hold a text and those that stand for a reason.
    pub(super) fn found(&self) -> Found {
        let mut found = Found::default();
        let mut open: Vec<Frame> = Vec::new();
        for (at, token) in self.tokens.iter().enumerate() {
            match token {
                Token::Text { text, .. } => {
                    if let Some(words) = self.reason(at, text, &open) {
                        found.reasons.push(words);
                    } else if let Some(name) = self.constant(at) {
                        found.constants.push((name.to_owned(), self.words(at, vec![Template::plain(text)])));
                    }
                }
                Token::Ident(name) if is_constant_name(name) && is_reason(&self.tokens, &open, false) => {
                    found.named.insert(name.clone());
                }
                _ => {}
            }
            follow(&mut open, &self.tokens, at);
        }
        found
    }

    /// The words of the reason whose first literal is the token at `at`.
    fn reason(&self, at: usize, text: &str, open: &[Frame]) -> Option<Words> {
        let call = open.last()?;
        let given = || arguments(&self.tokens, call.at);
        match (call.callee.as_deref(), call.arg) {
            (Some("said!"), 0) => return Some(self.words(at, vec![Template::formatted(text)])),
            // The pair of a table has its forms first, a count that is said has the number first.
            (Some("counted!"), 0) if self.is_pair(&given()) => return self.count(at, text, &given(), 1),
            (Some("counted!"), 1) if !self.is_pair(&given()) => return self.count(at, text, &given(), 2),
            (Some("counted!" | "said!"), _) => return None,
            _ => {}
        }
        if !says_something(text) || self.is_compared(at, call) {
            return None;
        }
        let shows = self.defines_errors && displays(&self.tokens, open);
        let template = if self.defines_errors && call.arg == 0 && is_error_attribute(&self.tokens, open) {
            let values = given().get(1..).map(<[Range<usize>]>::to_vec).filter(|values| !values.is_empty());
            Template::formatted(text).named(&self.tokens, &values.unwrap_or_else(|| self.fields_after(call.at)))
        } else if shows && call.callee.as_deref() == Some("write!") && call.arg == 1 {
            Template::formatted(text).named(&self.tokens, given().get(2..).unwrap_or_default())
        } else if !is_reason(&self.tokens, open, shows) {
            return None;
        } else if call.callee.as_deref() == Some("format!") {
            Template::formatted(text).named(&self.tokens, given().get(1..).unwrap_or_default())
        } else {
            Template::plain(text)
        };
        if template.names_a_parameter() {
            return None;
        }
        let counts_by_hand = self.counts_by_hand(at, &template, open);
        Some(Words { counts_by_hand, ..self.words(at, vec![template]) })
    }

    /// The words of a `counted!` whose first form is the token at `at` and whose second is the argument numbered `second`.
    fn count(&self, at: usize, one: &str, arguments: &[Range<usize>], second: usize) -> Option<Words> {
        let (other, _) = arguments.get(second).and_then(|argument| literal(self.tokens.get(argument.start)))?;
        Some(self.words(at, vec![Template::formatted(one), Template::formatted(other)]))
    }

    /// Whether the `counted!` of `arguments` is a pair of a table: it begins with a form and not with the number it counts.
    fn is_pair(&self, arguments: &[Range<usize>]) -> bool {
        arguments.first().is_some_and(|first| literal(self.tokens.get(first.start)).is_some())
    }

    fn words(&self, at: usize, forms: Vec<Template>) -> Words {
        let line = literal(self.tokens.get(at)).map_or(0, |(_, line)| line);
        let mut above: Vec<String> = (1..line).rev().map_while(|line| self.notes.get(&line).cloned()).collect();
        above.reverse();
        Words::new(self.path, line, forms, &above)
    }

    /// Whether the literal at `at` is a pattern of a `match` or is compared with something: no one reads it.
    fn is_compared(&self, at: usize, call: &Frame) -> bool {
        let is = |place: Option<usize>, c: char| place.is_some_and(|place| is_mark(&self.tokens, place, c));
        let (next, last, before) = (at.checked_add(1), at.checked_sub(1), at.checked_sub(2));
        let is_pattern = (is(next, '=') && is(at.checked_add(2), '>')) || (is(next, '|') && call.open == '{');
        is_pattern || (is(last, '=') && (is(before, '=') || is(before, '!')))
    }

    /// The name of the constant whose value is the literal at `at`: `const NAME: &str = "…";`.
    fn constant(&self, at: usize) -> Option<&str> {
        let sign = at.checked_sub(1).filter(|sign| is_mark(&self.tokens, *sign, '='))?;
        if word(&self.tokens, sign.checked_sub(1)?) != Some("str") || !is_mark(&self.tokens, at.checked_add(1)?, ';') {
            return None;
        }
        // `const NAME : & static str`: the name is the word before the colon.
        let colon = (sign.saturating_sub(5)..sign).find(|place| is_mark(&self.tokens, *place, ':'))?;
        let name = word(&self.tokens, colon.checked_sub(1)?)?;
        matches!(word(&self.tokens, colon.checked_sub(2)?), Some("const" | "static")).then_some(name)
    }

    /// The types of the fields after the attribute whose call opens at `call`, for the places a text calls `{0}` and `{1}`: the tokens of each.
    fn fields_after(&self, call: usize) -> Vec<Range<usize>> {
        let mut at = closing(&self.tokens, call).saturating_add(2);
        // Other attributes, then `pub struct Name` or the name of a variant.
        while is_mark(&self.tokens, at, '#') {
            at = closing(&self.tokens, at.saturating_add(1)).saturating_add(1);
        }
        while word(&self.tokens, at).is_some() {
            at = at.saturating_add(1);
        }
        if !is_mark(&self.tokens, at, '(') {
            return Vec::new();
        }
        arguments(&self.tokens, at)
    }

    /// Whether words of `template`, whose literal is the token at `at`, are chosen by a count of one.
    fn counts_by_hand(&self, at: usize, template: &Template, open: &[Frame]) -> bool {
        let by_place = template.places().any(|place| {
            ENDINGS.contains(&place.name.as_str())
                || self.chosen.get(&place.name).is_some_and(|bound| *bound < at)
                || place.value.as_ref().is_some_and(|value| self.chooses_words(value))
        });
        by_place || self.is_an_arm(open)
    }

    /// Whether the tokens of `value` choose words by a count of one: `if n == 1 { "" } else { "s" }`.
    fn chooses_words(&self, value: &Range<usize>) -> bool {
        let tests = value.clone().any(|at| is_mark(&self.tokens, at, '{') && tests_for_one(&self.tokens, at));
        tests && value.clone().any(|at| literal(self.tokens.get(at)).is_some())
    }

    /// Whether the innermost block of `open` is an arm of an `if` on a count of one and holds words alone.
    fn is_an_arm(&self, open: &[Frame]) -> bool {
        let Some(block) = open.iter().rev().find(|frame| frame.open == '{') else { return false };
        if !starts_with_words(&self.tokens, block.at) {
            return false;
        }
        let other = block.at.checked_sub(1).filter(|before| word(&self.tokens, *before) == Some("else")).and_then(|before| before.checked_sub(1));
        let first = other.and_then(|end| opening(&self.tokens, end)).unwrap_or(block.at);
        tests_for_one(&self.tokens, first)
    }
}

/// The arguments of the bracket that opens at `at`, the tokens of each.
pub(super) fn arguments(tokens: &[Token], at: usize) -> Vec<Range<usize>> {
    let mut found = Vec::new();
    let mut open: Vec<Frame> = Vec::new();
    let mut from = at.saturating_add(1);
    for place in at..tokens.len() {
        if open.len() == 1 && is_mark(tokens, place, ',') {
            found.push(from..place);
            from = place.saturating_add(1);
        }
        follow(&mut open, tokens, place);
        if open.is_empty() {
            if place > from {
                found.push(from..place);
            }
            break;
        }
    }
    found
}

/// The place of the bracket that closes the one at `at`; the end of the tokens when none does.
fn closing(tokens: &[Token], at: usize) -> usize {
    let mut depth = 0usize;
    for place in at..tokens.len() {
        match tokens.get(place) {
            Some(Token::Punct('(' | '[' | '{')) => depth = depth.saturating_add(1),
            Some(Token::Punct(')' | ']' | '}')) => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return place;
                }
            }
            _ => {}
        }
    }
    tokens.len()
}

/// The place of the brace that opens the block the brace at `end` closes.
fn opening(tokens: &[Token], end: usize) -> Option<usize> {
    let mut depth = 0usize;
    for place in (0..=end).rev() {
        if is_mark(tokens, place, '}') {
            depth = depth.saturating_add(1);
        } else if is_mark(tokens, place, '{') {
            depth = depth.saturating_sub(1);
        }
        if depth == 0 {
            return is_mark(tokens, place, '{').then_some(place);
        }
    }
    None
}

/// Whether the block that opens at `brace` is that of a condition that ends with a comparison with one: `n == 1 {` or `n != 1 {`.
fn tests_for_one(tokens: &[Token], brace: usize) -> bool {
    let is = |back: usize, c: char| brace.checked_sub(back).is_some_and(|at| is_mark(tokens, at, c));
    is(1, '1') && is(2, '=') && (is(3, '=') || is(3, '!'))
}

/// Whether the block that opens at `brace` begins with a literal or a `format!`.
fn starts_with_words(tokens: &[Token], brace: usize) -> bool {
    let first = brace.saturating_add(1);
    literal(tokens.get(first)).is_some() || word(tokens, first) == Some("format")
}

/// The variables of `let name = if … == 1 { "…" }`, each with the place of its `let`.
fn chosen_by_count(tokens: &[Token]) -> BTreeMap<String, usize> {
    let mut found = BTreeMap::new();
    for at in (0..tokens.len()).filter(|at| word(tokens, *at) == Some("let")) {
        let (Some(name), Some("if")) = (word(tokens, at + 1), word(tokens, at + 3)) else { continue };
        if !is_mark(tokens, at + 2, '=') {
            continue;
        }
        let ends = |place: &usize| is_mark(tokens, *place, '{') || is_mark(tokens, *place, ';');
        let block = (at..at.saturating_add(MOST_OF_A_CONDITION)).find(ends);
        if block.is_some_and(|brace| tests_for_one(tokens, brace) && starts_with_words(tokens, brace)) {
            found.insert(name.to_owned(), at);
        }
    }
    found
}

/// Whether `name` is written as a constant is: capitals, digits and `_`.
fn is_constant_name(name: &str) -> bool {
    name.len() > 1
        && name.starts_with(|c: char| c.is_ascii_uppercase())
        && name.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}
