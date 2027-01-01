//! The frame of the object shape: what the members of its table's group are shares of.

use diacraft_doc::{Cell, Shape, Value};

/// The frame of the object: the group's `ID`, its size and its layer.
#[derive(Debug)]
pub(crate) struct Frame {
    /// The group's `ID`, which the ties of the members name.
    pub id: u32,
    pub width: f64,
    pub height: f64,
    /// The layer the members take, the frame's.
    pub layer: Option<Cell>,
}

impl Frame {
    /// The frame of `object`: `None` when it has no `Width` and `Height` above 0.
    pub fn of(object: &Shape) -> Option<Frame> {
        let length = |name: &str| object.sheet.cell(name)?.value.as_ref().and_then(Value::number).filter(|n| n.is_finite() && *n > 0.0);
        Some(Frame { id: object.id, width: length("Width")?, height: length("Height")?, layer: object.sheet.cell("LayerMember").cloned() })
    }
}
