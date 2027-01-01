//! What the roll of a page says of a shape: enough to tell which shape of a drawing it stands for.

use std::sync::Arc;

use diacraft_doc::{Shape, ShapeType};

use crate::figures::Weight;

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

    /// The strings that the head holds.
    pub(super) fn weigh(&self, weight: &mut Weight) {
        let RollHead { id: _, kind, name, name_u, del: _ } = self;
        weight.texts([name, name_u]);
        if let ShapeType::Other(kind) = kind {
            weight.text(kind);
        }
    }
}
