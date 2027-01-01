//! The reader of a selection, which goes over its text once.

use super::Choice;
use crate::limits::{MAX_ALTERNATIVES, MAX_QUANTITY};
use crate::number;

/// What is left of an expression that is being read.
pub(super) struct Reader<'t, F> {
    rest: &'t str,
    /// Whether a prefix stands for BPSim's namespace.
    bound: F,
}

impl<'t, F: Fn(&str) -> bool> Reader<'t, F> {
    /// A reader of `text`, in which a prefix stands for BPSim when it is `bound`.
    pub(super) fn new(text: &'t str, bound: F) -> Reader<'t, F> {
        Reader { rest: text, bound }
    }

    /// Whether nothing but blanks is left.
    pub(super) fn is_done(&mut self) -> bool {
        self.skip();
        self.rest.is_empty()
    }

    /// Passes over blanks.
    fn skip(&mut self) {
        self.rest = self.rest.trim_start_matches([' ', '\t', '\r', '\n']);
    }

    /// Takes `mark` with the blanks before it.
    fn mark(&mut self, mark: char) -> Option<()> {
        self.skip();
        self.rest = self.rest.strip_prefix(mark)?;
        Some(())
    }

    /// Takes the name of a function, and gives it without its prefix.
    pub(super) fn function(&mut self) -> Option<&'t str> {
        self.skip();
        let end = self.rest.find(|c: char| c == '(' || c.is_ascii_whitespace())?;
        let (name, rest) = self.rest.split_at_checked(end)?;
        self.rest = rest;
        match name.split_once(':') {
            Some((prefix, local)) => (!prefix.is_empty() && (self.bound)(prefix)).then_some(local),
            None => Some(name),
        }
    }

    /// Takes `('name', quantity)`.
    pub(super) fn choice(&mut self) -> Option<Choice> {
        self.mark('(')?;
        self.skip();
        let quote = self.rest.chars().next().filter(|c| matches!(c, '\'' | '"'))?;
        let (name, rest) = self.rest.get(1..)?.split_once(quote)?;
        self.rest = rest;
        self.mark(',')?;
        self.skip();
        let end = self.rest.find(|c: char| !c.is_ascii_digit())?;
        let (digits, rest) = self.rest.split_at_checked(end)?;
        self.rest = rest;
        let quantity = number::whole(digits, MAX_QUANTITY)?;
        self.mark(')')?;
        Some(Choice { name: name.to_owned(), quantity })
    }

    /// Takes `([getResource(...), ...])`.
    pub(super) fn alternatives(&mut self) -> Option<Vec<Choice>> {
        self.mark('(')?;
        self.mark('[')?;
        let mut choices = Vec::new();
        loop {
            if choices.len() == MAX_ALTERNATIVES || self.function()? != "getResource" {
                return None;
            }
            choices.push(self.choice()?);
            if self.mark(',').is_none() {
                break;
            }
        }
        self.mark(']')?;
        self.mark(')')?;
        Some(choices)
    }
}
