//! The comments of a drawing by the place where a person sees each. A comment on a shape that is not on its page shows as the page's (`docs/commands/review.md`), as one does after an
//! ungroup.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Comment, Document};

use crate::check::meter::Stop;

/// The comments of one drawing.
pub(crate) struct CommentIndex<'d> {
    /// By the page and the shape (`None`: the page itself), in the order the drawing holds them.
    on: HashMap<(u32, Option<u32>), Vec<&'d Arc<Comment>>>,
    /// The comments on a shape that is on its page, by the page and the comment's number.
    on_shapes: HashMap<(u32, u32), &'d Arc<Comment>>,
}

impl<'d> CommentIndex<'d> {
    /// The comments of `doc`: one step for each, and one for each shape of a page that has a comment on a shape.
    pub(crate) fn of(doc: &'d Document, step: &mut dyn FnMut(usize) -> Result<(), Stop>) -> Result<CommentIndex<'d>, Stop> {
        step(doc.comments.len())?;
        let mut pages: HashMap<u32, HashSet<u32>> = HashMap::new();
        let (mut on, mut on_shapes): (HashMap<(u32, Option<u32>), Vec<_>>, HashMap<_, _>) = (HashMap::new(), HashMap::new());
        for c in doc.comments.iter() {
            let shape = match c.shape {
                Some(shape) => {
                    let held = match pages.entry(c.page) {
                        std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
                        std::collections::hash_map::Entry::Vacant(entry) => entry.insert(shapes_on(doc, c.page, step)?),
                    };
                    held.contains(&shape).then_some(shape)
                }
                None => None,
            };
            on.entry((c.page, shape)).or_default().push(c);
            if shape.is_some() {
                on_shapes.insert((c.page, c.id), c);
            }
        }
        Ok(CommentIndex { on, on_shapes })
    }

    /// The comments on one place (a page, or a shape on a page).
    pub(crate) fn at(&self, place: (u32, Option<u32>)) -> Vec<&'d Arc<Comment>> {
        self.on.get(&place).cloned().unwrap_or_default()
    }

    /// The comment numbered `id` on a shape of the page `page`, if the shape is there.
    pub(crate) fn on_a_shape(&self, page: u32, id: u32) -> Option<&'d Arc<Comment>> {
        self.on_shapes.get(&(page, id)).copied()
    }
}

/// The `ID`s of the shapes of the page `page` that a person sees: every shape of it that is not deleted, a member of a group included.
pub(crate) fn shapes_on(doc: &Document, page: u32, step: &mut dyn FnMut(usize) -> Result<(), Stop>) -> Result<HashSet<u32>, Stop> {
    let mut held = HashSet::new();
    let Some(page) = doc.page(page) else { return Ok(held) };
    for (shape, _) in page.shapes.walk() {
        step(1)?;
        if !shape.del {
            held.insert(shape.id);
        }
    }
    Ok(held)
}
