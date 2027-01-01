//! The style links that the shapes of a file read again have, with those that the reader leaves to their masters.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Document, Links, Owner, Page, Resolver, Shape, ShapeList, ShapeRef};

/// The links of a shape that was read again, and those of the shape of a master that it stands for.
#[derive(Clone, Copy)]
pub(super) struct LinksRead {
    own: Links,
    theirs: Links,
}

impl LinksRead {
    /// Whether they are the links `written`. The reader leaves to the master a link that is the master's too, and one to the root, which names no style.
    pub(super) fn are(self, written: Links) -> bool {
        let is = |own: Option<u32>, theirs: Option<u32>, written: Option<u32>| {
            own == written || (own.is_none() && (theirs == written || written == Some(0)))
        };
        let (own, theirs) = (self.own, self.theirs);
        is(own.line, theirs.line, written.line) && is(own.fill, theirs.fill, written.fill) && is(own.text, theirs.text, written.text)
    }
}

/// The links that the shapes of `page`, a page of `read`, have by their `ID`.
pub(super) fn links_read(read: &Document, page: &Page) -> HashMap<u32, LinksRead> {
    let resolver = Resolver::new(read);
    let mut by_id: HashMap<u32, LinksRead> = HashMap::new();
    let mut stack: Vec<(&Arc<Shape>, Vec<u32>)> = shapes_at(&page.shapes, &[]);
    while let Some((shape, path)) = stack.pop() {
        stack.extend(shapes_at(&shape.children, &path));
        let at = ShapeRef { owner: Owner::Page(page.id), path };
        let theirs = || resolver.shape(&resolver.master_step(&at).ok()??.shape).map(|master| master.sheet.links);
        by_id.entry(shape.id).or_insert(LinksRead { own: shape.sheet.links, theirs: theirs().unwrap_or_default() });
    }
    by_id
}

/// The shapes of `list`, each with its place, below the one at `above`.
fn shapes_at<'d>(list: &'d ShapeList, above: &[u32]) -> Vec<(&'d Arc<Shape>, Vec<u32>)> {
    let place = |at: usize| above.iter().copied().chain(u32::try_from(at)).collect();
    list.iter().enumerate().map(|(at, shape)| (shape, place(at))).collect()
}
