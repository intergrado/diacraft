//! The technical details of the standard on an element of the file: what the table of the schema calls a detail, less what says nothing, what the drawing says and what
//! the writer makes again by itself.
//!
//! **Nothing is ever done with a detail**, and none is copied before it is known that it is kept: it is measured, held against the schema, its references are followed, and then it is
//! copied.

mod attributes;
mod children;
mod copy;
mod follow;
mod ids;
mod made;
mod roots;

pub(super) use ids::Ids;

use diacraft_container::xml::El;

use super::Reader;
use crate::error::Error;
use crate::kept::Detail;
use crate::model::Of;
use crate::schema::{Element, element};

/// An element whose details are looked for.
#[derive(Clone, Copy)]
struct On<'a> {
    el: &'a El,
    /// What the table says of it.
    element: &'static Element,
    /// Which part it is of what holds it.
    of: Of,
    /// Its id, or that of the element round it which a person knows, for one that has none.
    id: &'a str,
}

impl<'a> Reader<'a> {
    /// The details on `el`, a part `of` the element called `holder`. Its declarations are in scope.
    pub(super) fn details(&mut self, el: &'a El, of: Of, holder: &'a str) -> Result<Vec<Detail<'a>>, Error> {
        let is_asked = self.raw.kept.has_details() && !matches!(of, Of::Shape | Of::Label | Of::Plane);
        let Some(element) = element(el.local()).filter(|_| is_asked) else { return Ok(Vec::new()) };
        let on = On { el, element, of, id: own_id(el).unwrap_or(holder) };
        let mut found = Vec::new();
        self.attribute_details(&on, &mut found)?;
        self.child_details(&on, &mut found)?;
        Ok(found)
    }
}

/// The id that `el` says it has.
fn own_id(el: &El) -> Option<&str> {
    el.attr("id").map(str::trim).filter(|id| !id.is_empty())
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/bpmn/src/read/details/tests.rs"]
mod tests;
