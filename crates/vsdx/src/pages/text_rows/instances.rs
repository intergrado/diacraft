//! The walk over the shapes of the pages that stand for a master shape, on every page, one that has the number of another page too.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Document, Owner, Resolver, Shape, ShapeRef};

use crate::pages::follow::each_shape;

/// What finds the master shape that a shape stands for, asked only where it is needed.
pub(super) type MasterOf<'a> = dyn Fn() -> Option<ShapeRef> + 'a;

/// Calls `visit` for each shape of the pages that has a `Master` or a `MasterShape`, with what finds the master shape it stands for. A resolver finds a shape by the number of its page and its place there,
/// and two pages of a damaged file may have one number: such a drawing is walked with a number of its own on each page. A master shape found so is at the same place in the drawing itself.
pub(super) fn each_instance(resolver: &Resolver<'_>, mut visit: impl FnMut(&Shape, &MasterOf<'_>)) {
    match numbered_apart(resolver.document()) {
        Some(apart) => walk(&Resolver::new(&apart), &mut visit),
        None => walk(resolver, &mut visit),
    }
}

fn walk(resolver: &Resolver<'_>, visit: &mut dyn FnMut(&Shape, &MasterOf<'_>)) {
    for page in resolver.document().pages.iter() {
        each_shape(&page.shapes, |path, shape| {
            if shape.master.is_some() || shape.master_shape.is_some() {
                let at = || ShapeRef { owner: Owner::Page(page.id), path: path.to_vec() };
                visit(shape, &|| Some(resolver.master_step(&at()).ok().flatten()?.shape));
            }
        });
    }
}

/// `doc` with a number of its own on each page, or `None` when no two pages have one number (the common case, which copies nothing). The first page of a number keeps it, and a later one gets a number that
/// no page has.
fn numbered_apart(doc: &Document) -> Option<Document> {
    let mut taken: HashSet<u32> = HashSet::with_capacity(doc.pages.len());
    let again: Vec<usize> = doc.pages.iter().enumerate().filter(|(_, page)| !taken.insert(page.id)).map(|(at, _)| at).collect();
    if again.is_empty() {
        return None;
    }
    let mut out = doc.clone();
    let mut free = (0..=u32::MAX).filter(|id| !taken.contains(id));
    for at in again {
        if let (Some(page), Some(id)) = (out.pages.get_mut(at), free.next()) {
            Arc::make_mut(page).id = id;
        }
    }
    Some(out)
}
