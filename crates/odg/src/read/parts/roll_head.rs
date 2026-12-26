//! What the roll of a page says of a shape: enough to tell which shape of a drawing it stands for.

use std::sync::Arc;

use diacraft_doc::{Shape, ShapeType};

/// What a roll says of a shape.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RollHead {
    pub id: u32,
    pub kind: ShapeType,
    pub name: Option<Arc<str>>,
    pub name_u: Option<Arc<str>>,
    /// A deleted-member marker, which is no shape of the drawing.
    pub del: bool,
}

impl RollHead {
    /// What a roll says of `shape`.
    pub fn of(shape: &Shape) -> RollHead {
        RollHead { id: shape.id, kind: shape.kind.clone(), name: shape.name.clone(), name_u: shape.name_u.clone(), del: shape.del }
    }
}
