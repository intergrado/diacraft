//! The shapes that share one link to a master.

use diacraft_doc::{Document, MAX_SHAPE_DEPTH, ShapeRef};

/// Where the shapes are that share a link to a master, all of them parts of one shape, and where the markers of the parts it lost.
#[derive(Default)]
pub(super) struct Linked {
    pub(super) places: Vec<ShapeRef>,
    pub(super) markers: Vec<Vec<u32>>,
}

impl Linked {
    /// The shape at `top` and every part of it, at any depth. A shape inside with a master of its own is left, and all in it. Iterative.
    pub(super) fn below(doc: &Document, top: &ShapeRef) -> Linked {
        let mut linked = Linked::default();
        let mut stack = vec![top.clone()];
        while let Some(at) = stack.pop() {
            let Some(shape) = doc.shape(&at) else { continue };
            if shape.del {
                linked.markers.push(at.path);
                continue;
            }
            if shape.master.is_some() && at != *top {
                continue;
            }
            if at.path.len() < MAX_SHAPE_DEPTH {
                stack.extend((0_u32..).zip(shape.children.iter()).map(|(place, _)| at.child(place)));
            }
            if shape.master.is_some() || shape.master_shape.is_some() {
                linked.places.push(at);
            }
        }
        linked
    }
}
