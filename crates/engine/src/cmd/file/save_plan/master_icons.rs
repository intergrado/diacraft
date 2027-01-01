//! Which masters of a file that is saved have an icon drawn, and the copy of the drawing that holds them.
//!
//! A master whose shapes nothing changed keeps the icon of the file, byte for byte, and a master the save makes or changes gets one drawn from its shapes. A master that is only
//! renamed is not changed. An icon set by hand is written as it is. The drawing in the session is not changed: the icons are in the copy that is written.

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

use diacraft_doc::{Document, Master};
use diacraft_vsdx::as_saved_alone;

use crate::stencil::Lasting;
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

/// The copy of `doc` the writer is given, or `None` when it is given `doc` as it is.
pub(super) fn for_file(doc: &Document, save: Save<'_>) -> Option<Document> {
    // A splice into a file whose reading is not at hand cannot tell what changed, and changes nothing.
    if save.splice && save.held.is_none() {
        return None;
    }
    let mut held = lasting(save.held);
    let mut maker = None;
    let mut draw = |master: &Master| -> Option<Arc<str>> {
        if !save.draws {
            return None;
        }
        maker.get_or_insert_with(|| IconMaker::new(doc)).icon_of(master).map(Arc::from)
    };
    let mut out: Option<Document> = None;
    for (at, master) in doc.masters.iter().enumerate() {
        let old = held.get_mut(&Lasting::of(master)).and_then(|held| take(held, master));
        let is_as_read = |old: &Master| save.held.is_some_and(|held| as_read((held, old), (doc, master)));
        let icon = icon_for(master, old, save, &is_as_read, &mut draw);
        if icon != master.icon
            && let Some(slot) = out.get_or_insert_with(|| doc.clone()).masters.get_mut(at)
        {
            Arc::make_mut(slot).icon = icon;
        }
    }
    out
}

/// The icon `master` is written with; `old` is the master of the file that it is, and `is_as_read` tells whether its shapes are the file's.
fn icon_for(
    master: &Master,
    old: Option<&Master>,
    save: Save<'_>,
    is_as_read: &dyn Fn(&Master) -> bool,
    draw: &mut dyn FnMut(&Master) -> Option<Arc<str>>,
) -> Option<Arc<str>> {
    // A picture set by hand (`IconUpdate` 0) is written as it is: a save draws over none of it and does not take the file's old one in its place.
    if let Some(icon) = &master.icon
        && master.raw.get("IconUpdate") == Some("0")
        && crate::stencil::store::icon::is_whole_ico_text(icon)
    {
        return Some(Arc::clone(icon));
    }
    match old {
        // Its shapes changed: the icon it holds is of the shapes before.
        Some(old) if save.draws && !is_as_read(old) => draw(master),
        // The file keeps its own where the shapes are as it reads them (the drawing may hold an older one than the file a save wrote).
        Some(old) if save.splice => old.icon.clone(),
        // A drawing's own file that is no VSDX package holds what it was read as: an icon that is no whole ICO file counts as none, so one is drawn where the save may draw.
        _ => match master.icon.clone() {
            Some(icon) if crate::stencil::store::icon::is_whole_ico_text(&icon) => Some(icon),
            held => draw(master).or(held),
        },
    }
}

/// Whether the shapes and connections of `master` in the drawing `doc` are those that `old` has in the drawing `held` of the file, **but for what a save gives a master for other programs**: the file holds
/// that and the drawing does not ([`as_saved_alone`] gives it to both).
fn as_read((held, old): (&Document, &Master), (doc, master): (&Document, &Master)) -> bool {
    let is_same = |old: &Master, master: &Master| old.shapes == master.shapes && old.connects == master.connects;
    is_same(old, master) || is_same(&as_saved_alone(held, old), &as_saved_alone(doc, master))
}

/// The masters of the file by what stays of them when a person changes one, each list in the file's order.
fn lasting(held: Option<&Document>) -> HashMap<Lasting, VecDeque<&Master>> {
    let mut found: HashMap<Lasting, VecDeque<&Master>> = HashMap::new();
    for master in held.into_iter().flat_map(|doc| doc.masters.iter()) {
        found.entry(Lasting::of(master)).or_default().push_back(master);
    }
    found
}

/// The one of `held` that `master` is, taken out of it: the one with its `UniqueID` and its names, else the first, which a person changed or renamed. More than one is there for a file that
/// repeats an `ID` alone.
fn take<'a>(held: &mut VecDeque<&'a Master>, master: &Master) -> Option<&'a Master> {
    let as_it_was = |old: &&Master| old.unique_id == master.unique_id && old.name_u == master.name_u && old.name == master.name;
    let at = held.iter().position(as_it_was).unwrap_or(0);
    held.remove(at)
}
