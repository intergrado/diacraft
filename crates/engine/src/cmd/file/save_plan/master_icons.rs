//! Which masters of a file that is saved have an icon drawn, and the copy of the drawing that holds them.
//!
//! A master whose shapes nothing changed keeps the icon of the file, byte for byte, and a master the save makes or changes gets one drawn from its shapes. A master that is only
//! renamed is not changed. The drawing in the session is not changed: the icons are in the copy that is written.

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

use diacraft_doc::{Document, Master};

use crate::stencil::store::icon::IconMaker;

/// What the save is, as far as icons go.
#[derive(Clone, Copy)]
pub(super) struct Save<'a> {
    /// The model the drawing's file reads as, which says what changed; `None` for a drawing with no file.
    pub held: Option<&'a Document>,
    /// Whether the save changes a file rather than writing one from the model.
    pub splice: bool,
    /// Whether anything may be drawn: not for a save with no edit.
    pub draws: bool,
}

/// What tells a master from the others: its `ID`, `UniqueID` and `BaseID`, and not its names.
type Mark<'a> = (u32, Option<&'a str>, Option<&'a str>);

/// The copy of `doc` the writer is given, or `None` when it is given `doc` as it is.
pub(super) fn for_file(doc: &Document, save: Save<'_>) -> Option<Document> {
    // A splice into a file whose reading is not at hand cannot tell what changed, and changes nothing.
    if save.splice && save.held.is_none() {
        return None;
    }
    let mut held = by_mark(save.held);
    let mut maker = None;
    let mut draw = |master: &Master| -> Option<Arc<str>> {
        if !save.draws {
            return None;
        }
        maker.get_or_insert_with(|| IconMaker::new(doc)).icon_of(master).map(Arc::from)
    };
    let mut out: Option<Document> = None;
    for (at, master) in doc.masters.iter().enumerate() {
        let old = held.get_mut(&mark(master)).and_then(VecDeque::pop_front);
        let icon = icon_for(master, old, save, &mut draw);
        if icon != master.icon
            && let Some(slot) = out.get_or_insert_with(|| doc.clone()).masters.get_mut(at)
        {
            Arc::make_mut(slot).icon = icon;
        }
    }
    out
}

/// The icon `master` is written with; `old` is the master of the file that it is.
fn icon_for(master: &Master, old: Option<&Master>, save: Save<'_>, draw: &mut dyn FnMut(&Master) -> Option<Arc<str>>) -> Option<Arc<str>> {
    match old {
        // The file keeps its own where the shapes are as it reads them (the drawing may hold an older one than the file a save wrote).
        Some(old) if save.splice && (!save.draws || as_read(old, master)) => old.icon.clone(),
        // Its shapes changed: the icon it holds is of the shapes before.
        Some(old) if save.draws && !as_read(old, master) => draw(master),
        // A drawing's own file that is no VSDX package holds what it was read as: a master of it with no icon has none to keep.
        _ => master.icon.clone().or_else(|| draw(master)),
    }
}

/// Whether the shapes and connections of `master` are those `old` has.
fn as_read(old: &Master, master: &Master) -> bool {
    old.shapes == master.shapes && old.connects == master.connects
}

/// The masters of the file by their mark, each list in the file's order.
fn by_mark(held: Option<&Document>) -> HashMap<Mark<'_>, VecDeque<&Master>> {
    let mut found: HashMap<Mark<'_>, VecDeque<&Master>> = HashMap::new();
    for master in held.into_iter().flat_map(|doc| doc.masters.iter()) {
        found.entry(mark(master)).or_default().push_back(master);
    }
    found
}

fn mark(master: &Master) -> Mark<'_> {
    (master.id, master.unique_id.as_deref(), master.raw.get("BaseID"))
}
