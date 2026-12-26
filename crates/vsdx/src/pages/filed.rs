//! The shapes that the file saved into holds on one page or in one master, by their `ID`.

use std::cell::OnceCell;
use std::collections::HashMap;

use diacraft_doc::{Shape, ShapeList};

use crate::pages::follow::each_shape;

/// The shapes the file holds, at any depth, put in order when one is first asked for. The first with an `ID` wins, where a hostile file repeats one.
pub(super) struct Filed<'h> {
    shapes: Option<&'h ShapeList>,
    by_id: OnceCell<HashMap<u32, (Vec<u32>, &'h Shape)>>,
}

impl<'h> Filed<'h> {
    /// The shapes of one list, or none for a page or a master the file does not hold.
    pub(super) fn of(shapes: Option<&'h ShapeList>) -> Filed<'h> {
        Filed { shapes, by_id: OnceCell::new() }
    }

    /// The shape with the `ID` `id`.
    pub(super) fn shape(&self, id: u32) -> Option<&'h Shape> {
        self.placed(id).map(|(_, shape)| shape)
    }

    /// The shape with the `ID` `id` and its path in the list.
    pub(super) fn placed(&self, id: u32) -> Option<(&[u32], &'h Shape)> {
        let shapes = self.shapes?;
        let by_id = self.by_id.get_or_init(|| {
            let mut found = HashMap::new();
            each_shape(shapes, |path, shape| {
                found.entry(shape.id).or_insert_with(|| (path.to_vec(), shape));
            });
            found
        });
        by_id.get(&id).map(|(path, shape)| (path.as_slice(), *shape))
    }
}
