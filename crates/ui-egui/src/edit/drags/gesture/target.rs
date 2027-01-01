//! Where a connector end would go if the button were released now.

use diacraft_engine::doc::Document;
use diacraft_engine::draw::{glue_shape, is_unglued, is_unjoined, table_holding, takes_points_only};
use diacraft_engine::snap::hold::EndGuides;
use serde_json::json;

use crate::edit::geom::P;
use crate::edit::inch;

/// Where a connector end would go if the button were released now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::edit) enum Target {
    /// Nowhere: the end stays free at this place.
    Free(P),
    /// Glued to the whole of a shape: the engine puts the end on the side that faces the other one.
    Shape(u32),
    /// Glued to one connection point.
    Point { id: u32, index: u32, at: P },
    /// Glued to a place on a connector or a line, the point of its path nearest the pointer within reach (the project rule), or on the edge of any other shape.
    /// The engine adds a connection point there, or takes the one the shape has there.
    Along { id: u32, at: P },
    /// Held by the guide or the guide point it comes to, or by the upright and the level guide that cross there.
    Guides { by: EndGuides, at: P },
}

impl Target {
    /// This target for a connector's end let go at `at` on `page`: free there on a shape that takes no glue where the end is, a container away from its connection points
    /// and a Raised Bed anywhere. An end on a row of a class is on the whole of the class.
    pub(in crate::edit) fn taken(self, doc: Option<&Document>, page: u32, at: P) -> Target {
        self.on_its_class(doc, page).unless(at, doc, |doc, id, whole| is_unglued(doc, page, id) || (whole && takes_points_only(doc, page, id)))
    }

    /// [`Target::taken`] for a drag from an AutoConnect arrow of shape `from`, which joins none of the parts that no connector joins, nor a class to itself from an arrow
    /// of a row of it.
    pub(in crate::edit) fn joined(self, doc: Option<&Document>, page: u32, from: u32, at: P) -> Target {
        self.on_its_class(doc, page).unless(at, doc, |doc, id, whole| {
            is_unjoined(doc, page, id) || (whole && takes_points_only(doc, page, id)) || id == glue_shape(doc, page, from)
        })
    }

    /// The target with the class in place of a row of it, and the table in place of a cell of it.
    fn on_its_class(self, doc: Option<&Document>, page: u32) -> Target {
        match (self, doc) {
            (Target::Shape(id), Some(doc)) => Target::Shape(glue_shape(doc, page, table_holding(doc, page, id))),
            _ => self,
        }
    }

    /// The target, or free at `at` when `refuses` says so of its shape, asked with whether the end would be glued to the whole of it.
    fn unless(self, at: P, doc: Option<&Document>, refuses: impl Fn(&Document, u32, bool) -> bool) -> Target {
        let (id, whole) = match self {
            Target::Shape(id) => (id, true),
            Target::Point { id, .. } | Target::Along { id, .. } => (id, false),
            Target::Free(_) | Target::Guides { .. } => return self,
        };
        if doc.is_some_and(|doc| refuses(doc, id, whole)) { Target::Free(at) } else { self }
    }

    /// The shape the end is glued to and the connection point there, none for the whole of the shape; `None` where it is glued to neither.
    pub(in crate::edit) fn glued(self) -> Option<(u32, Option<u32>)> {
        match self {
            Target::Point { id, index, .. } => Some((id, Some(index))),
            Target::Shape(id) => Some((id, None)),
            Target::Free(_) | Target::Along { .. } | Target::Guides { .. } => None,
        }
    }

    /// The shape or the line the end is glued to, at whatever place of it; `None` for a free end and for one that guides hold.
    pub(in crate::edit) fn joins(self) -> Option<u32> {
        match self {
            Target::Shape(id) | Target::Point { id, .. } | Target::Along { id, .. } => Some(id),
            Target::Free(_) | Target::Guides { .. } => None,
        }
    }

    /// The end as `connector.add` and `connector.reconnect` take it, and as `shape.draw` takes the connection point, the place or the guides of a `begin` or an `end`.
    pub(in crate::edit) fn param(self) -> serde_json::Value {
        match self {
            Target::Free(p) => json!({"x": inch(p.0), "y": inch(p.1)}),
            Target::Shape(id) => json!({"id": id}),
            Target::Point { id, index, .. } => json!({"id": id, "point": index}),
            Target::Along { id, at } => json!({"id": id, "x": inch(at.0), "y": inch(at.1)}),
            Target::Guides { by, .. } => json!({"guides": by.ids()}),
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/edit/drags/gesture/target/tests.rs"]
mod tests;
