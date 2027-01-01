//! A `namespace` and its `}`. `A.B` makes `A` too, and a namespace written inside another is its child.

use super::{OpenNamespace, Parser, UNKNOWN, refuse};
use crate::class::{Namespace, name};
use crate::error::Refusal;
use crate::label::Written;
use crate::limits::{MAX_DEPTH, MAX_NAMESPACES};

impl<'a> Parser<'a> {
    /// `namespace Name["label"] {`, whose keyword started at byte `at`.
    pub(super) fn namespace(&mut self, at: usize) -> Result<(), Refusal> {
        let is_quoted = self.cursor.rest().starts_with('`');
        let Some(name) = name::read(&mut self.cursor)? else { return refuse(self.cursor.at, "the name of a namespace is expected") };
        self.cursor.skip_blanks();
        let label = if self.cursor.rest().starts_with('[') { Some(self.bracket_label()?) } else { None };
        self.cursor.skip_blanks();
        if !self.cursor.eat("{") {
            return refuse(self.cursor.at, "{ is expected after the name of a namespace");
        }
        let parts: Vec<&'a str> = if is_quoted { vec![name] } else { name.split('.').filter(|part| !part.is_empty()).collect() };
        let (mut parent, mut depth) = self.open.last().map_or((None, 0), |open| (Some(open.place), open.depth));
        for &part in &parts {
            depth = depth.saturating_add(1);
            if depth > MAX_DEPTH {
                return Err(Refusal::too_large(at, format!("its namespaces are nested deeper than {MAX_DEPTH} levels")));
            }
            parent = Some(self.namespace_named(parent, part, at)?);
        }
        let Some((place, part)) = parent.zip(parts.last()) else { return refuse(at, "the name of a namespace is expected") };
        let label = label.map(|label| label.shown(part, &mut self.notes));
        if let Some(namespace) = self.namespaces.get_mut(place) {
            namespace.is_written = true;
            if let Some(label) = label {
                namespace.label = label;
            }
        }
        self.open.push(OpenNamespace { at, place, depth });
        Ok(())
    }

    /// The place of the namespace `name` in `parent`, which is made now when it was not before.
    fn namespace_named(&mut self, parent: Option<usize>, name: &'a str, at: usize) -> Result<usize, Refusal> {
        if let Some(place) = self.namespace_places.get(&(parent, name)) {
            return Ok(*place);
        }
        let place = self.namespaces.len();
        if place >= MAX_NAMESPACES {
            return Err(Refusal::too_large(at, format!("it has more than {MAX_NAMESPACES} namespaces")));
        }
        let label = Written::plain(name).shown(name, &mut self.notes);
        self.namespaces.push(Namespace { label, parent, is_written: false });
        self.namespace_places.insert((parent, name), place);
        Ok(place)
    }

    /// The `}` at byte `at` closes the innermost namespace.
    pub(super) fn close_namespace(&mut self, at: usize) -> Result<(), Refusal> {
        if self.open.pop().is_some() { Ok(()) } else { refuse(at, UNKNOWN) }
    }
}
