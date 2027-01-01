//! The shapes of a drawing beside those of the same `ID` in another drawing, for a comparison that leaves out what a save gave one of the two.

use std::collections::HashMap;

use diacraft_doc::{Document, MAX_SHAPE_DEPTH, Owner, Shape, ShapeList, ShapeRef};

/// A shape of a drawing and the one of its `ID` in the other drawing, on the page or in the master of the same number.
pub(super) struct Paired<'d> {
    pub(super) at: ShapeRef,
    pub(super) here: &'d Shape,
    pub(super) there_at: ShapeRef,
    pub(super) there: &'d Shape,
}

/// The shapes of one list by their `ID`s, each with its place. The first of an `ID` counts.
type Places<'d> = HashMap<u32, (Vec<u32>, &'d Shape)>;

/// The pairs of `doc` and `other` that `differ`, in the order of `doc`.
pub(super) fn unlike<'d>(doc: &'d Document, other: &'d Document, differ: &dyn Fn(&Shape, &Shape) -> bool) -> Vec<Paired<'d>> {
    let pages = doc.pages.iter().filter_map(|page| Some((Owner::Page(page.id), &page.shapes, &other.page(page.id)?.shapes)));
    let masters = doc.masters.iter().filter_map(|master| Some((Owner::Master(master.id), &master.shapes, &other.master(master.id)?.shapes)));
    let mut found = Vec::new();
    for (owner, shapes, held) in pages.chain(masters) {
        let mut there: Places<'d> = HashMap::new();
        each(held, &mut Vec::new(), &mut |path, shape| {
            there.entry(shape.id).or_insert_with(|| (path.to_vec(), shape));
        });
        each(shapes, &mut Vec::new(), &mut |path, here| {
            if let Some((place, there)) = there.get(&here.id).filter(|(_, there)| !here.del && differ(here, there)) {
                let at = |path: &[u32]| ShapeRef { owner, path: path.to_vec() };
                found.push(Paired { at: at(path), here, there_at: at(place), there });
            }
        });
    }
    found
}

/// Calls `visit` with each shape of `list` and of its groups that are not deleted, a group before its members, down to the depth that a drawing may have.
fn each<'d>(list: &'d ShapeList, path: &mut Vec<u32>, visit: &mut dyn FnMut(&[u32], &'d Shape)) {
    if path.len() >= MAX_SHAPE_DEPTH {
        return;
    }
    for (place, shape) in (0_u32..).zip(list.iter()).filter(|(_, shape)| !shape.del) {
        path.push(place);
        visit(path, shape);
        each(&shape.children, path, visit);
        path.pop();
    }
}
