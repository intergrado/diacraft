//! Where a reference in a detail leads: a closed one to an element of the file, whose bare id is kept, and an open one perhaps outside, so that it is kept as a word.

use super::super::Reader;
use super::copy::Copying;
use crate::names::MODEL;
use crate::schema::{BLANKS, Form, Kind};

/// What a reference says.
pub(super) enum Said<'a> {
    /// The id of an element of the file, which is of the kind that is asked for.
    Id(&'a str, Kind),
    /// A word that may name something outside.
    Word(&'a str),
}

impl<'a> Reader<'a> {
    /// What the reference `value` of the form `form` says. `None` for one that names nothing.
    pub(super) fn follow(&mut self, value: &'a str, form: Form) -> Option<Said<'a>> {
        let value = value.trim_matches(BLANKS);
        let (space, local) = match value.split_once(':') {
            Some((prefix, local)) => (Some(self.names.binding(prefix)?), local),
            None => (None, value),
        };
        let is_own = space.is_none() || space == self.target;
        let (kind, is_open) = match form {
            Form::Open(kind) => (kind, true),
            _ => (form.leads_to(), !is_own),
        };
        match kind {
            Some(kind) if is_own && self.leads(local, kind) => Some(Said::Id(local, kind)),
            _ => is_open.then_some(Said::Word(value)),
        }
    }

    /// Whether `id` names an element of the kind `kind` that is not left out itself.
    fn leads(&mut self, id: &str, kind: Kind) -> bool {
        self.ids.element(id).is_some_and(|local| kind.is_of(local)) && !(kind.is_of_root() && self.raw.kept.roots.is_lost(id))
    }

    /// What the reference `value` says as it is kept, that of the attribute or the child `word` of the element called `id`. What it names and what it needs is noted in `copying`. `None` for one
    /// that names nothing, which is noted too.
    pub(super) fn said(&mut self, value: &'a str, form: Form, (id, word): (&str, &str), copying: &mut Copying<'a>) -> Option<&'a str> {
        match self.follow(value, form) {
            Some(Said::Id(named, kind)) => {
                if kind.is_of_root() {
                    copying.names.add(named);
                }
                self.raw.kept.name(named);
                Some(named)
            }
            Some(Said::Word(said)) => {
                if let Some((prefix, _)) = said.split_once(':') {
                    copying.needs.need(prefix, &mut self.names);
                } else if self.elsewhere().is_some() {
                    copying.needs.need("", &mut self.names);
                }
                Some(said)
            }
            None => {
                copying.missed.add(id, word);
                None
            }
        }
    }

    /// The default namespace, when it is neither the model's nor that of the file's own elements, so that a word without a prefix is a name in it.
    pub(super) fn elsewhere(&mut self) -> Option<&'a str> {
        self.names.binding("").filter(|uri| !uri.is_empty() && *uri != MODEL && Some(*uri) != self.target)
    }
}
