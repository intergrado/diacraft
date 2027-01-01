//! `guide.move` with `shapes`: the guides and the shapes selected with them go by one distance in one step (`docs/commands/page.md`, "Guides").

use std::collections::HashSet;

use diacraft_doc::Document;
use serde_json::{Value, json};

use crate::draw;
use crate::error::Result;

const ID: &str = "guide.move";

/// Moves the guides `guides` and the shapes `shapes` of `page` by `(dx, dy)` paper inches → the answer of the move, and whether a cell was written. A move that every lock held fails in the
/// words of the locks.
pub(super) fn guides_and_shapes(doc: &mut Document, page: u32, guides: &[u32], shapes: &[u32], (dx, dy): (f64, f64)) -> Result<(Value, bool)> {
    let before = doc.clone();
    let (carried, moved) = draw::move_with_guides(doc, page, guides, shapes, (dx, dy)).map_err(|e| e.into_engine(ID))?;
    let mut passed = Vec::new();
    if !moved.moved.is_empty() {
        // As after any move of shapes: a page with Auto Size on grows, a shape that left or entered a container leaves or joins it, and a member moved goes on following its group.
        draw::fit_page(doc, page, shapes).map_err(|e| e.into_engine(ID))?;
        let still: HashSet<u32> = shapes.iter().copied().filter(|id| !moved.moved.contains(id)).collect();
        passed = draw::container::arrive_moved(doc, &before, page, shapes, &still, crate::snap::DEFAULT_ZOOM).map_err(|e| e.into_engine(ID))?.locked;
        draw::tie_again(doc, &before, page).map_err(|e| e.into_engine(ID))?;
    }
    let changed = carried.moved || !moved.moved.is_empty();
    let locked: Vec<_> = carried.locked.iter().chain(&moved.locked).cloned().collect();
    crate::cmd::protect::held_whole(ID, changed, &locked)?;
    let mut out = json!({ "page": page, "ids": guides, "shapes": shapes, "dx": dx, "dy": dy, "moved": changed });
    crate::cmd::container::note_locked(doc, page, &passed, &mut out).map_err(|e| e.into_engine(ID))?;
    crate::cmd::shape::note_move_locks(&locked, &mut out);
    let mut guarded = carried.guarded.clone();
    guarded.merge(moved.guarded.clone());
    crate::cmd::protect::note_guarded(&guarded, &mut out);
    Ok((out, changed))
}
