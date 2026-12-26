//! The four rows of an activity that name its resources: their list is the drawing's, so a value is one or several of its names and never joins the list.

use std::borrow::Cow;

use diacraft_doc::{Document, ShapeRef, SheetRef};

use super::{Field, FieldSpec};
use crate::draw::{Problem, Reader};
use crate::solutions::process::graph::ElementKind;
use crate::solutions::process::resources::{List, MAX_NAMES, Role, joined, split};

/// The rows of a shape whose list is the drawing's: those of an activity that a call names, and none for another shape or another call.
#[derive(Clone, Debug, Default)]
pub(super) struct ResourceRows(Option<List>);

impl ResourceRows {
    /// The rows of the shape at `at` that `specs` name. A row called so on a shape that is no activity is a row as any other.
    pub(super) fn of(doc: &Document, at: &ShapeRef, specs: &[FieldSpec]) -> ResourceRows {
        let is_activity = specs.iter().any(is_named) && {
            let kind = ElementKind::of(&Reader::new(doc), &SheetRef::Shape(at.clone()));
            kind.is_some_and(ElementKind::is_activity)
        };
        ResourceRows(is_activity.then(|| List::read(doc)))
    }

    /// Whether the list of the row that `spec` names is the drawing's.
    pub(super) fn has(&self, spec: &FieldSpec) -> bool {
        self.0.is_some() && is_named(spec)
    }

    /// `spec` with the names of its value as the drawing's list spells them, each once. The value that the row `now` holds already is left as it is, a name that the list lacks in it too, and so is one
    /// that the caller has judged. Refused, in words, for a name that the list lacks.
    pub(super) fn spelled<'s>(&self, spec: &'s FieldSpec, now: &Field) -> Result<Cow<'s, FieldSpec>, Problem> {
        let (Some(list), true, Some(value)) = (&self.0, is_named(spec), &spec.value) else { return Ok(Cow::Borrowed(spec)) };
        if spec.off_list || *value == now.value {
            return Ok(Cow::Borrowed(spec));
        }
        let names = split(value).map(|name| list.spelled(name)).collect::<Result<Vec<&str>, Problem>>()?;
        let value = joined(names);
        if split(&value).nth(MAX_NAMES).is_some() {
            return Err(Problem::bad(format!("One role of an activity holds at most {MAX_NAMES} names.")));
        }
        Ok(Cow::Owned(FieldSpec { value: Some(value), off_list: true, ..spec.clone() }))
    }
}

fn is_named(spec: &FieldSpec) -> bool {
    spec.row.as_deref().is_some_and(|row| Role::of_row(row).is_some())
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/data/shapedata/resource_rows/tests.rs"]
mod tests;
