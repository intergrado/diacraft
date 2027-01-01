//! A value given to several shapes at once: each takes it by its own field, and a shape that does not keeps its own, named with why.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Document, Resolver, ShapeRef, SheetRef};

use super::{row_called, rows_of, takes_part};
use crate::draw::layers::{self, Layer};
use crate::draw::protect::{Passed, Why, name_of, passed_words};
use crate::draw::read::Reader;
use crate::draw::shapedata::{FieldSpec, enter_at, once};
use crate::draw::{Named, Problem, scan};

/// The most notes a call gives, each once.
const MOST_NOTES: usize = 32;
/// The most reasons and names a refusal of a call tells.
const MOST_REASONS: usize = 3;

/// The shapes that keep their own value for one reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept {
    pub why: String,
    pub ids: Vec<u32>,
}

/// What a value given to several shapes made of them.
#[derive(Clone, Debug, Default)]
pub struct Given {
    /// The shapes that hold the value now, whether or not they held it before, in the order named.
    pub taken: Vec<u32>,
    /// Whether anything changed.
    pub changed: bool,
    /// How many values were set.
    pub values: usize,
    /// The shapes that keep their own value because their field does not take it, by reason.
    pub kept: Vec<Kept>,
    /// The shapes a locked layer made the call pass over.
    pub passed: Vec<Passed>,
    /// What a change left as it was, in words, each once.
    pub notes: Vec<String>,
    /// The reasons of `kept` already known, and the notes.
    told: HashMap<String, usize>,
    said: HashSet<String>,
}

impl Given {
    /// Adds the notes that are not there yet, up to the most a call tells apart.
    pub fn note(&mut self, notes: impl IntoIterator<Item = String>) {
        for note in notes {
            if self.notes.len() >= MOST_NOTES {
                return;
            }
            if self.said.insert(note.clone()) {
                self.notes.push(note);
            }
        }
    }

    /// Why the whole call is refused, when no shape takes the value: the reasons of the shapes that keep their own, the words of the locks, or that none has a row of the name.
    pub fn refusal(&self, specs: &[FieldSpec]) -> Option<Problem> {
        if !self.taken.is_empty() {
            return None;
        }
        if self.kept.is_empty() && self.passed.is_empty() {
            let names: Vec<String> = specs.iter().filter_map(|spec| spec.row.as_deref()).take(MOST_REASONS).map(quoted).collect();
            return Some(Problem::bad(format!("none of the shapes has a shape data row named {}", names.join(", "))));
        }
        let mut words: Vec<String> = self.kept.iter().take(MOST_REASONS).map(|kept| kept.why.clone()).collect();
        let more = self.kept.len().saturating_sub(MOST_REASONS);
        if more > 0 {
            words.push(format!(crate::said!("and {more} more reasons"), more = more));
        }
        if let Some(locked) = passed_words(&self.passed, "changed") {
            words.push(format!(crate::said!("{why}; unlock the layer first"), why = locked));
        }
        Some(Problem::bad(words.join("; ")))
    }

    fn keep(&mut self, id: u32, why: String) {
        let at = *self.told.entry(why.clone()).or_insert_with(|| {
            self.kept.push(Kept { why, ids: Vec::new() });
            self.kept.len().saturating_sub(1)
        });
        if let Some(kept) = self.kept.get_mut(at) {
            kept.ids.push(id);
        }
    }
}

/// Gives the values of `specs` to the shapes `ids` of page `page`, each to the rows of its own that have the names: nothing for a shape with no such row, a guide or a
/// connector, and a shape on a locked layer is passed over and listed. What reads the values is worked out once for all of them. Every `ID` must be on the page.
pub fn give(doc: &mut Document, page: u32, ids: &[u32], specs: &[FieldSpec]) -> Result<Given, Problem> {
    let named = Named::of(doc, page, ids.iter().copied())?;
    let ids = scan::distinct(ids);
    let mut shapes: Vec<(u32, ShapeRef)> = Vec::with_capacity(ids.len());
    for &id in &ids {
        shapes.push((id, named.require(id)?));
    }
    let locked: HashMap<u32, Layer> = layers::locked_of(doc, page, &ids, usize::MAX)?.into_iter().collect();
    let mut given = Given::default();
    once(doc, |doc| {
        for (id, at) in &shapes {
            give_one(doc, at, *id, specs, locked.get(id), &mut given);
        }
        Ok(())
    })?;
    Ok(given)
}

/// Gives the values to one shape.
fn give_one(doc: &mut Document, at: &ShapeRef, id: u32, specs: &[FieldSpec], layer: Option<&Layer>, given: &mut Given) {
    let own = match own_specs(doc, at, specs) {
        Ok(own) => own,
        Err(problem) => return given.keep(id, problem.message),
    };
    if own.is_empty() {
        return;
    }
    if let Some(layer) = layer {
        let why = Why::OnLockedLayer { layer: crate::text::shown(&layer.name, 64) };
        given.passed.push(Passed { id, name: name_of(doc, at, id), why });
        return;
    }
    // A shape that is refused part of the way, a guarded cell for one, is put back as it was.
    let before = doc.clone();
    match enter_at(doc, at, &own) {
        Ok(applied) => {
            given.changed |= applied.changed;
            given.values = given.values.saturating_add(applied.values);
            given.note(applied.notes);
            given.taken.push(id);
        }
        Err(problem) => {
            *doc = before;
            given.keep(id, problem.message);
        }
    }
}

/// The values of `specs` whose rows the shape at `at` has, each under the name as the shape spells it. None for a shape that does not take part.
fn own_specs(doc: &Document, at: &ShapeRef, specs: &[FieldSpec]) -> Result<Vec<FieldSpec>, Problem> {
    if !takes_part(doc, &Reader::new(doc), at) {
        return Ok(Vec::new());
    }
    let rows = rows_of(&Resolver::new(doc), &SheetRef::Shape(at.clone()))?;
    Ok(specs
        .iter()
        .filter_map(|spec| {
            let row = row_called(&rows, spec.row.as_deref()?)?;
            Some(FieldSpec { row: Some(row.to_string()), ..spec.clone() })
        })
        .collect())
}

/// `name` in quotes, as a refusal shows a text.
fn quoted(name: &str) -> String {
    format!("\"{}\"", crate::error::shown(name))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/data/shapedata_several/given/tests.rs"]
mod tests;
