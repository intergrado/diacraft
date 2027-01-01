//! What `shape.placement` answered for a selection.

use std::sync::Arc;

use diacraft_units::{Unit, parse_unit};
use serde_json::Value;

use super::{End, Place, Units};
use crate::answer::id_of;

/// What `shape.placement` answered for a selection.
#[derive(Debug)]
pub(in crate::panes) struct Placements {
    pub(super) shapes: Vec<Place>,
}

/// What the window keeps of the last `shape.placement` it asked: for which revision, page and shapes, and the answer.
#[derive(Default)]
pub(crate) struct PlacementCache {
    /// The drawing's generation and revision, the page and the shapes the answer is for.
    pub(super) key: Option<(u64, u64, u32, Vec<u32>)>,
    pub(super) read: Option<Arc<Placements>>,
}

impl Placements {
    /// Reads the answer. `None` where it does not have the shape.
    pub(super) fn read(answer: &Value) -> Option<Placements> {
        let shapes = answer.get("shapes")?.as_array()?;
        let mut read = Vec::with_capacity(shapes.len());
        for s in shapes {
            read.push(Place {
                id: id_of(s, "id")?,
                name: s.get("name").and_then(Value::as_str).unwrap_or_default().to_owned(),
                one_d: s.get("one_d").and_then(Value::as_bool).unwrap_or(false),
                x: number(s, "x")?,
                y: number(s, "y")?,
                width: number(s, "width")?,
                height: number(s, "height")?,
                angle: number(s, "angle")?,
                pin_at: s.get("pin_at").and_then(Value::as_str).map(str::to_owned),
                begin: end_of(s.get("begin")),
                end: end_of(s.get("end")),
                length: number(s, "length"),
                across: number(s, "across"),
                takes_height: s.get("takes_height").and_then(Value::as_bool).unwrap_or(false),
                units: units_of(s.get("units")),
            });
        }
        Some(Placements { shapes: read })
    }
}

fn number(v: &Value, key: &str) -> Option<f64> {
    v.get(key).and_then(Value::as_f64).filter(|n| n.is_finite())
}

/// The units of a shape's lengths; a length that the answer names no unit of has none that is asked for.
fn units_of(v: Option<&Value>) -> Units {
    let unit = |key: &str| v.and_then(|v| v.get(key)).and_then(Value::as_str).and_then(parse_unit).unwrap_or(Unit::Inch);
    Units {
        x: unit("x"),
        y: unit("y"),
        width: unit("width"),
        height: unit("height"),
        begin: (unit("begin_x"), unit("begin_y")),
        end: (unit("end_x"), unit("end_y")),
    }
}

fn end_of(v: Option<&Value>) -> Option<End> {
    let v = v.filter(|v| v.is_object())?;
    let glued_to = v.get("glued").filter(|g| g.is_object()).map(|g| id_of(g, "id").unwrap_or(0));
    Some(End { x: number(v, "x")?, y: number(v, "y")?, glued_to })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/panes/size_position/placements/tests.rs"]
mod tests;
