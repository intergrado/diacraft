//! The style links of a part and of its master's shape. In the file a part names no style of a family where its master's shape names the same:
//! another program reads the style an instance names before its master, and may leave out a cell that the style holds too, which the master's shape then gives otherwise.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, Links, Shape};

use super::kind::number_of;

/// Takes off `shape` each link that `held`, its master's shape, names too.
pub(super) fn leave_to_master(shape: &mut Shape, held: &Shape) {
    let (own, master) = (shape.sheet.links, held.sheet.links);
    let kept = |own: Option<u32>, named: Option<u32>| own.filter(|_| own != named);
    set(shape, Links { line: kept(own.line, master.line), fill: kept(own.fill, master.fill), text: kept(own.text, master.text) });
}

/// Gives `shape` each link it names none of and `held`, its master's shape, names.
pub(super) fn take_from_master(shape: &mut Shape, held: &Shape) {
    let (own, master) = (shape.sheet.links, held.sheet.links);
    set(shape, Links { line: own.line.or(master.line), fill: own.fill.or(master.fill), text: own.text.or(master.text) });
}

/// Gives `shape` the links `links`. Its sheet is left as it is when it has them.
pub(super) fn set(shape: &mut Shape, links: Links) {
    if shape.sheet.links != links {
        Arc::make_mut(&mut shape.sheet).links = links;
    }
}

/// The links of each instance of one of these masters on a page of `file`, by the `ID`s of the page and of the shape.
pub(super) fn of_instances(file: &Document) -> HashMap<(u32, u32), Links> {
    let ours: HashSet<u32> = file.masters.iter().filter(|master| number_of(master).is_some()).map(|master| master.id).collect();
    let is_ours = |shape: &&Arc<Shape>| shape.master.is_some_and(|id| ours.contains(&id));
    file.pages.iter().flat_map(|page| page.shapes.iter().filter(is_ours).map(move |shape| ((page.id, shape.id), shape.sheet.links))).collect()
}
