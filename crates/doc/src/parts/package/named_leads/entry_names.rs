//! The entries of an OpenDocument package that the shapes of a drawing name: what an `href` in the markup a shape holds says, in its text too, and the picture it
//! shows. A shape is told by its place ([`ShapePlace`]), so that a save tells the shape of the file that an undo brought back from a copy of it.
//!
//! A name is held as the markup says it. What entry it leads to is the `.odg` crate's to say, which knows how a package spells its names.

mod entry_bytes;
mod walk;

pub use entry_bytes::EntryBytes;

use std::collections::HashMap;
use std::sync::Arc;

use walk::Walk;

use super::object_frames::is_object_frame;
use crate::parts::package::Format;
use crate::parts::shape::{MAX_SHAPE_DEPTH, Shape, ShapeList, ShapeType};
use crate::{Document, OdfDoc};

/// What a name takes in the tables beside its text: the entry of its shape at its emptiest, the list's place and the head of the text.
const NAME_BYTES: usize = 176;

/// The files that make an OpenDocument package, and the folders of what is about the whole drawing.
const FILES: [&str; 7] = ["", "mimetype", "content.xml", "styles.xml", "meta.xml", "settings.xml", "manifest.rdf"];
const FOLDERS: [&str; 5] = ["META-INF", "Thumbnails", "Configurations2", "Basic", "Scripts"];

/// Where a shape stands: on a page or a master, by its `ID`, and the shape's own `ID` there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ShapePlace {
    pub on_master: bool,
    pub sheet: u32,
    pub shape: u32,
}

/// The names that the shapes of a drawing say, by the shape. A shape that says none is not in it, but for the frame of an object, whose place is noted for a save that writes the object again after
/// an undo (a table may name no entry, and an object of a flat drawing none).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EntryNames {
    by_shape: HashMap<ShapePlace, Vec<Arc<str>>>,
}

impl EntryNames {
    /// The names in `doc` as it is now. None when the drawing holds no entry that a shape could own, which costs no walk of the markup, and `None` for a drawing past the limits of the walk.
    pub fn of(doc: &Document) -> Option<EntryNames> {
        let mut names = EntryNames::default();
        if holds_entries(doc) && !each_name(doc, &mut |place, name| names.by_shape.entry(place).or_default().push(Arc::from(name))) {
            return None;
        }
        each_object(doc, &mut |place| {
            names.by_shape.entry(place).or_default();
        });
        // Each name once for a shape, whose list may be as long as its markup.
        for said in names.by_shape.values_mut() {
            said.sort_unstable();
            said.dedup();
        }
        Some(names)
    }

    /// Whether no shape says a name and none is the frame of an object.
    pub fn is_empty(&self) -> bool {
        self.by_shape.is_empty()
    }

    /// The names that the shape at `place` says, in order and each once, its members' not among them. None are the names of an object's frame that says none, and `None` is for a place that is not
    /// noted.
    pub fn at(&self, place: ShapePlace) -> Option<&[Arc<str>]> {
        self.by_shape.get(&place).map(Vec::as_slice)
    }

    /// The names of every shape, one that two shapes say twice.
    pub fn all(&self) -> impl Iterator<Item = &str> {
        self.by_shape.values().flatten().map(|name| &**name)
    }
}

/// The most bytes that the names of `doc` take, and those of the shapes of its pages that were `let_go`. Nothing for a drawing that holds no entry a shape could own and no object.
pub(super) fn most_bytes(doc: &Document, let_go: EntryBytes) -> usize {
    let mut sum = if holds_objects(doc) { let_go.objects } else { 0 };
    if holds_entries(doc) {
        sum = sum.saturating_add(let_go.names);
        // (A walk that does not come to its end makes no names.)
        let _ = each_name(doc, &mut |_, name| sum = sum.saturating_add(NAME_BYTES).saturating_add(name.len()));
    }
    each_object(doc, &mut |_| sum = sum.saturating_add(NAME_BYTES));
    sum
}

/// The names that `shape` says, its members' not among them, each as often as it says it; `None` for one past the limits of the walk.
pub fn entry_names_of(shape: &Shape) -> Option<Vec<&str>> {
    let mut found = Vec::new();
    Walk::new().shape(shape, &mut |name| found.push(name)).then_some(found)
}

/// Whether the entry `name` makes the package, or is in a folder of what is about the whole drawing: no shape owns it, whatever a name in the drawing says.
pub fn makes_the_package(name: &str) -> bool {
    let is_in = |folder: &str| name.strip_prefix(folder).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'));
    FILES.contains(&name) || FOLDERS.iter().any(|folder| is_in(folder))
}

/// Whether `doc` holds an entry that a shape could own.
fn holds_entries(doc: &Document) -> bool {
    doc.parts.iter().any(|part| part.format == Format::Odf && !makes_the_package(&part.name))
}

/// Whether `doc` is of an OpenDocument file, whose frames may be objects.
fn holds_objects(doc: &Document) -> bool {
    doc.ext.get().is_some_and(|data| data.odf != OdfDoc::default())
}

/// Gives `visit` each name that a shape of `doc` says, with the place of the shape. → whether the walk came to its end.
fn each_name(doc: &Document, visit: &mut dyn FnMut(ShapePlace, &str)) -> bool {
    let pages = doc.pages.iter().map(|page| (false, page.id, &page.shapes));
    let masters = doc.masters.iter().map(|master| (true, master.id, &master.shapes));
    let mut walk = Walk::new();
    pages.chain(masters).all(|(on_master, sheet, shapes): (bool, u32, &ShapeList)| {
        shapes.walk().all(|(shape, depth)| {
            let place = ShapePlace { on_master, sheet, shape: shape.id };
            depth < MAX_SHAPE_DEPTH && walk.shape(shape, &mut |name| visit(place, name))
        })
    })
}

/// Gives `visit` the place of each frame of an object that `doc` has. A drawing that is not of an OpenDocument file has none, and costs no walk; one that is costs a look at each shape, and at the
/// children that a foreign one keeps.
fn each_object(doc: &Document, visit: &mut dyn FnMut(ShapePlace)) {
    if !holds_objects(doc) {
        return;
    }
    for page in doc.pages.iter() {
        for (shape, _) in page.shapes.walk().filter(|(shape, _)| shape.kind == ShapeType::Foreign && is_object_frame(shape)) {
            visit(ShapePlace { on_master: false, sheet: page.id, shape: shape.id });
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/doc/src/parts/package/named_leads/entry_names/tests.rs"]
mod tests;
